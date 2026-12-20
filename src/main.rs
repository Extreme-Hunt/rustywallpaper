//! RustyWallpaper engine.
//!
//!   rustywallpaper-engine --apply <video> [--fit fill|fit|stretch|center] [--run-for <secs>]
//!   rustywallpaper-engine --status
//!   rustywallpaper-engine --stop
//!
//! Single-threaded on purpose: one window parented into the desktop's `WorkerW`, one
//! Media Foundation reader, one Direct2D target, and a frame loop that paces each present
//! to the video's own timestamps.

mod audio;
mod decoder;
mod fit;
mod host;
mod pause;
mod render;
mod state;
mod switch;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, WAIT_OBJECT_0,
};
use windows::Win32::System::Threading::{
    CreateEventW, CreateMutexW, EVENT_MODIFY_STATE, OpenEventW, ResetEvent, SetEvent,
    WaitForSingleObject,
};
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DestroyWindow, DispatchMessageW, MSG, PM_REMOVE, PeekMessageW,
};
use windows::core::{PCWSTR, w};

use decoder::Frame;
use fit::Fit;

const MUTEX_NAME: PCWSTR = w!("Local\\RustyWallpaperEngine");
const STOP_EVENT: PCWSTR = w!("Local\\RustyWallpaperStop");

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match args.first().map(String::as_str) {
        Some("--apply") => apply(&args[1..]),
        Some("--switch") => switch_to(&args[1..]),
        Some("--probe") => probe(&args[1..]),
        Some("--selftest") => selftest(&args[1..]),
        Some("--stop") => stop(),
        Some("--status") => status(),
        Some("--help") | Some("-h") | Some("/?") | None => {
            help();
            if args.is_empty() { 2 } else { 0 }
        }
        Some(other) => {
            eprintln!("unknown option: {other}");
            help();
            2
        }
    };
    std::process::exit(code);
}

fn help() {
    eprintln!(
        "RustyWallpaper engine {}\n\
         \n\
         USAGE:\n\
         \x20 rustywallpaper-engine --apply <video> [--fit fill|fit|stretch|center] [--run-for <secs>]\n\
         \x20        [--max-fps <n>] [--pause-apps a.exe,b.exe] [--no-pause-fullscreen]\n\
         \x20 rustywallpaper-engine --status\n\
         \x20 rustywallpaper-engine --stop\n",
        env!("CARGO_PKG_VERSION")
    );
}

fn status() -> i32 {
    match state::read() {
        Some(s) => {
            println!("{}", state::to_json(&s));
            0
        }
        None => {
            println!("{{\"active\":false}}");
            0
        }
    }
}

/// `--probe <video> [out.bmp]`: decode one frame, print its statistics and save it as a BMP.
/// A quick way to tell a decoder problem from a presentation problem.
fn probe(args: &[String]) -> i32 {
    let Some(path) = args.first() else {
        eprintln!("--probe needs a video file");
        return 2;
    };
    let mut video = match decoder::Video::open(std::path::Path::new(path)) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("video: {e}");
            return 1;
        }
    };
    for _ in 0..600 {
        match video.next_frame() {
            Ok(Frame::Sample(_)) => break,
            Ok(_) => continue,
            Err(e) => {
                eprintln!("video: {e}");
                return 1;
            }
        }
    }
    let frame = video.frame();
    let (mut sum, mut min, mut max) = ([0u64; 3], [255u8; 3], [0u8; 3]);
    for px in frame.chunks_exact(4) {
        for c in 0..3 {
            let v = px[c];
            sum[c] += v as u64;
            min[c] = min[c].min(v);
            max[c] = max[c].max(v);
        }
    }
    let n = (frame.len() / 4).max(1) as u64;
    println!(
        "{{\"width\":{},\"height\":{},\"fps\":\"{}/{}\",\"mean_bgr\":[{},{},{}],\"min_bgr\":[{},{},{}],\"max_bgr\":[{},{},{}]}}",
        video.width, video.height, video.fps_num, video.fps_den,
        sum[0] / n, sum[1] / n, sum[2] / n,
        min[0], min[1], min[2], max[0], max[1], max[2]
    );
    let out = args.get(1).map(PathBuf::from).unwrap_or_else(|| state::dir().join("probe.bmp"));
    if let Err(e) = write_bmp(&out, video.width, video.height, frame) {
        eprintln!("write {}: {e}", out.display());
        return 1;
    }
    println!("wrote {}", out.display());
    0
}

/// `--selftest <video>`: present frames into a plain top-level window for a few seconds,
/// to tell a renderer problem from a desktop-host problem.
fn selftest(args: &[String]) -> i32 {
    let Some(path) = args.first() else {
        eprintln!("--selftest needs a video file");
        return 2;
    };
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let mut video = match decoder::Video::open(std::path::Path::new(path)) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("video: {e}");
                return 1;
            }
        };
        let hwnd = match host::create_test_window(120, 120, 1200, 720) {
            Ok(h) => h,
            Err(e) => {
                eprintln!("window: {e}");
                return 1;
            }
        };
        let mut renderer =
            match render::Renderer::new(hwnd, 1200, 720, video.width, video.height) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("renderer: {e}");
                    return 1;
                }
            };
        let started = Instant::now();
        let mut msg = MSG::default();
        let mut n = 0;
        while started.elapsed() < Duration::from_secs(6) {
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = DispatchMessageW(&msg);
            }
            match video.next_frame() {
                Ok(Frame::Sample(_)) => {
                    if let Err(e) = renderer.present(video.frame(), Fit::Fill) {
                        eprintln!("render: {e}");
                        break;
                    }
                    n += 1;
                }
                Ok(_) => {}
                Err(e) => {
                    eprintln!("video: {e}");
                    break;
                }
            }
            std::thread::sleep(Duration::from_millis(33));
        }
        eprintln!("selftest presented {n} frames");
        drop(renderer);
        let _ = DestroyWindow(hwnd);
    }
    0
}

fn write_bmp(path: &std::path::Path, w: u32, h: u32, bgra: &[u8]) -> std::io::Result<()> {
    let row = (w * 3 + 3) & !3;
    let size = 54 + row * h;
    let mut out = Vec::with_capacity(size as usize);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&54u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(w as i32).to_le_bytes());
    out.extend_from_slice(&(h as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&24u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&(row * h).to_le_bytes());
    out.extend_from_slice(&[0u8; 16]);
    for y in (0..h as usize).rev() {
        let base = y * w as usize * 4;
        for x in 0..w as usize {
            let i = base + x * 4;
            out.push(bgra[i]);
            out.push(bgra[i + 1]);
            out.push(bgra[i + 2]);
        }
        for _ in 0..(row - w * 3) {
            out.push(0);
        }
    }
    std::fs::write(path, out)
}

fn stop() -> i32 {
    unsafe {
        match OpenEventW(EVENT_MODIFY_STATE, false, STOP_EVENT) {
            Ok(event) => {
                let _ = SetEvent(event);
                let _ = CloseHandle(event);
            }
            Err(_) => {
                println!("{{\"ok\":true,\"note\":\"not running\"}}");
                return 0;
            }
        }
    }
    for _ in 0..100 {
        if state::read().is_none() {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    println!("{{\"ok\":true}}");
    0
}

/// `--switch <video> [--fit ..] [--speed ..] [--transition-ms ..]`: asks the running engine to
/// crossfade to another video. Without a running engine it is a plain `--apply`.
fn switch_to(args: &[String]) -> i32 {
    if state::read().is_none() {
        return apply(args);
    }
    let mut path: Option<String> = None;
    let mut fit: Option<String> = None;
    let mut speed: Option<f64> = None;
    let mut transition_ms: Option<u64> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--fit" => {
                i += 1;
                fit = args.get(i).cloned();
            }
            "--speed" => {
                i += 1;
                speed = args.get(i).and_then(|s| s.parse().ok());
            }
            "--transition-ms" => {
                i += 1;
                transition_ms = args.get(i).and_then(|s| s.parse().ok());
            }
            other => path = Some(other.to_string()),
        }
        i += 1;
    }
    let Some(path) = path else {
        eprintln!("--switch needs a video file");
        return 2;
    };
    let req = switch::Request {
        path: path.clone(),
        fit,
        speed,
        transition_ms,
    };
    if let Err(e) = switch::send(&req) {
        eprintln!("--switch: {e}");
        return 1;
    }
    // wait for the engine to pick it up (it polls every 150 ms)
    let deadline = Instant::now() + Duration::from_secs(3);
    while Instant::now() < deadline {
        if let Some(st) = state::read() {
            if st.path == path {
                println!("{}", state::to_json(&st));
                return 0;
            }
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    eprintln!("--switch: the engine did not take the switch");
    1
}

fn apply(args: &[String]) -> i32 {
    let mut path: Option<PathBuf> = None;
    let mut fit = Fit::Fill;
    let mut run_for: Option<u64> = None;
    let mut max_fps: Option<u32> = None;
    let mut pause_apps: Vec<String> = Vec::new();
    let mut pause_fullscreen = true;
    let mut speed: f64 = 1.0;
    let mut transition_ms: u64 = 500;
    let mut audio_on = false;
    let mut volume: u8 = 100;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--fit" => {
                i += 1;
                match args.get(i).map(String::as_str).and_then(Fit::parse) {
                    Some(f) => fit = f,
                    None => {
                        eprintln!("--fit takes fill|fit|stretch|center");
                        return 2;
                    }
                }
            }
            "--run-for" => {
                i += 1;
                run_for = args.get(i).and_then(|s| s.parse().ok());
                if run_for.is_none() {
                    eprintln!("--run-for takes seconds");
                    return 2;
                }
            }
            "--max-fps" => {
                i += 1;
                match args.get(i).and_then(|s| s.parse::<u32>().ok()) {
                    Some(n) if n > 0 => max_fps = Some(n),
                    _ => {
                        eprintln!("--max-fps takes a positive number");
                        return 2;
                    }
                }
            }
            "--pause-apps" => {
                i += 1;
                pause_apps = args
                    .get(i)
                    .map(|list| {
                        list.split(',')
                            .map(|a| a.trim().to_ascii_lowercase())
                            .filter(|a| !a.is_empty())
                            .collect()
                    })
                    .unwrap_or_default();
            }
            "--no-pause-fullscreen" => pause_fullscreen = false,
            "--speed" => {
                i += 1;
                match args.get(i).and_then(|s| s.parse::<f64>().ok()) {
                    Some(v) if (0.1..=4.0).contains(&v) => speed = v,
                    _ => {
                        eprintln!("--speed takes 0.1 to 4.0");
                        return 2;
                    }
                }
            }
            "--transition-ms" => {
                i += 1;
                transition_ms = args.get(i).and_then(|s| s.parse().ok()).unwrap_or(500);
            }
            "--audio" => audio_on = true,
            "--volume" => {
                i += 1;
                match args.get(i).and_then(|s| s.parse::<u8>().ok()) {
                    Some(v) => volume = v.min(100),
                    None => {
                        eprintln!("--volume takes 0 to 100");
                        return 2;
                    }
                }
            }
            other => path = Some(PathBuf::from(other)),
        }
        i += 1;
    }
    let Some(path) = path else {
        eprintln!("--apply needs a video file");
        return 2;
    };
    if !path.is_file() {
        eprintln!("not a file: {}", path.display());
        return 2;
    }

    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let mutex = match CreateMutexW(None, false, MUTEX_NAME) {
            Ok(h) => h,
            Err(e) => {
                eprintln!("mutex: {e}");
                return 2;
            }
        };
        if GetLastError() == ERROR_ALREADY_EXISTS {
            eprintln!("RustyWallpaper is already running — stop it first (--stop)");
            let _ = CloseHandle(mutex);
            return 2;
        }
        let stop_event = match CreateEventW(None, true, false, STOP_EVENT) {
            Ok(h) => h,
            Err(e) => {
                eprintln!("event: {e}");
                return 2;
            }
        };
        let _ = ResetEvent(stop_event);

        let host = match host::find() {
            Ok(h) => h,
            Err(e) => {
                eprintln!("desktop host: {e}");
                return 1;
            }
        };
        let mut video = match decoder::Video::open(&path) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("video: {e}");
                return 1;
            }
        };
        let hwnd = match host::create_host_window(host.worker, host.width, host.height) {
            Ok(h) => h,
            Err(e) => {
                eprintln!("window: {e}");
                return 1;
            }
        };
        let mut renderer = match render::Renderer::new(
            hwnd,
            host.width as u32,
            host.height as u32,
            video.width,
            video.height,
        ) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("renderer: {e}");
                let _ = DestroyWindow(hwnd);
                return 1;
            }
        };

        let mut info = state::State {
            pid: std::process::id(),
            path: path.display().to_string(),
            host: host.kind.to_string(),
            width: video.width,
            height: video.height,
            fps_num: video.fps_num,
            fps_den: video.fps_den,
            fit: fit.name().to_string(),
            audio: audio_on,
        };
        state::write(&info);
        println!("{}", state::to_json(&info));
        let mut sound = audio_on.then(|| audio::Audio::start(&path.display().to_string(), volume));

        let started = Instant::now();
        let mut loop_start = Instant::now();
        let mut base_pts: Option<i64> = None;
        let mut code = 0;
        let debug = std::env::var_os("RW_DEBUG").is_some();
        let mut frames = 0u64;
        let mut presents = 0u64;
        let mut msg = MSG::default();
        // --max-fps: present at most this often, dropping the frames in between. The next
        // present is scheduled from the frame actually presented, with a millisecond of
        // slack for timestamps that land a hair short of the interval (66,666,600 ns for a
        // 30 fps clip against 1/15 s = 66,666,666 ns).
        let min_interval = max_fps.map(|n| Duration::from_secs_f64(1.0 / n as f64));
        let mut next_present: Option<Instant> = None;
        // the pause rules, asked four times a second
        let mut last_check = started.checked_sub(Duration::from_secs(1)).unwrap_or(started);
        let mut paused_since: Option<Instant> = None;
        // --speed: above 1 the frames in between are dropped (every stride-th frame is shown,
        // paced at the compressed time); below 1 each frame simply holds longer
        let mut stride = if speed > 1.0 {
            speed.round().max(1.0) as u64
        } else {
            1
        };
        let mut decoded = 0u64;
        // --switch: the studio's request to crossfade to another video while running
        let mut last_switch_check = started.checked_sub(Duration::from_secs(1)).unwrap_or(started);
        'run: loop {
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = DispatchMessageW(&msg);
            }
            if WaitForSingleObject(stop_event, 0) == WAIT_OBJECT_0 {
                break;
            }
            if let Some(limit) = run_for {
                if started.elapsed() >= Duration::from_secs(limit) {
                    break;
                }
            }
            if last_check.elapsed() >= Duration::from_millis(250) {
                last_check = Instant::now();
                let now = pause::reason(&pause_apps, pause_fullscreen);
                match (&paused_since, now) {
                    (None, Some(why)) => {
                        paused_since = Some(Instant::now());
                        if let Some(a) = &sound {
                            a.set_muted(true);
                        }
                        if debug {
                            eprintln!("paused: {}", why.label());
                        }
                    }
                    (Some(since), None) => {
                        // the video's clock resumes where it stopped
                        let held = since.elapsed();
                        loop_start += held;
                        paused_since = None;
                        if let Some(a) = &sound {
                            a.set_muted(false);
                        }
                        if debug {
                            eprintln!("resumed after {:.2}s", held.as_secs_f64());
                        }
                    }
                    _ => {}
                }
            }
            if paused_since.is_some() {
                // hold the frame: no decode, no present, until the app is gone
                std::thread::sleep(Duration::from_millis(80));
                continue;
            }
            if last_switch_check.elapsed() >= Duration::from_millis(150) {
                last_switch_check = Instant::now();
                if let Some(req) = switch::take() {
                    match decoder::Video::open(std::path::Path::new(&req.path)) {
                        Ok(mut nv) => {
                            let mut got = false;
                            for _ in 0..8 {
                                match nv.next_frame() {
                                    Ok(Frame::Sample(_)) => {
                                        got = true;
                                        break;
                                    }
                                    Ok(_) => continue,
                                    Err(e) => {
                                        eprintln!("switch: {e}");
                                        break;
                                    }
                                }
                            }
                            if got {
                                let old_frame = video.frame().to_vec();
                                let new_fit = req.fit.as_deref().and_then(Fit::parse).unwrap_or(fit);
                                let new_speed = req.speed.unwrap_or(speed).clamp(0.1, 4.0);
                                let ms = req.transition_ms.unwrap_or(transition_ms);
                                if debug {
                                    eprintln!("switch: {} -> {} ({} ms)", info.fit, req.path, ms);
                                }
                                // same size: the two bitmaps already fit both frames and the
                                // crossfade runs; another size: hard cut (the bitmaps are
                                // rebuilt for the new frame and the old one no longer fits)
                                let same_size = (video.width, video.height) == (nv.width, nv.height);
                                let fade_start = Instant::now();
                                let mut faded = false;
                                if ms > 0 && same_size {
                                    match renderer.fade_begin(&old_frame, nv.frame()) {
                                        Ok(()) => {
                                            faded = true;
                                            let steps = ((ms as f64 / 16.0).ceil() as u32).max(1);
                                            for step in 1..=steps {
                                                let t = step as f32 / steps as f32;
                                                if let Err(e) = renderer.fade_step(new_fit, t) {
                                                    eprintln!("switch fade: {e}");
                                                    break;
                                                }
                                                let due = fade_start
                                                    + Duration::from_millis(
                                                        ms * step as u64 / steps as u64,
                                                    );
                                                while Instant::now() < due {
                                                    std::thread::sleep(
                                                        due.saturating_duration_since(Instant::now())
                                                            .min(Duration::from_millis(4)),
                                                    );
                                                }
                                                while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                                                    let _ = DispatchMessageW(&msg);
                                                }
                                            }
                                        }
                                        Err(e) => eprintln!("switch fade: {e}"),
                                    }
                                }
                                if !faded {
                                    if let Err(e) = renderer.set_video_size(nv.width, nv.height) {
                                        eprintln!("switch: {e}");
                                    }
                                    if let Err(e) = renderer.present(nv.frame(), new_fit) {
                                        eprintln!("switch: {e}");
                                    }
                                }
                                if debug {
                                    eprintln!("switch: fade took {:?}", fade_start.elapsed());
                                }
                                video = nv;
                                fit = new_fit;
                                speed = new_speed;
                                stride = if speed > 1.0 {
                                    speed.round().max(1.0) as u64
                                } else {
                                    1
                                };
                                decoded = 0;
                                loop_start = Instant::now();
                                base_pts = None;
                                next_present = None;
                                info.path = req.path.clone();
                                info.fit = fit.name().to_string();
                                info.width = video.width;
                                info.height = video.height;
                                info.fps_num = video.fps_num;
                                info.fps_den = video.fps_den;
                                state::write(&info);
                                if let Some(a) = &sound {
                                    a.switch(&req.path);
                                }
                                if debug {
                                    eprintln!("switch: now playing {}", req.path);
                                }
                            }
                        }
                        Err(e) => eprintln!("switch: {e}"),
                    }
                }
            }
            match video.next_frame() {
                Ok(Frame::Looped) => {
                    loop_start = Instant::now();
                    base_pts = None;
                }
                Ok(Frame::Skip) => {}
                Ok(Frame::Sample(pts)) => {
                    decoded += 1;
                    if stride > 1 && decoded % stride != 0 {
                        continue;
                    }
                    let base = *base_pts.get_or_insert(pts);
                    let offset = (pts - base).max(0) as u64;
                    let target = loop_start
                        + Duration::from_nanos((offset as f64 * 100.0 / speed) as u64);
                    if let Some(sched) = next_present {
                        if target + Duration::from_millis(1) < sched {
                            continue;
                        }
                    }
                    frames += 1;
                    if debug && frames % 30 == 1 {
                        eprintln!(
                            "frame {frames} pts={pts} offset_ms={:.1} late_ms={:.1}",
                            offset as f64 / 10_000.0,
                            Instant::now().saturating_duration_since(target).as_secs_f64() * 1000.0
                        );
                    }
                    while Instant::now() < target {
                        while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                            let _ = DispatchMessageW(&msg);
                        }
                        if WaitForSingleObject(stop_event, 0) == WAIT_OBJECT_0 {
                            break 'run;
                        }
                        let remain = target.saturating_duration_since(Instant::now());
                        std::thread::sleep(remain.min(Duration::from_millis(4)));
                    }
                    if let Err(e) = renderer.present(video.frame(), fit) {
                        eprintln!("render: {e}");
                        code = 1;
                        break;
                    }
                    presents += 1;
                    next_present = min_interval.map(|min| target + min);
                }
                Err(e) => {
                    eprintln!("video: {e}");
                    code = 1;
                    break;
                }
            }
        }
        if let Some(mut a) = sound.take() {
            a.stop();
        }
        drop(renderer);
        let _ = DestroyWindow(hwnd);
        if debug {
            eprintln!(
                "frames={frames} presents={presents} elapsed={:?}",
                started.elapsed()
            );
        }
        state::remove();
        let _ = CloseHandle(stop_event);
        let _ = CloseHandle(mutex);
        code
    }
}
