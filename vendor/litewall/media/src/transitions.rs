//! Reveal transitions between domains: install, blit and settle the
//! incoming/outgoing pairings. Split out of `session.rs` so the
//! 5.7k-line owner compiles in parallel codegen units.

use super::*;
use crate::capability;
use crate::d3d::{
    AdapterDomain, VideoFormat, VideoPresenter, DXGI_ERROR_WAS_STILL_DRAWING_HR,
    DXGI_STATUS_OCCLUDED_HR,
};
use litewall_core::adapter_domains::{AdapterDomains, Lease};
use litewall_core::config::Config;
use litewall_core::coverage::Certificate;
use litewall_core::policy::{self, Generations};
use litewall_core::presenters::{
    OutputIdentity, OutputRecord, PresenterDispatcher, PresenterIdentity,
};
use litewall_core::producer::{
    AssetRevision, DecodeProfile, FrameRef, ProducerCompatibility, ProducerFanout, ProducerToken,
};
use litewall_core::settings::PlaybackSettings;
use litewall_core::trace::{OwnerKind, OwnerTrace};
use litewall_core::traits::ResourceIdentity;
use litewall_core::{Error, Json, Result};
use litewall_win::error::{check_hr, hr, require};
use litewall_win::handles::{Event, OwnedHandle};
use litewall_win::qos::{QosMode, ThreadQos};
use litewall_win::strings::to_wide;
use std::collections::{BTreeSet, HashMap};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, AtomicU8, Ordering};

/// Ticks (100 ns) at which the last hot swap completed, for the first transition frame log.
static SWAP_DONE_TICKS: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use windows::core::{implement, Interface, HRESULT};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::Foundation::{WAIT_FAILED, WAIT_OBJECT_0, WAIT_TIMEOUT};
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ, OPEN_EXISTING,
};
use windows::Win32::System::Com::StructuredStorage::{
    PropVariantClear, PROPVARIANT, PROPVARIANT_0, PROPVARIANT_0_0, PROPVARIANT_0_0_0,
};
use windows::Win32::System::SystemServices::MAXIMUM_WAIT_OBJECTS;
use windows::Win32::System::Threading::{
    CancelWaitableTimer, CreateWaitableTimerExW, GetCurrentThreadId, SetWaitableTimer,
    WaitForMultipleObjects, WaitForSingleObject,
};
use windows::Win32::System::Variant::VT_I8;
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};
use crate::session::*;

impl MediaOwner {

    pub(crate) fn service_transitions(&mut self, content_deadline: &mut i64) {
        const TRANSITION_FRAME_TICKS: i64 = 166_667; // ~60 FPS
        self.service_retired_readers();
        let now = now_ticks();
        let nonblocking = self.shared.bindings().len() > 1;
        let ignore_occ = self.shared.ignore_dxgi_occlusion.load(Ordering::Relaxed);
        for p_idx in 0..self.presenters.len() {
            if self.presenters[p_idx].retired {
                continue;
            }
            let identity = self.presenters[p_idx].identity;
            let domain_idx = self.presenters[p_idx].domain;
            let eligible = self.dispatch.find(identity).is_some_and(|s| {
                s.eligible && !(s.capacity_waiting && !s.capacity_ready)
            });
            let active_and_started = self.presenters[p_idx]
                .native
                .as_ref()
                .is_some_and(|n| n.transition_active() && n.transition_started());
            if !eligible || !active_and_started {
                if !eligible {
                    if let Some(native) = self.presenters[p_idx].native.as_mut() {
                        if native.transition_active() {
                            native.clear_transition_state();
                        }
                    }
                    self.presenters[p_idx].transition_last_sample = None;
                    self.presenters[p_idx].transition_complete = None;
                    self.presenters[p_idx].transition_next_tick = 0;
                    self.release_transition_old(p_idx);
                }
                continue;
            }
            let next_tick = self.presenters[p_idx].transition_next_tick;
            if next_tick > now {
                *content_deadline = (*content_deadline).min(next_tick);
                continue;
            }
            if self.presenters[p_idx].current.is_some() {
                match self.release_gpu(p_idx) {
                    Ok(true) => {}
                    Ok(false) => {
                        *content_deadline = (*content_deadline).min(now + 40_000);
                        continue;
                    }
                    Err(_) => continue,
                }
            }
            if let Some(query) = self.presenters[p_idx].transition_complete.clone() {
                let done = self.domains[domain_idx]
                    .native
                    .as_ref()
                    .and_then(|d| d.complete(Some(&query)).ok())
                    .unwrap_or(true);
                if !done {
                    *content_deadline = (*content_deadline).min(now + 40_000);
                    continue;
                }
                self.presenters[p_idx].transition_complete = None;
            }

            // Item 1: keep the outgoing side playing — blit the held old
            // producer's latest frame into the prev texture BEFORE advancing the
            // reveal, so this tick's frame already shows the current old frame.
            let _blitted = self.blit_transition_old(p_idx);

            let finished = {
                let Some(native) = self.presenters[p_idx].native.as_mut() else {
                    continue;
                };
                let (_alpha, done) = native.advance_transition(now);
                done
            };
            let promoted_dcomp = if finished {
                self.presenters[p_idx]
                    .native
                    .as_mut()
                    .is_some_and(|n| n.finish_transition())
            } else {
                false
            };
            if finished {
                // Reveal over: the outgoing producer can retire now (back to one
                // decoder). finish_transition above already dropped the prev tex.
                self.release_transition_old(p_idx);
            }

            let presents = self.presenters[p_idx].presents as u32;
            let (is_image, is_bgra, is_sw_nv12, fmt_w, fmt_h) = {
                let dom = &self.domains[domain_idx];
                (
                    matches!(dom.producer.media, DomainMedia::Image { .. }),
                    dom.producer.format.is_bgra,
                    dom.producer.format.is_sw_nv12,
                    dom.producer.format.width,
                    dom.producer.format.height,
                )
            };
            let mut sample_opt = self.presenters[p_idx].transition_last_sample.clone();
            if sample_opt.is_none() && !is_image {
                sample_opt = self.domains[domain_idx]
                    .fanout
                    .as_ref()
                    .and_then(|f| f.latest())
                    .map(|f| f.payload.clone());
            }

            let rendered = {
                let Some(native) = self.presenters[p_idx].native.as_mut() else {
                    continue;
                };
                if is_image {
                    native.reblit_staging(presents)
                } else if let Some(ref payload) = sample_opt {
                    match payload {
                        SamplePayload::Media(sample) => {
                            native.render_sample(sample, presents, is_bgra, is_sw_nv12, fmt_w, fmt_h)
                        }
                        SamplePayload::Bgra {
                            pixels,
                            width,
                            height,
                        } => native.render_bgra(
                            pixels,
                            *width,
                            *height,
                            (*width as usize) * 4,
                            presents,
                        ),
                    }
                } else if promoted_dcomp {
                    Err(Error::new("no transition sample for dcomp"))
                } else {
                    native.reblit_staging(presents)
                }
            };

            if let Ok(query) = rendered {
                self.presenters[p_idx].transition_complete = Some(query);
                if let Some(native) = self.presenters[p_idx].native.as_ref() {
                    let res = native.submit(nonblocking);
                    if res == DXGI_STATUS_OCCLUDED_HR && !ignore_occ {
                        if let Some(native_mut) = self.presenters[p_idx].native.as_mut() {
                            native_mut.clear_transition_state();
                        }
                        self.presenters[p_idx].output.set_presentation_blocked(true);
                        self.presenters[p_idx].transition_last_sample = None;
                        self.presenters[p_idx].transition_complete = None;
                        self.presenters[p_idx].transition_next_tick = 0;
                        self.release_transition_old(p_idx);
                        continue;
                    }
                    if res >= 0 {
                        self.presenters[p_idx].presents += 1;
                        self.shared
                            .counters
                            .presents
                            .fetch_add(1, Ordering::Relaxed);
                    }
                }
            }

            if finished {
                self.presenters[p_idx].transition_last_sample = None;
                self.presenters[p_idx].transition_next_tick = 0;
            } else {
                let next_at = now + TRANSITION_FRAME_TICKS;
                self.presenters[p_idx].transition_next_tick = next_at;
                *content_deadline = (*content_deadline).min(next_at);
            }
        }
    }
}
