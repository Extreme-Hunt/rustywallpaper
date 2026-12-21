//! Media sample processing: one decoded sample fanned out to the
//! bound presenters. Split out of `session.rs` so the 5.7k-line owner
//! compiles in parallel codegen units.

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

pub(crate) fn process_sample(
    shared: &MediaShared,
    domain: &mut DomainState,
    result: ReadResult,
) -> Result<()> {
    domain.producer.source.pending = false;
    shared.counters.read_pending.store(false, Ordering::Relaxed);
    let fanout = domain
        .fanout
        .as_mut()
        .ok_or_else(|| Error::new("compatible producer sharing domain"))?;
    if !fanout.callback(result.token) {
        shared.counters.stale.fetch_add(1, Ordering::Relaxed);
        return Ok(());
    }
    check_hr(result.status.0, "async media read")?;
    if result.flags & MF_SOURCE_READERF_ERROR.0 as u32 != 0 {
        domain.producer.corrupt_reads += 1;
        if domain.producer.corrupt_reads <= 5 {
            shared.counters.stale.fetch_add(1, Ordering::Relaxed);
            return Ok(());
        }
        return Err(Error::new("source error flag"));
    }
    if result.flags & MF_SOURCE_READERF_CURRENTMEDIATYPECHANGED.0 as u32 != 0 {
        let reader = domain
            .producer
            .source
            .reader
            .as_ref()
            .ok_or_else(|| Error::new("resolved decoded type"))?;
        let actual = hr(
            unsafe { reader.GetCurrentMediaType(MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32) },
            "resolved decoded type",
        )?;
        let subtype = hr(
            unsafe { actual.GetGUID(&MF_MT_SUBTYPE) },
            "resolved subtype",
        )?;
        let (width, height) = capability::mf_size(&actual, &MF_MT_FRAME_SIZE)?;
        let format = &domain.producer.format;
        let expected_sub = if format.is_bgra {
            MFVideoFormat_RGB32
        } else {
            MFVideoFormat_NV12
        };
        let padded_width = (format.width + 63) & !63;
        let padded_height = (format.height + 63) & !63;
        if subtype != expected_sub
            || width < format.width
            || width > padded_width
            || height < format.height
            || height > padded_height
            || (domain.producer.resolved_width != 0
                && (width != domain.producer.resolved_width
                    || height != domain.producer.resolved_height))
        {
            return Err(Error::new("unsupported decoded format change"));
        }
        domain.producer.resolved_width = width;
        domain.producer.resolved_height = height;
        if !domain.producer.trimmed {
            domain.producer.trimmed = true;
            if let Some(native) = &domain.native {
                native.trim();
            }
        }
        shared.info.lock().unwrap().set("format", {
            let mut format = domain.producer.format.json.clone();
            format
                .set("decoded_coded_width", f64::from(width))
                .set("decoded_coded_height", f64::from(height));
            format
        });
    }
    domain.producer.eos = result.flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0;
    if let Some(sample_payload) = result.sample {
        let SamplePayload::Media(sample_ref) = &sample_payload else {
            return Ok(());
        };
        let pts = unsafe { sample_ref.GetSampleTime() }.unwrap_or(result.pts);
        let nominal_duration = if domain.producer.format.rate == 0 {
            333_333
        } else {
            (10_000_000i64 * i64::from(domain.producer.format.denominator)
                / i64::from(domain.producer.format.rate))
            .clamp(10_000, 10_000_000)
        };
        let raw_duration = unsafe { sample_ref.GetSampleDuration() }.unwrap_or(0);
        let duration = if raw_duration <= 0 || raw_duration > 10_000_000 {
            nominal_duration
        } else {
            raw_duration
        };
        if domain.producer.timeline.observe(pts, duration).is_err() {
            domain.producer.corrupt_reads += 1;
            if domain.producer.corrupt_reads <= 5 {
                shared.counters.stale.fetch_add(1, Ordering::Relaxed);
                return Ok(());
            }
            return Err(Error::new("non-monotonic presentation timestamp"));
        }
        let due = domain.producer.timeline.deadline(pts, now_ticks())?;
        if fanout
            .publish(result.token, sample_payload, pts, duration, due)
            .is_none()
        {
            return Err(Error::new("bounded shared decoded frame publication"));
        }
        domain.producer.corrupt_reads = 0;
        shared.counters.decoded.fetch_add(1, Ordering::Relaxed);
        domain.producer.empty_reads = 0;
    } else if !domain.producer.eos {
        domain.producer.empty_reads += 1;
        if domain.producer.empty_reads > 32 {
            return Err(Error::new("too many empty reads"));
        }
    }
    Ok(())
}
