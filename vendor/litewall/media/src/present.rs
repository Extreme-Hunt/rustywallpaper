//! Presenter scheduling: pick the next due output and present its
//! frame. Split out of `session.rs` so the 5.7k-line owner compiles in
//! parallel codegen units.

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

    pub(crate) fn present_next(&mut self) -> Result<()> {
        let now = now_ticks();
        let Some(identity) = self.dispatch.next(now).map(|state| state.identity) else {
            return Ok(());
        };
        let Some(index) = self
            .presenters
            .iter()
            .position(|presenter| presenter.identity == identity)
        else {
            return Err(Error::new("native presenter association"));
        };
        let domain_index = self.presenters[index].domain;
        let Some(future) = self.domains[domain_index]
            .fanout
            .as_mut()
            .and_then(|fanout| fanout.pending(identity))
        else {
            return Ok(());
        };
        let record = self.presenters[index].output.admission.read(true, None);
        let raw_gates = record.effective(litewall_core::now_us());
        let preunlock_prime = litewall_core::adaptive::allow_preunlock_prime(
            raw_gates,
            self.presenters[index].presents,
            false,
            self.presenters[index].output.presentation_blocked(),
        );
        let policy = if preunlock_prime {
            policy::Policy::new(0)
        } else {
            policy::Policy::new(raw_gates)
        };
        let (capacity_ready, due) = {
            let state = self.dispatch.find(identity).unwrap();
            (state.capacity_ready, state.due)
        };
        let (token_ok, due_ok) = {
            let token = self.domains[domain_index]
                .fanout
                .as_ref()
                .map(|fanout| fanout.token())
                .unwrap_or_default();
            (future.token == token, due.is_some_and(|due| due <= now))
        };
        if self.shared.stop.load(Ordering::Relaxed)
            || !token_ok
            || !self.presenters[index].demand.ready(
                &policy,
                &self.domains[domain_index].producer.generations,
                now,
                capacity_ready,
            )
            || !due_ok
        {
            return Ok(());
        }
        let period = self.domains[domain_index]
            .producer
            .timeline
            .scale(future.duration)?;
        if now - due.unwrap_or(now) > period {
            self.shared.counters.stale.fetch_add(1, Ordering::Relaxed);
            if let Some(fanout) = self.domains[domain_index].fanout.as_mut() {
                let _ = fanout.drop(identity);
            }
            if let Some(state) = self.dispatch.find_mut(identity) {
                state.pending = false;
            }
            self.presenters[index].demand.cancel();
            self.presenters[index].rendered = false;
            return Ok(());
        }
        let eff_fps_cap = litewall_core::adaptive::effective_fps_cap_full(
            self.fps_cap,
            self.adaptive.adaptive_fps_cap,
            self.adaptive.battery_fps_cap,
        );
        let mut next_cap_due_after_present = None;
        if eff_fps_cap > 0
            && !self.presenters[index].first
            && self.presenters[index].last_submit_ticks != 0
            && !self.presenters[index].rendered
        {
            let period_cap = 10_000_000i64 / i64::from(eff_fps_cap);
            let tol = (period_cap / 12).clamp(10_000, 30_000);
            let prev_due = self.presenters[index].next_cap_due_ticks;
            if prev_due != 0 && now < prev_due - tol {
                if let Some(fanout) = self.domains[domain_index].fanout.as_mut() {
                    let _ = fanout.drop(identity);
                }
                if let Some(state) = self.dispatch.find_mut(identity) {
                    state.pending = false;
                    state.due = None;
                }
                self.presenters[index].demand.cancel();
                return Ok(());
            }
            let next_due = if prev_due == 0 {
                now + period_cap
            } else {
                let stepped = prev_due + period_cap;
                if stepped <= now {
                    now + period_cap
                } else {
                    stepped
                }
            };
            next_cap_due_after_present = Some(next_due);
        } else if eff_fps_cap > 0 && self.presenters[index].first && !self.presenters[index].rendered
        {
            let period_cap = 10_000_000i64 / i64::from(eff_fps_cap);
            next_cap_due_after_present = Some(now + period_cap);
        }
        if !self.presenters[index].rendered {
            if !self.domains[domain_index]
                .fanout
                .as_mut()
                .is_some_and(|fanout| fanout.submit(identity, future.clone()))
            {
                return Err(Error::new("exclusive scoped shared GPU use"));
            }
            self.presenters[index].current = Some(future.clone());
            self.presenters[index].gpu_key = Some(identity);
            if let Some(state) = self.dispatch.find_mut(identity) {
                state.gpu_pending = true;
            }
            self.shared.counters.demand.fetch_add(1, Ordering::Relaxed);
            let presents = self.presenters[index].presents as u32;
            let (is_image, is_bgra, is_sw_nv12, fmt_w, fmt_h) = {
                let domain = &self.domains[domain_index];
                (
                    matches!(domain.producer.media, DomainMedia::Image { .. }),
                    domain.producer.format.is_bgra,
                    domain.producer.format.is_sw_nv12,
                    domain.producer.format.width,
                    domain.producer.format.height,
                )
            };
            let transition_was_active = self.presenters[index]
                .native
                .as_ref()
                .is_some_and(|native| native.transition_active());
            let was_first_transition_frame =
                transition_was_active && self.presenters[index].transition_next_tick == 0;
            let mut finished_on_frame = false;
            if let Some(native) = self.presenters[index].native.as_mut() {
                if native.transition_active() {
                    let (_alpha, done) = native.advance_transition(now);
                    finished_on_frame = done;
                    if done {
                        let _ = native.finish_transition();
                    }
                }
            }
            if finished_on_frame {
                // Reveal over on the present path: retire the held outgoing producer.
                self.release_transition_old(index);
            }
            if !finished_on_frame
                && self.presenters[index]
                    .native
                    .as_ref()
                    .is_some_and(|n| n.transition_active())
            {
                if !is_image {
                    self.presenters[index].transition_last_sample = Some(future.payload.clone());
                }
                self.presenters[index].transition_next_tick = now + 166_667;
            } else if finished_on_frame {
                self.presenters[index].transition_last_sample = None;
                self.presenters[index].transition_complete = None;
                self.presenters[index].transition_next_tick = 0;
            }
            if was_first_transition_frame && std::env::var_os("RW_DEBUG").is_some() {
                let swap_t = SWAP_DONE_TICKS.load(Ordering::Relaxed);
                if swap_t > 0 {
                    eprintln!(
                        "swap_t: first transition frame p{index} {}ms after swap done",
                        (now - swap_t) / 10_000
                    );
                }
            }
            let render_outcome = {
                let Some(native) = self.presenters[index].native.as_mut() else {
                    return Ok(());
                };
                let result = match &future.payload {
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
                };
                result.map(|query| (query, native.decoder_array_size))
            };
            let (query, decoder_array) = match render_outcome {
                Ok(pair) => pair,
                Err(err) => {
                    if !is_bgra
                        && !is_sw_nv12
                        && !self.domains[domain_index].sw_fallback_attempted
                        && matches!(self.domains[domain_index].producer.media, DomainMedia::Video)
                        && self.fallback_domain_to_software(domain_index).is_ok()
                    {
                        return Ok(());
                    }
                    return Err(err);
                }
            };
            self.presenters[index].complete = Some(query);
            if decoder_array != 0
                && self.domains[domain_index].producer.decoder_array_size != decoder_array
            {
                self.domains[domain_index].producer.decoder_array_size = decoder_array;
                self.shared.info.lock().unwrap().set("format", {
                    let mut format = self.domains[domain_index].producer.format.json.clone();
                    format.set("decoder_array_size", f64::from(decoder_array));
                    format
                });
            }
            self.presenters[index].submitted_at = now_ticks();
            self.presenters[index].rendered = true;
        }
        let Some(native) = self.presenters[index].native.as_ref() else {
            return Ok(());
        };
        let nonblocking = self.shared.bindings().len() > 1;
        let result = native.submit(nonblocking);
        if result == DXGI_STATUS_OCCLUDED_HR
            && !self.shared.ignore_dxgi_occlusion.load(Ordering::Relaxed)
        {
            self.presenters[index].output.set_presentation_blocked(true);
            self.presenters[index].last_occlusion_probe = now_ticks();
            self.shared
                .presentation_blocked_hint
                .store(true, Ordering::Release);
            self.presenters[index].output.set_last_useful_present_us(0);
            self.presenters[index].demand.cancel();
            if let Some(state) = self.dispatch.find_mut(identity) {
                state.due = None;
            }
            self.shared
                .post(VIDEO_WAITING_MESSAGE, &self.presenters[index].output);
            return Ok(());
        }
        if nonblocking && result == DXGI_ERROR_WAS_STILL_DRAWING_HR {
            if self.dispatch.busy(identity) == litewall_core::presenters::Busy::Unsupported {
                self.retire_presenter(index, true);
            }
            return Ok(());
        }
        if result < 0
            && nonblocking
            && self.domains[domain_index]
                .native
                .as_ref()
                .is_some_and(|native| unsafe { native.device.GetDeviceRemovedReason() }.is_ok())
        {
            self.retire_presenter(index, true);
            return Ok(());
        }
        if let Err(error) = check_hr(result, "content Present1") {
            let removed = self.domains[domain_index]
                .native
                .as_ref()
                .is_some_and(|native| unsafe { native.device.GetDeviceRemovedReason() }.is_err());
            let reason = capability::describe(&error);
            if removed || self.shared.bindings().len() <= 1 {
                self.fail_domain(domain_index, &reason, false);
            } else {
                self.shared.output_errors.lock().unwrap().insert(
                    self.presenters[index].output.identity.id,
                    (self.presenters[index].output.identity, reason.clone()),
                );
                self.retire_presenter(index, true);
            }
            return Ok(());
        }
        if let Some(state) = self.dispatch.find_mut(identity) {
            state.busy_returned = false;
        }
        if !self.domains[domain_index]
            .fanout
            .as_mut()
            .is_some_and(|fanout| fanout.presented(identity, future.sequence))
        {
            return Err(Error::new("current shared frame acceptance"));
        }
        self.presenters[index].rendered = false;
        self.presenters[index].presents += 1;
        self.presenters[index].last_submit_ticks = now;
        if let Some(next_due) = next_cap_due_after_present {
            self.presenters[index].next_cap_due_ticks = next_due;
        }
        self.shared
            .counters
            .presents
            .fetch_add(1, Ordering::Relaxed);
        if let Some(state) = self.dispatch.find_mut(identity) {
            state.pending = false;
            state.capacity_ready = false;
            state.due = None;
            state.retry_at = None;
        }
        let present_us = now_ticks() / 10;
        self.shared
            .counters
            .last_present_us
            .store(present_us, Ordering::Relaxed);
        self.presenters[index]
            .output
            .set_presentation_period_us(std::cmp::max(1, period / 10));
        self.presenters[index]
            .output
            .set_last_useful_present_us(present_us);
        if self.presenters[index].previous_present_us != 0 {
            let interval = present_us - self.presenters[index].previous_present_us;
            let minimum = self
                .shared
                .counters
                .minimum_present_interval_us
                .load(Ordering::Relaxed);
            self.shared
                .counters
                .minimum_present_interval_us
                .store(minimum.min(interval), Ordering::Relaxed);
            if self.presenters[index].first_after_loop {
                let min = self
                    .shared
                    .counters
                    .loop_seam_min_us
                    .load(Ordering::Relaxed);
                let max = self
                    .shared
                    .counters
                    .loop_seam_max_us
                    .load(Ordering::Relaxed);
                self.shared
                    .counters
                    .loop_seam_min_us
                    .store(min.min(interval), Ordering::Relaxed);
                self.shared
                    .counters
                    .loop_seam_max_us
                    .store(max.max(interval), Ordering::Relaxed);
                self.shared
                    .counters
                    .loop_seams
                    .fetch_add(1, Ordering::Relaxed);
            }
        }
        self.presenters[index].first_after_loop = false;
        self.presenters[index].previous_present_us = present_us;
        self.shared.trace.record(
            OwnerKind::Present,
            self.presenters[index].traced_revision,
            raw_gates,
        );
        if due.is_some_and(|due| now_ticks() - due > period) {
            self.shared.counters.late.fetch_add(1, Ordering::Relaxed);
        }
        self.presenters[index].demand.cancel();
        self.shared.counters.due.store(false, Ordering::Relaxed);
        if self.presenters[index].presents == 5 && !self.domains[domain_index].post_warmup_trimmed {
            self.domains[domain_index].post_warmup_trimmed = true;
            if let Some(native) = &self.domains[domain_index].native {
                native.trim();
            }
        }
        if self.presenters[index].first {
            self.presenters[index].first = false;
            let no_failure = self
                .domains
                .iter()
                .all(|domain| domain.closed || domain.retiring || domain.failure.is_empty());
            if no_failure {
                *self.shared.error.lock().unwrap() = String::new();
                self.shared.info.lock().unwrap().remove("error");
            }
            self.shared
                .post(VIDEO_READY_MESSAGE, &self.presenters[index].output);
            self.update_info();
        }
        Ok(())
    }
}
