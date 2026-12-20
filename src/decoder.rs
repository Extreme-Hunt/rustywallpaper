//! Media Foundation decode: a video file to packed BGRA frames on the CPU.
//!
//! `IMFSourceReader` is asked for its first video stream as RGB32 (Media Foundation inserts
//! its video processor for the YUV -> RGB conversion). One frame per call; at end of stream
//! the reader is rewound to the start so the wallpaper loops.

use std::path::Path;
use windows::core::{GUID, HSTRING};
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;

pub enum Frame {
    /// A decoded frame is in `frame()`; carries the presentation time in 100 ns units.
    Sample(i64),
    /// End of stream: the reader has been rewound, the caller resets its clock.
    Looped,
    /// Nothing decoded this call (no sample yet); keep reading.
    Skip,
}

pub struct Video {
    reader: IMFSourceReader,
    pub width: u32,
    pub height: u32,
    pub fps_num: u32,
    pub fps_den: u32,
    pitch: usize,
    bottom_up: bool,
    buf: Vec<u8>,
}

fn err(e: windows::core::Error, what: &str) -> String {
    format!("{what}: {e}")
}

impl Video {
    pub fn open(path: &Path) -> Result<Video, String> {
        unsafe {
            MFStartup(MF_VERSION, MFSTARTUP_LITE).map_err(|e| err(e, "MFStartup"))?;
            let mut raw: Option<IMFAttributes> = None;
            MFCreateAttributes(&mut raw, 2).map_err(|e| err(e, "MFCreateAttributes"))?;
            let attrs = raw.ok_or("MFCreateAttributes returned nothing")?;
            attrs
                .SetUINT32(&MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING, 1)
                .map_err(|e| err(e, "enable video processing"))?;
            let reader = MFCreateSourceReaderFromURL(
                &HSTRING::from(path.to_string_lossy().as_ref()),
                &attrs,
            )
            .map_err(|e| err(e, "open video"))?;

            let all = MF_SOURCE_READER_ALL_STREAMS.0 as u32;
            let first = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
            reader
                .SetStreamSelection(all, false)
                .map_err(|e| err(e, "deselect streams"))?;
            reader
                .SetStreamSelection(first, true)
                .map_err(|e| err(e, "select video stream"))?;

            let native = reader
                .GetNativeMediaType(first, 0)
                .map_err(|e| err(e, "native media type"))?;
            let size = native
                .GetUINT64(&MF_MT_FRAME_SIZE)
                .map_err(|e| err(e, "frame size"))?;
            let width = (size >> 32) as u32;
            let height = (size & 0xffff_ffff) as u32;
            if width == 0 || height == 0 || width > 16384 || height > 16384 {
                return Err(format!("unsupported video size {width}x{height}"));
            }
            let (fps_num, fps_den) = match native.GetUINT64(&MF_MT_FRAME_RATE) {
                Ok(v) => (
                    ((v >> 32) as u32).max(1),
                    ((v & 0xffff_ffff) as u32).max(1),
                ),
                Err(_) => (30, 1),
            };

            let out = MFCreateMediaType().map_err(|e| err(e, "media type"))?;
            out.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)
                .map_err(|e| err(e, "major type"))?;
            out.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32)
                .map_err(|e| err(e, "subtype"))?;
            out.SetUINT64(&MF_MT_FRAME_SIZE, size)
                .map_err(|e| err(e, "output size"))?;
            out.SetUINT64(
                &MF_MT_FRAME_RATE,
                (u64::from(fps_num) << 32) | u64::from(fps_den),
            )
            .map_err(|e| err(e, "output frame rate"))?;
            reader
                .SetCurrentMediaType(first, None, &out)
                .map_err(|e| err(e, "output media type"))?;

            let current = reader
                .GetCurrentMediaType(first)
                .map_err(|e| err(e, "negotiated media type"))?;
            let stride = match current.GetUINT32(&MF_MT_DEFAULT_STRIDE) {
                Ok(v) => v as i32,
                Err(_) => (width * 4) as i32,
            };
            let row_bytes = width as usize * 4;
            let pitch = (stride.unsigned_abs() as usize).max(row_bytes);
            let buf = vec![0u8; row_bytes * height as usize];
            Ok(Video {
                reader,
                width,
                height,
                fps_num,
                fps_den,
                pitch,
                bottom_up: stride < 0,
                buf,
            })
        }
    }

    pub fn frame(&self) -> &[u8] {
        &self.buf
    }

    /// Reads the next frame into `frame()`. `Frame::Looped` means end of stream: the reader
    /// has been rewound to 0 already.
    pub fn next_frame(&mut self) -> Result<Frame, String> {
        unsafe {
            let first = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
            let mut flags = 0u32;
            let mut pts = 0i64;
            let mut sample: Option<IMFSample> = None;
            self.reader
                .ReadSample(
                    first,
                    0,
                    None,
                    Some(&mut flags),
                    Some(&mut pts),
                    Some(&mut sample),
                )
                .map_err(|e| err(e, "ReadSample"))?;
            if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
                self.reader
                    .SetCurrentPosition(&GUID::zeroed(), &PROPVARIANT::default())
                    .map_err(|e| err(e, "rewind"))?;
                return Ok(Frame::Looped);
            }
            if flags & MF_SOURCE_READERF_ERROR.0 as u32 != 0 {
                return Err("video stream error".into());
            }
            let Some(sample) = sample else {
                return Ok(Frame::Skip);
            };
            let buffer = sample
                .ConvertToContiguousBuffer()
                .map_err(|e| err(e, "contiguous buffer"))?;
            let mut ptr: *mut u8 = std::ptr::null_mut();
            let mut max_len = 0u32;
            buffer
                .Lock(&mut ptr, Some(&mut max_len), None)
                .map_err(|e| err(e, "lock buffer"))?;
            let row_bytes = self.width as usize * 4;
            let height = self.height as usize;
            let pitch = self.pitch;
            let bottom_up = self.bottom_up;
            let needed = (height.saturating_sub(1)) * pitch + row_bytes;
            let ok = !ptr.is_null() && max_len as usize >= needed;
            if ok {
                for y in 0..height {
                    let src_row = if bottom_up { height - 1 - y } else { y };
                    let src = std::slice::from_raw_parts(ptr.add(src_row * pitch), row_bytes);
                    let dst = &mut self.buf[y * row_bytes..(y + 1) * row_bytes];
                    dst.copy_from_slice(src);
                }
            }
            let _ = buffer.Unlock();
            if ok {
                Ok(Frame::Sample(pts))
            } else {
                Err(format!(
                    "frame buffer too small: {} bytes, need {needed} ({}x{}, stride {})",
                    max_len, self.width, self.height, self.pitch
                ))
            }
        }
    }
}
