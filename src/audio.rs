//! The video's sound: WASAPI shared-mode playback on the default output device, on its own
//! thread. Media Foundation decodes the first audio stream to 16-bit PCM (it resamples to
//! whatever the source is; WASAPI's AUTOCONVERTPCM then matches the device), and a small poll
//! loop tops the render buffer up.
//!
//! The main thread only flips three switches: `mute` (pause rules hold the frame -> silence),
//! `volume` (0-100, straight to `ISimpleAudioVolume`), and `switch` (a new video -> reopen the
//! stream). No audio stream in the file -> the thread just idles for that file.

use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use windows::core::{GUID, HSTRING, Interface};
use windows::Win32::Media::Audio::{
    AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM,
    AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY, IAudioClient, IAudioRenderClient, IMMDeviceEnumerator,
    IAudioSessionControl, ISimpleAudioVolume, WAVEFORMATEX, eConsole, eRender,
};
use windows::Win32::Media::Audio::Endpoints::IAudioMeterInformation;
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
};
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;

/// CLSID_MMDeviceEnumerator (mmdeviceapi.h); the windows crate does not export it.
const CLSID_MMDEVICE_ENUMERATOR: GUID =
    GUID::from_u128(0xbcde0395_e52f_467c_8e3d_c4579291692e);
/// WAVE_FORMAT_PCM
const WAVE_FORMAT_PCM: u16 = 1;

pub struct Audio {
    stop: Arc<AtomicBool>,
    mute: Arc<AtomicBool>,
    volume: Arc<AtomicU32>,
    slot: Arc<Mutex<Option<String>>>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Audio {
    /// Starts the audio thread for `path`. `volume` is 0-100.
    pub fn start(path: &str, volume: u8) -> Audio {
        let stop = Arc::new(AtomicBool::new(false));
        let mute = Arc::new(AtomicBool::new(false));
        let vol = Arc::new(AtomicU32::new(u32::from(volume.min(100))));
        let slot = Arc::new(Mutex::new(Some(path.to_string())));
        let thread = {
            let (stop, mute, vol, slot) = (stop.clone(), mute.clone(), vol.clone(), slot.clone());
            std::thread::Builder::new()
                .name("rw-audio".into())
                .spawn(move || run(stop, mute, vol, slot))
                .ok()
        };
        Audio {
            stop,
            mute,
            volume: vol,
            slot,
            thread,
        }
    }

    /// Silence without stopping the stream (the pause rules hold the frame).
    pub fn set_muted(&self, muted: bool) {
        self.mute.store(muted, Ordering::Relaxed);
    }

    pub fn set_volume(&self, volume: u8) {
        self.volume.store(u32::from(volume.min(100)), Ordering::Relaxed);
    }

    /// Another video: the thread reopens the stream for it.
    pub fn switch(&self, path: &str) {
        *self.slot.lock().unwrap() = Some(path.to_string());
    }

    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

impl Drop for Audio {
    fn drop(&mut self) {
        self.stop();
    }
}

fn run(
    stop: Arc<AtomicBool>,
    mute: Arc<AtomicBool>,
    volume: Arc<AtomicU32>,
    slot: Arc<Mutex<Option<String>>>,
) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let _ = MFStartup(MF_VERSION, MFSTARTUP_LITE);
    }
    let mut current: Option<String> = None;
    loop {
        if stop.load(Ordering::Relaxed) {
            break;
        }
        let wanted = slot.lock().unwrap().clone();
        if wanted != current {
            current = wanted;
        }
        let Some(path) = current.clone() else {
            std::thread::sleep(Duration::from_millis(100));
            continue;
        };
        match play(&path, &stop, &mute, &volume, &slot) {
            Ok(()) => {}
            Err(e) => {
                eprintln!("audio: {e}");
                // don't spin on a file with no sound or a dead device: wait for a new request
                let mut s = slot.lock().unwrap();
                if s.as_deref() == Some(path.as_str()) {
                    *s = None;
                }
                drop(s);
                current = None;
                std::thread::sleep(Duration::from_millis(300));
            }
        }
    }
    unsafe {
        let _ = MFShutdown();
    }
}

struct Reader {
    reader: IMFSourceReader,
    format: WAVEFORMATEX,
}

fn open_reader(path: &str) -> Result<Reader, String> {
    unsafe {
        let mut raw: Option<IMFAttributes> = None;
        MFCreateAttributes(&mut raw, 0).map_err(|e| format!("attributes: {e}"))?;
        let attrs = raw.ok_or("attributes returned nothing")?;
        let reader =
            MFCreateSourceReaderFromURL(&HSTRING::from(path), &attrs).map_err(|e| format!("open: {e}"))?;
        let all = MF_SOURCE_READER_ALL_STREAMS.0 as u32;
        let first = MF_SOURCE_READER_FIRST_AUDIO_STREAM.0 as u32;
        reader
            .SetStreamSelection(all, false)
            .map_err(|e| format!("deselect: {e}"))?;
        reader
            .SetStreamSelection(first, true)
            .map_err(|_| "no audio stream".to_string())?;

        let mt = MFCreateMediaType().map_err(|e| format!("media type: {e}"))?;
        mt.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)
            .map_err(|e| format!("major type: {e}"))?;
        mt.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_PCM)
            .map_err(|e| format!("subtype: {e}"))?;
        reader
            .SetCurrentMediaType(first, None, &mt)
            .map_err(|e| format!("pcm type: {e}"))?;
        let cur = reader
            .GetCurrentMediaType(first)
            .map_err(|e| format!("negotiated type: {e}"))?;
        let channels = cur.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS).unwrap_or(2).clamp(1, 8) as u16;
        let rate = cur.GetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND).unwrap_or(48_000);
        let bits = cur.GetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE).unwrap_or(16).clamp(8, 32) as u16;
        let block = cur
            .GetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT)
            .unwrap_or(u32::from(channels) * u32::from(bits) / 8) as u16;
        let format = WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_PCM,
            nChannels: channels,
            nSamplesPerSec: rate,
            nAvgBytesPerSec: rate * u32::from(block),
            nBlockAlign: block.max(1),
            wBitsPerSample: bits,
            cbSize: 0,
        };
        if std::env::var_os("RW_DEBUG").is_some() {
            let (rate, ch, bits, block) = (
                format.nSamplesPerSec,
                format.nChannels,
                format.wBitsPerSample,
                format.nBlockAlign,
            );
            eprintln!("audio: source {rate} Hz {ch} ch {bits} bit block {block}");
        }
        Ok(Reader { reader, format })
    }
}

/// The next chunk of PCM from the audio stream; `None` at end of stream (the caller rewinds).
fn read_chunk(reader: &IMFSourceReader) -> Result<Option<Vec<u8>>, String> {
    unsafe {
        let first = MF_SOURCE_READER_FIRST_AUDIO_STREAM.0 as u32;
        for _ in 0..8 {
            let mut flags = 0u32;
            let mut sample: Option<IMFSample> = None;
            reader
                .ReadSample(first, 0, None, Some(&mut flags), None, Some(&mut sample))
                .map_err(|e| format!("ReadSample: {e}"))?;
            if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
                return Ok(None);
            }
            if flags & MF_SOURCE_READERF_ERROR.0 as u32 != 0 {
                return Err("audio stream error".into());
            }
            let Some(sample) = sample else { continue };
            let buffer = sample
                .ConvertToContiguousBuffer()
                .map_err(|e| format!("buffer: {e}"))?;
            let mut ptr: *mut u8 = std::ptr::null_mut();
            let mut len = 0u32;
            if buffer.Lock(&mut ptr, Some(&mut len), None).is_err() || ptr.is_null() {
                continue;
            }
            let bytes = if len == 0 {
                Vec::new()
            } else {
                std::slice::from_raw_parts(ptr, len as usize).to_vec()
            };
            let _ = buffer.Unlock();
            if !bytes.is_empty() {
                return Ok(Some(bytes));
            }
        }
        Ok(Some(Vec::new()))
    }
}

fn play(
    path: &str,
    stop: &AtomicBool,
    mute: &AtomicBool,
    volume: &AtomicU32,
    slot: &Mutex<Option<String>>,
) -> Result<(), String> {
    let Reader { reader, format } = open_reader(path)?;
    unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance::<_, IMMDeviceEnumerator>(&CLSID_MMDEVICE_ENUMERATOR, None, CLSCTX_ALL)
                .map_err(|e| format!("enumerator: {e}"))?;
        let device = enumerator
            .GetDefaultAudioEndpoint(eRender, eConsole)
            .map_err(|e| format!("default device: {e}"))?;
        let client: IAudioClient = device
            .Activate(CLSCTX_ALL, None)
            .map_err(|e| format!("activate client: {e}"))?;
        let flags = AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;
        client
            .Initialize(
                AUDCLNT_SHAREMODE_SHARED,
                flags,
                10_000_000, // one second of shared-mode buffer
                0,
                &format,
                None,
            )
            .map_err(|e| format!("initialize: {e}"))?;
        let buffer_frames = client.GetBufferSize().map_err(|e| format!("buffer size: {e}"))?;
        let render: IAudioRenderClient = client
            .GetService()
            .map_err(|e| format!("render client: {e}"))?;
        let session: Option<ISimpleAudioVolume> = client.GetService().ok();
        let meter: Option<IAudioMeterInformation> = client
            .GetService::<IAudioMeterInformation>()
            .ok()
            .or_else(|| {
                client
                    .GetService::<IAudioSessionControl>()
                    .ok()
                    .and_then(|sc| sc.cast::<IAudioMeterInformation>().ok())
            });
        client.Start().map_err(|e| format!("start: {e}"))?;
        if std::env::var_os("RW_DEBUG").is_some() {
            let (rate, ch, bits) = (
                format.nSamplesPerSec,
                format.nChannels,
                format.wBitsPerSample,
            );
            eprintln!("audio: {rate} Hz, {ch} ch, {bits} bit, {buffer_frames} frames buffer (started)");
        }

        let block = usize::from(format.nBlockAlign.max(1));
        let mut pending: Vec<u8> = Vec::new();
        let mut rewinds = 0u32;
        let mut applied_volume: i32 = -1;

        let debug = std::env::var_os("RW_DEBUG").is_some();
        let mut next_peak = std::time::Instant::now();
        let mut fed: u64 = 0;
        let mut loops: u64 = 0;
        let mut quiet_loops: u64 = 0;
        let mut checked_signal = false;
        while !stop.load(Ordering::Relaxed) {
            if slot.lock().unwrap().as_deref() != Some(path) {
                break; // another video: reopen for it
            }
            if debug && std::time::Instant::now() >= next_peak {
                next_peak = std::time::Instant::now() + Duration::from_millis(500);
                let peak = meter.as_ref().and_then(|m| m.GetPeakValue().ok()).unwrap_or(-1.0);
                eprintln!("audio: peak {peak:.4} fed {fed} loops {loops} quiet {quiet_loops}");
            }
            let padding = client.GetCurrentPadding().unwrap_or(buffer_frames);
            let avail = buffer_frames.saturating_sub(padding);
            if avail == 0 {
                std::thread::sleep(Duration::from_millis(4));
                continue;
            }

            let vol = volume.load(Ordering::Relaxed).min(100) as i32;
            if vol != applied_volume {
                if let Some(s) = &session {
                    let _ = s.SetMasterVolume(vol as f32 / 100.0, std::ptr::null());
                }
                applied_volume = vol;
            }
            let quiet = mute.load(Ordering::Relaxed) || vol == 0;

            let need = avail as usize * block;
            while pending.len() < need && rewinds < 4 {
                match read_chunk(&reader) {
                    Ok(Some(mut bytes)) => pending.append(&mut bytes),
                    Ok(None) => {
                        rewinds += 1;
                        let _ = reader.SetCurrentPosition(&GUID::zeroed(), &PROPVARIANT::default());
                    }
                    Err(e) => return Err(e),
                }
            }

            if debug && !checked_signal && pending.len() >= 64 {
                checked_signal = true;
                let mut m: i32 = 0;
                for c in pending[..4096.min(pending.len())].chunks_exact(2) {
                    m = m.max(i32::from(i16::from_le_bytes([c[0], c[1]])).abs());
                }
                let hex: String = pending[..pending.len().min(32)]
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect();
                eprintln!("audio: first chunk max sample {m}, len {}", pending.len());
                eprintln!("audio: hex {hex}");
            }
            let ptr = render
                .GetBuffer(avail)
                .map_err(|e| format!("GetBuffer: {e}"))?;
            if quiet || pending.is_empty() {
                std::ptr::write_bytes(ptr, 0, need);
            } else {
                let take = need.min(pending.len());
                std::ptr::copy_nonoverlapping(pending.as_ptr(), ptr, take);
                if take < need {
                    std::ptr::write_bytes(ptr.add(take), 0, need - take);
                }
                pending.drain(..take);
            }
            render
                .ReleaseBuffer(avail, 0)
                .map_err(|e| format!("ReleaseBuffer: {e}"))?;
            fed += need as u64;
            loops += 1;
            if quiet {
                quiet_loops += 1;
            }
        }
        let _ = client.Stop();
    }
    Ok(())
}

/// True when the file has an audio stream (so the studio's "Audio" switch only shows when it
/// would do something, and the engine can report it in its state).
pub fn has_audio(path: &str) -> bool {
    let _ = Path::new(path);
    open_reader(path).is_ok()
}
