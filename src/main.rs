//! fInk · 一笔成式: draw one closed outline, and a chain of Fourier circles
//! redraws it as one formula z(t), for Gizlet handhelds and desktops, in
//! Rust + raylib.
//!
//! Environment:
//! - `GIZLET_LANG=en`: English (Simplified Chinese otherwise).
//! - `GIZLET_INPUT_CONFIG`: path to a Gizlet input mapping JSON file.
//! - `GIZLET_SWAP_AB=1`: swap the A and B buttons when no mapping file is set.
//! - `GIZLET_SAVE_DIR`: where drawings are kept (`./save` otherwise).
//! - `FINK_WINDOW=WxH`: the desktop window size (default 1280x960).
//! - `FINK_CAPTURE=FILE.png` with `FINK_SCENE` (see `capture::SCENES`): set
//!   up a scene, render one frame to a PNG and exit.
//! - `FINK_PROFILE_FRAMES=N` with `FINK_SCENE`: time N frames and exit.

// A release build on Windows is a windowed program, with no console of its own.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod capture;
mod fourier;
mod gfx;
mod i18n;
mod input;
mod name;
mod pen;
mod plot;
mod save;
mod shapes;
mod share;
mod text;
mod ui;

use raylib_sys::{self as ffi, Camera2D, ConfigFlags as F, Vector2};
use std::ffi::CString;
use std::sync::atomic::{AtomicBool, Ordering};

/// Set when the app is asked to end, as Gizlet OS does with SIGTERM when
/// the player presses FN.
static STOP: AtomicBool = AtomicBool::new(false);

#[cfg(unix)]
fn stop_on_sigterm() {
    extern "C" fn stop(_: libc::c_int) {
        STOP.store(true, Ordering::Relaxed);
    }
    unsafe { libc::signal(libc::SIGTERM, stop as extern "C" fn(libc::c_int) as libc::sighandler_t) };
}

#[cfg(not(unix))]
fn stop_on_sigterm() {}

/// Without a window system: raylib's DRM platform on the whole panel.
const KMS: bool = cfg!(feature = "gizlet-os");

fn env_size(name: &str) -> Option<(i32, i32)> {
    let v = std::env::var(name).ok()?;
    let (w, h) = v.split_once('x')?;
    Some((w.trim().parse().ok()?, h.trim().parse().ok()?))
}

/// The canvas origin on screen and its zoom, letterboxed to `cw`×`ch`.
fn view(cw: f32, ch: f32) -> (Vector2, f32) {
    let (sw, sh) = unsafe { (ffi::GetRenderWidth() as f32, ffi::GetRenderHeight() as f32) };
    let k = (sw / cw).min(sh / ch);
    (Vector2 { x: ((sw - cw * k) / 2.0).floor(), y: ((sh - ch * k) / 2.0).floor() }, k)
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--version") {
        let version = option_env!("GIZLET_APP_VERSION").unwrap_or(env!("CARGO_PKG_VERSION"));
        println!("fink {version}");
        return;
    }
    let capture = std::env::var("FINK_CAPTURE").ok();
    let profile_frames = std::env::var("FINK_PROFILE_FRAMES")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|count| (1..=10_000).contains(count));
    let scene = std::env::var("FINK_SCENE").unwrap_or_else(|_| "library".into());
    let default = match scene.as_str() {
        "cover" => (1920, 1080),
        "icon" => (1024, 1024),
        _ => (1280, 960),
    };
    let (w, h) = if KMS { (0, 0) } else { env_size("FINK_WINDOW").unwrap_or(default) };
    let mut flags = F::FLAG_VSYNC_HINT as u32;
    if !KMS {
        flags |= F::FLAG_MSAA_4X_HINT as u32;
    }
    if !KMS && capture.is_none() {
        flags |= F::FLAG_WINDOW_RESIZABLE as u32;
    }
    if capture.is_some() {
        flags |= F::FLAG_WINDOW_HIDDEN as u32;
    }
    unsafe {
        ffi::SetTraceLogLevel(if KMS { ffi::TraceLogLevel::LOG_INFO } else { ffi::TraceLogLevel::LOG_WARNING } as i32);
        ffi::SetConfigFlags(flags);
        ffi::InitWindow(w, h, c"fInk · 一笔成式".as_ptr());
        // raylib reports the window ready even when the DRM platform failed
        // (another program holding the display); then no GL context exists.
        if !ffi::IsWindowReady() || ffi::rlGetShaderIdDefault() == 0 {
            eprintln!("fink: the display could not be opened (is another program using it?)");
            std::process::exit(1);
        }
        ffi::SetExitKey(0);
        ffi::SetTargetFPS(60);
        if !KMS {
            ffi::SetWindowMinSize(320, 240);
        }
    }
    let mut device_batch = KMS.then(|| Box::new(unsafe { ffi::rlLoadRenderBatch(24, 4096) }));
    if let Some(batch) = &mut device_batch {
        unsafe { ffi::rlSetRenderBatchActive(batch.as_mut()) };
    }
    let captured = capture.is_some();
    let (canvas_w, canvas_h) = match scene.as_str() {
        "cover" if captured => (gfx::H * w as f32 / h as f32, gfx::H),
        "icon" if captured => (240.0, 240.0),
        _ => (gfx::W, gfx::H),
    };
    let cover = captured && scene == "cover";
    let mut zoom = view(canvas_w, canvas_h).1.max(1.0);
    let mut fonts = text::Fonts::new(zoom, cover);
    let mut controls = input::Controls::new();
    let lang = i18n::Lang::from_env();
    let scripted = captured || profile_frames.is_some();
    let store = if scripted { save::Store::memory() } else { save::Store::from_env() };
    let mut app = app::App::new(lang, store);
    if scripted {
        capture::setup(&mut app, &scene);
    }
    stop_on_sigterm();
    let start = unsafe { ffi::GetTime() };
    let mut samples = Vec::with_capacity(profile_frames.unwrap_or_default());
    let mut warmup = 30;
    while !unsafe { ffi::WindowShouldClose() } && !STOP.load(Ordering::Relaxed) && !app.quit {
        let frame_start = profile_frames.map(|_| std::time::Instant::now());
        let dt = unsafe { ffi::GetFrameTime() }.min(0.1);
        let now = unsafe { ffi::GetTime() } - start;
        controls.poll(dt, now);
        let (offset, k) = view(canvas_w, canvas_h);
        if k.max(1.0) != zoom {
            zoom = k.max(1.0);
            fonts = text::Fonts::new(zoom, cover);
        }
        fonts.begin_frame();
        if !captured {
            let mut input = controls.input();
            if !KMS {
                let (moved, at, click) = unsafe {
                    let d = ffi::GetMouseDelta();
                    (d.x != 0.0 || d.y != 0.0, ffi::GetMousePosition(), ffi::IsMouseButtonPressed(0))
                };
                if moved || click {
                    input.pointer = Some(((at.x - offset.x) / k, (at.y - offset.y) / k));
                }
                input.click = click;
            }
            app.update(&input, dt);
        }
        unsafe {
            ffi::BeginDrawing();
            ffi::ClearBackground(gfx::rgb(0x1E1B18));
            ffi::BeginMode2D(Camera2D { offset, target: Vector2 { x: 0.0, y: 0.0 }, rotation: 0.0, zoom: k });
            ffi::BeginScissorMode(
                offset.x as i32,
                offset.y as i32,
                (canvas_w * k).ceil() as i32,
                (canvas_h * k).ceil() as i32,
            );
        }
        match scene.as_str() {
            "cover" if captured => capture::draw_cover(&fonts, canvas_w),
            "icon" if captured => capture::draw_icon(),
            "type-sample" if captured => capture::draw_type_sample(&fonts),
            _ => app.draw(&fonts, controls.swap_ab()),
        }
        unsafe {
            ffi::EndScissorMode();
            ffi::EndMode2D();
        }
        if let Some(path) = &capture {
            unsafe {
                ffi::rlDrawRenderBatchActive();
                let image = ffi::LoadImageFromScreen();
                if let Ok(c) = CString::new(path.as_str()) {
                    ffi::ExportImage(image, c.as_ptr());
                }
                ffi::UnloadImage(image);
                ffi::EndDrawing();
            }
            break;
        }
        let work = frame_start.map(|start| start.elapsed().as_secs_f64() * 1000.0);
        unsafe { ffi::EndDrawing() };
        if let (Some(limit), Some(work), Some(frame_start)) = (profile_frames, work, frame_start) {
            if warmup > 0 {
                warmup -= 1;
            } else {
                samples.push((work, frame_start.elapsed().as_secs_f64() * 1000.0));
                if samples.len() == limit {
                    report_profile(&samples, &scene);
                    break;
                }
            }
        }
    }
    if !scripted {
        app.flush();
    }
    drop(app);
    drop(fonts);
    unsafe {
        if let Some(batch) = device_batch {
            ffi::rlSetRenderBatchActive(std::ptr::null_mut());
            ffi::rlUnloadRenderBatch(*batch);
        }
        ffi::CloseWindow();
    }
}

fn report_profile(samples: &[(f64, f64)], scene: &str) {
    let mut work: Vec<_> = samples.iter().map(|sample| sample.0).collect();
    let mut frame: Vec<_> = samples.iter().map(|sample| sample.1).collect();
    work.sort_by(f64::total_cmp);
    frame.sort_by(f64::total_cmp);
    let p95 = (samples.len() * 95).div_ceil(100) - 1;
    println!("{scene}: {} frames, work p95 {:.2} ms, paced frame p95 {:.2} ms", samples.len(), work[p95], frame[p95]);
}
