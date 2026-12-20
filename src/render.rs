//! Direct2D on a flip-model DXGI swap chain: the decoded BGRA frame drawn into the
//! wallpaper window.
//!
//! Why not `ID2D1HwndRenderTarget`: that target presents through GDI redirection, and a
//! desktop shell that keeps its `Progman` without a redirection bitmap (rustyfiles' shell
//! mode wallhost uses `WS_EX_NOREDIRECTIONBITMAP`) shows no redirected pixels — not the
//! window's, not its children's. A flip-model swap chain (or DirectComposition) is the
//! surface DWM composites for such windows, which is also what Wallpaper Engine and Lively
//! use to draw behind the desktop icons.

use std::ffi::c_void;

use windows::Win32::Foundation::{HMODULE, HWND, LPARAM, RECT};
use windows::core::BOOL;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D_RECT_F, D2D_SIZE_U, D2D1_ALPHA_MODE_IGNORE, D2D1_COLOR_F, D2D1_PIXEL_FORMAT,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateDevice, D2D1_BITMAP_OPTIONS_CANNOT_DRAW, D2D1_BITMAP_OPTIONS_NONE,
    D2D1_BITMAP_OPTIONS_TARGET, D2D1_BITMAP_PROPERTIES1, D2D1_DEVICE_CONTEXT_OPTIONS_NONE,
    D2D1_INTERPOLATION_MODE_LINEAR, ID2D1Bitmap1, ID2D1Device, ID2D1DeviceContext, ID2D1Image,
};
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION, ID3D11Device,
    ID3D11DeviceContext, ID3D11Texture2D,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_ALPHA_MODE_IGNORE, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_UNKNOWN, DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    DXGI_PRESENT, DXGI_SCALING_STRETCH, DXGI_SWAP_CHAIN_DESC1, DXGI_SWAP_EFFECT_FLIP_DISCARD,
    DXGI_USAGE_RENDER_TARGET_OUTPUT, IDXGIAdapter, IDXGIDevice, IDXGIFactory2, IDXGISurface,
    IDXGISwapChain1,
};
use windows::Win32::Graphics::Gdi::{EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClientRect, GetSystemMetrics, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN,
    SM_YVIRTUALSCREEN,
};
use windows::core::Interface;

use crate::fit::Fit;

pub struct Renderer {
    _device: ID3D11Device,
    _d3d_ctx: ID3D11DeviceContext,
    _d2d_device: ID2D1Device,
    ctx: ID2D1DeviceContext,
    swapchain: IDXGISwapChain1,
    target: Option<ID2D1Bitmap1>,
    frame_bmp: ID2D1Bitmap1,
    old_bmp: ID2D1Bitmap1,
    hwnd: HWND,
    video: (u32, u32),
    client: (u32, u32),
    /// The monitors' rects inside the client area, when the window spans the whole virtual
    /// screen; empty means one picture across the whole client (any other window).
    monitors: Vec<D2D_RECT_F>,
}

fn e(err: windows::core::Error, what: &str) -> String {
    format!("{what}: {err}")
}

impl Renderer {
    pub fn new(
        hwnd: HWND,
        width: u32,
        height: u32,
        video_w: u32,
        video_h: u32,
    ) -> Result<Renderer, String> {
        unsafe {
            let mut device: Option<ID3D11Device> = None;
            let mut d3d_ctx: Option<ID3D11DeviceContext> = None;
            let flags = D3D11_CREATE_DEVICE_BGRA_SUPPORT;
            if let Err(first) = D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                HMODULE::default(),
                flags,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut d3d_ctx),
            ) {
                // A machine without a usable GPU runs on WARP; slow, but it draws.
                D3D11CreateDevice(
                    None,
                    windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_WARP,
                    HMODULE::default(),
                    flags,
                    None,
                    D3D11_SDK_VERSION,
                    Some(&mut device),
                    None,
                    Some(&mut d3d_ctx),
                )
                .map_err(|_| e(first, "D3D11CreateDevice"))?;
            }
            let device = device.ok_or("D3D11CreateDevice returned no device")?;
            let d3d_ctx = d3d_ctx.ok_or("D3D11CreateDevice returned no context")?;

            let dxgi_device: IDXGIDevice = device.cast().map_err(|x| e(x, "IDXGIDevice"))?;
            let adapter: IDXGIAdapter =
                dxgi_device.GetAdapter().map_err(|x| e(x, "GetAdapter"))?;
            let factory: IDXGIFactory2 =
                adapter.GetParent().map_err(|x| e(x, "GetParent"))?;

            let desc = DXGI_SWAP_CHAIN_DESC1 {
                Width: width.max(1),
                Height: height.max(1),
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                Stereo: false.into(),
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                BufferCount: 2,
                Scaling: DXGI_SCALING_STRETCH,
                SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
                AlphaMode: DXGI_ALPHA_MODE_IGNORE,
                Flags: 0,
            };
            let swapchain = factory
                .CreateSwapChainForHwnd(&device, hwnd, &desc, None, None::<&windows::Win32::Graphics::Dxgi::IDXGIOutput>)
                .map_err(|x| e(x, "CreateSwapChainForHwnd"))?;

            let d2d_device: ID2D1Device =
                D2D1CreateDevice(&dxgi_device, None).map_err(|x| e(x, "D2D1CreateDevice"))?;
            let ctx: ID2D1DeviceContext = d2d_device
                .CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)
                .map_err(|x| e(x, "CreateDeviceContext"))?;

            let frame_bmp = ctx
                .CreateBitmap(
                    D2D_SIZE_U {
                        width: video_w,
                        height: video_h,
                    },
                    None,
                    0,
                    &D2D1_BITMAP_PROPERTIES1 {
                        pixelFormat: D2D1_PIXEL_FORMAT {
                            format: DXGI_FORMAT_B8G8R8A8_UNORM,
                            alphaMode: D2D1_ALPHA_MODE_IGNORE,
                        },
                        dpiX: 96.0,
                        dpiY: 96.0,
                        bitmapOptions: D2D1_BITMAP_OPTIONS_NONE,
                        colorContext: Default::default(),
                    },
                )
                .map_err(|x| e(x, "CreateBitmap(frame)"))?;
            let old_bmp = ctx
                .CreateBitmap(
                    D2D_SIZE_U {
                        width: video_w,
                        height: video_h,
                    },
                    None,
                    0,
                    &D2D1_BITMAP_PROPERTIES1 {
                        pixelFormat: D2D1_PIXEL_FORMAT {
                            format: DXGI_FORMAT_B8G8R8A8_UNORM,
                            alphaMode: D2D1_ALPHA_MODE_IGNORE,
                        },
                        dpiX: 96.0,
                        dpiY: 96.0,
                        bitmapOptions: D2D1_BITMAP_OPTIONS_NONE,
                        colorContext: Default::default(),
                    },
                )
                .map_err(|x| e(x, "CreateBitmap(old)"))?;

            let (screen_w, screen_h) = (
                GetSystemMetrics(SM_CXVIRTUALSCREEN) as u32,
                GetSystemMetrics(SM_CYVIRTUALSCREEN) as u32,
            );
            let monitors = if width == screen_w && height == screen_h {
                monitor_rects()
            } else {
                Vec::new()
            };
            let mut renderer = Renderer {
                monitors,
                _device: device,
                _d3d_ctx: d3d_ctx,
                _d2d_device: d2d_device,
                ctx,
                swapchain,
                target: None,
                frame_bmp,
                old_bmp,
                hwnd,
                video: (video_w, video_h),
                client: (width.max(1), height.max(1)),
            };
            renderer.bind_target()?;
            Ok(renderer)
        }
    }

    /// Points the device context at the swap chain's current back buffer.
    unsafe fn bind_target(&mut self) -> Result<(), String> {
        unsafe {
            self.ctx.SetTarget(None::<&ID2D1Image>);
            self.target = None;
            let backbuffer: ID3D11Texture2D = self
                .swapchain
                .GetBuffer(0)
                .map_err(|x| e(x, "GetBuffer"))?;
            let surface: IDXGISurface = backbuffer.cast().map_err(|x| e(x, "IDXGISurface"))?;
            let props = D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: D2D1_PIXEL_FORMAT {
                    format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    alphaMode: D2D1_ALPHA_MODE_IGNORE,
                },
                dpiX: 96.0,
                dpiY: 96.0,
                bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
                colorContext: Default::default(),
            };
            let target = self
                .ctx
                .CreateBitmapFromDxgiSurface(&surface, Some(&props))
                .map_err(|x| e(x, "CreateBitmapFromDxgiSurface"))?;
            self.ctx.SetTarget(&target);
            self.ctx.SetDpi(96.0, 96.0);
            self.target = Some(target);
            Ok(())
        }
    }

    pub fn present(&mut self, frame: &[u8], fit: Fit) -> Result<(), String> {
        unsafe {
            self.fit_client()?;
            let (vw, _) = self.video;
            self.frame_bmp
                .CopyFromMemory(None, frame.as_ptr() as *const c_void, vw * 4)
                .map_err(|x| e(x, "CopyFromMemory"))?;
            self.draw_frame(fit)
        }
    }

    /// Crossfade step 0: loads the old and the new frame into the two bitmaps once. The steps
    /// then only change how much of the new frame lies over the old, so a 4K switch is two
    /// uploads and not two per step (which took seconds instead of the transition time).
    pub fn fade_begin(&mut self, old: &[u8], new: &[u8]) -> Result<(), String> {
        unsafe {
            self.fit_client()?;
            let (vw, _) = self.video;
            self.old_bmp
                .CopyFromMemory(None, old.as_ptr() as *const c_void, vw * 4)
                .map_err(|x| e(x, "CopyFromMemory(old)"))?;
            self.frame_bmp
                .CopyFromMemory(None, new.as_ptr() as *const c_void, vw * 4)
                .map_err(|x| e(x, "CopyFromMemory(new)"))?;
        }
        Ok(())
    }

    /// One crossfade step: `old` at full opacity under `new` at `t` (0..=1).
    pub fn fade_step(&mut self, fit: Fit, t: f32) -> Result<(), String> {
        unsafe {
            let t = t.clamp(0.0, 1.0);
            self.ctx.BeginDraw();
            let black = D2D1_COLOR_F {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 1.0,
            };
            self.ctx.Clear(Some(&black));
            if t < 1.0 {
                self.blit(&self.old_bmp, fit, 1.0);
            }
            self.blit(&self.frame_bmp, fit, t);
            self.ctx.EndDraw(None, None).map_err(|x| e(x, "EndDraw"))?;
            self.swapchain
                .Present(1, DXGI_PRESENT(0))
                .ok()
                .map_err(|x| e(x, "Present"))?;
            Ok(())
        }
    }

    /// The current frame's dimensions (the bitmaps follow the video).
    pub fn video_size(&self) -> (u32, u32) {
        self.video
    }

    /// Recreates the two frame bitmaps for a video of another size (a switch to a 4K clip
    /// from a 1080p one).
    pub fn set_video_size(&mut self, w: u32, h: u32) -> Result<(), String> {
        if self.video == (w, h) || w == 0 || h == 0 {
            return Ok(());
        }
        let props = D2D1_BITMAP_PROPERTIES1 {
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_IGNORE,
            },
            dpiX: 96.0,
            dpiY: 96.0,
            bitmapOptions: D2D1_BITMAP_OPTIONS_NONE,
            colorContext: Default::default(),
        };
        unsafe {
            let size = D2D_SIZE_U { width: w, height: h };
            self.frame_bmp = self
                .ctx
                .CreateBitmap(size, None, 0, &props)
                .map_err(|x| e(x, "CreateBitmap(frame resize)"))?;
            self.old_bmp = self
                .ctx
                .CreateBitmap(size, None, 0, &props)
                .map_err(|x| e(x, "CreateBitmap(old resize)"))?;
        }
        self.video = (w, h);
        Ok(())
    }

    /// Resizes the swap chain when the window's client area changed.
    fn fit_client(&mut self) -> Result<(), String> {
        unsafe {
            let mut r = RECT::default();
            if GetClientRect(self.hwnd, &mut r).is_ok() {
                let cw = (r.right - r.left).max(1) as u32;
                let ch = (r.bottom - r.top).max(1) as u32;
                if (cw, ch) != self.client {
                    self.ctx.SetTarget(None::<&ID2D1Image>);
                    self.target = None;
                    self.swapchain
                        .ResizeBuffers(
                            0,
                            cw,
                            ch,
                            DXGI_FORMAT_UNKNOWN,
                            windows::Win32::Graphics::Dxgi::DXGI_SWAP_CHAIN_FLAG(0),
                        )
                        .map_err(|x| e(x, "ResizeBuffers"))?;
                    self.client = (cw, ch);
                    self.bind_target()?;
                }
            }
            Ok(())
        }
    }

    fn draw_frame(&self, fit: Fit) -> Result<(), String> {
        unsafe {
            self.ctx.BeginDraw();
            let black = D2D1_COLOR_F {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 1.0,
            };
            self.ctx.Clear(Some(&black));
            self.blit(&self.frame_bmp, fit, 1.0);
            self.ctx.EndDraw(None, None).map_err(|x| e(x, "EndDraw"))?;
            self.swapchain
                .Present(1, DXGI_PRESENT(0))
                .ok()
                .map_err(|x| e(x, "Present"))?;
            Ok(())
        }
    }

    /// Draws one bitmap over the cleared target: once per monitor when the window spans the
    /// whole virtual screen, else once into the client area.
    fn blit(&self, bmp: &ID2D1Bitmap1, fit: Fit, opacity: f32) {
        let (vw, vh) = self.video;
        if self.monitors.is_empty() {
            let (dest, src) = fit_rects(
                fit,
                self.client.0 as f32,
                self.client.1 as f32,
                vw as f32,
                vh as f32,
            );
            unsafe {
                self.ctx.DrawBitmap(
                    bmp,
                    Some(&dest),
                    opacity,
                    D2D1_INTERPOLATION_MODE_LINEAR,
                    Some(&src),
                    None,
                );
            }
        } else {
            for mon in &self.monitors {
                let (mw, mh) = (mon.right - mon.left, mon.bottom - mon.top);
                let (mut dest, src) = fit_rects(fit, mw, mh, vw as f32, vh as f32);
                dest.left += mon.left;
                dest.right += mon.left;
                dest.top += mon.top;
                dest.bottom += mon.top;
                unsafe {
                    self.ctx.DrawBitmap(
                        bmp,
                        Some(&dest),
                        opacity,
                        D2D1_INTERPOLATION_MODE_LINEAR,
                        Some(&src),
                        None,
                    );
                }
            }
        }
    }
}

/// Each monitor's rect in the client area of a window that starts at the virtual screen's
/// top-left (which is where the host window sits: it is created at 0,0 inside the shell's
/// WorkerW, whose client origin is the virtual screen's top-left corner).
fn monitor_rects() -> Vec<D2D_RECT_F> {
    unsafe extern "system" fn collect(
        hmon: HMONITOR,
        _hdc: HDC,
        _rect: *mut RECT,
        lparam: LPARAM,
    ) -> BOOL {
        unsafe {
            let data = &mut *(lparam.0 as *mut (Vec<D2D_RECT_F>, i32, i32));
            let mut mi = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            if GetMonitorInfoW(hmon, &mut mi).as_bool() {
                let m = mi.rcMonitor;
                data.0.push(rect(
                    (m.left - data.1) as f32,
                    (m.top - data.2) as f32,
                    (m.right - data.1) as f32,
                    (m.bottom - data.2) as f32,
                ));
            }
        }
        BOOL(1)
    }
    unsafe {
        let mut data = (
            Vec::new(),
            GetSystemMetrics(SM_XVIRTUALSCREEN),
            GetSystemMetrics(SM_YVIRTUALSCREEN),
        );
        let _ = EnumDisplayMonitors(None, None, Some(collect), LPARAM(&mut data as *mut _ as isize));
        data.0
    }
}

fn rect(l: f32, t: f32, r: f32, b: f32) -> D2D_RECT_F {
    D2D_RECT_F {
        left: l,
        top: t,
        right: r,
        bottom: b,
    }
}

fn fit_rects(fit: Fit, cw: f32, ch: f32, vw: f32, vh: f32) -> (D2D_RECT_F, D2D_RECT_F) {
    let full_src = rect(0.0, 0.0, vw, vh);
    match fit {
        Fit::Fill => {
            let s = (cw / vw).max(ch / vh);
            let sw = cw / s;
            let sh = ch / s;
            let sx = (vw - sw) * 0.5;
            let sy = (vh - sh) * 0.5;
            (rect(0.0, 0.0, cw, ch), rect(sx, sy, sx + sw, sy + sh))
        }
        Fit::Fit => {
            let s = (cw / vw).min(ch / vh);
            let dw = vw * s;
            let dh = vh * s;
            let dx = (cw - dw) * 0.5;
            let dy = (ch - dh) * 0.5;
            (rect(dx, dy, dx + dw, dy + dh), full_src)
        }
        Fit::Stretch => (rect(0.0, 0.0, cw, ch), full_src),
        Fit::Center => {
            let dx = (cw - vw) * 0.5;
            let dy = (ch - vh) * 0.5;
            let dl = dx.max(0.0);
            let dt = dy.max(0.0);
            let dr = (dx + vw).min(cw).max(dl + 1.0);
            let db = (dy + vh).min(ch).max(dt + 1.0);
            (
                rect(dl, dt, dr, db),
                rect(dl - dx, dt - dy, dr - dx, db - dy),
            )
        }
    }
}
