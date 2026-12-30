//! The window shown while an update is installed: the logo, the name and a running bar, as in Norvex and Norvex Files, from when the
//! installer starts until the new version's window is on screen. Only for an update that somebody asked for: the automatic ones,
//! which run as SYSTEM when nobody is connected, stay out of sight.
//!
//! The still parts come from `tools/norvex/make_splash.py`; here they are put together and the light moves.

use crate::platform::windows::{get_install_info, is_root, FLUTTER_RUNNER_WIN32_WINDOW_CLASS};
use hbb_common::{anyhow::anyhow, bail, log, ResultType};
use image::{imageops::FilterType, RgbaImage};
use std::{
    f32::consts::TAU,
    mem::{size_of, zeroed},
    path::{Path, PathBuf},
    process::Command,
    ptr::{null, null_mut},
    sync::atomic::{AtomicU32, Ordering},
    time::{Duration, Instant},
};
use winapi::{
    shared::{minwindef::*, windef::*},
    um::{
        handleapi::CloseHandle, libloaderapi::GetModuleHandleW, processthreadsapi::OpenProcess,
        synchapi::WaitForSingleObject, winbase::*, wingdi::*, winnt::*, winuser::*,
    },
};

pub const ARG: &str = "--update-splash";

const LIGHT: &[u8] = include_bytes!("../../res/norvex/splash_light.png");
const FRONT: &[u8] = include_bytes!("../../res/norvex/splash_front.png");

/// Size in logical pixels; everything below is measured in them.
const W: f32 = 520.;
const H: f32 = 300.;
const LOGO_X: f32 = 41.;
const LOGO_Y: f32 = 57.;
const LOGO: f32 = 186.;
const BAR: f32 = 4.;
/// Blue, green, red, as Windows draws.
const BACKGROUND: [f32; 3] = [10. / 255., 7. / 255., 5. / 255.];
const BLUE: [f32; 3] = [240. / 255., 181. / 255., 18. / 255.];

const FRAME: Duration = Duration::from_millis(33);
/// Everything that moves does it in whole turns of this.
const LOOP: f32 = 3.6;
const LOOK: Duration = Duration::from_millis(300);
/// A moment for the new window to draw before this one goes.
const SETTLE: Duration = Duration::from_millis(700);
/// After the installer ends without the new window being seen.
const LEFT_ALONE: Duration = Duration::from_secs(8);
const GIVE_UP: Duration = Duration::from_secs(120);

/// The process that shows the window, 0 if there is none.
static SPLASH: AtomicU32 = AtomicU32::new(0);

/// Called by the installer. Without the window the update goes on just the same.
pub fn launch() {
    if is_root() {
        return;
    }
    let started = std::env::current_exe().and_then(|exe| {
        Command::new(exe)
            .args([ARG, &std::process::id().to_string()])
            .spawn()
    });
    match started {
        Ok(child) => SPLASH.store(child.id(), Ordering::SeqCst),
        Err(err) => log::warn!("No update window: {err}"),
    }
}

/// For the installer's `taskkill`, which ends every process with the name of the program: this one stays.
pub fn taskkill_filter() -> String {
    match SPLASH.load(Ordering::SeqCst) {
        0 => String::new(),
        pid => format!(" /FI \"PID ne {pid}\""),
    }
}

/// The process of the window itself. `installer` is the process being waited for.
pub fn run(installer: Option<&str>) {
    let installer = installer.and_then(|pid| pid.parse().ok());
    if let Err(err) = show(installer) {
        log::warn!("Update window: {err}");
    }
}

/// Whether to close, `elapsed` after opening, from when the new window and the end of the installer were seen.
fn is_over(elapsed: Duration, seen: Option<Duration>, ended: Option<Duration>) -> bool {
    elapsed >= GIVE_UP
        || seen.map_or(false, |at| elapsed >= at + SETTLE)
        || ended.map_or(false, |at| elapsed >= at + LEFT_ALONE)
}

fn show(installer: Option<u32>) -> ResultType<()> {
    let installed = PathBuf::from(get_install_info().3);
    let old = main_windows(&installed);
    let mut ended = None;
    unsafe {
        let screen = GetDC(null_mut());
        let scale = (GetDeviceCaps(screen, LOGPIXELSX) as f32 / 96.).max(1.);
        ReleaseDC(null_mut(), screen);
        let scene = Scene::new(scale)?;
        let hwnd = create_window(scene.width as _, scene.height as _)?;
        // Null if it is already gone or cannot be opened: then only the new window counts.
        let installer = installer.map_or(null_mut(), |pid| OpenProcess(SYNCHRONIZE, FALSE, pid));

        let mut pixels = vec![0u8; scene.width * scene.height * 4];
        let start = Instant::now();
        let mut looked: Option<Duration> = None;
        let mut seen = None;
        let mut shown = false;
        'open: loop {
            let elapsed = start.elapsed();
            if looked.map_or(true, |at| elapsed >= at + LOOK) {
                looked = Some(elapsed);
                if seen.is_none() && main_windows(&installed).iter().any(|w| !old.contains(w)) {
                    seen = Some(elapsed);
                }
                if ended.is_none()
                    && !installer.is_null()
                    && WaitForSingleObject(installer, 0) == WAIT_OBJECT_0
                {
                    ended = Some(elapsed);
                }
            }
            if is_over(elapsed, seen, ended) {
                break;
            }
            scene.draw(&mut pixels, (elapsed.as_secs_f32() / LOOP).fract());
            if !shown {
                shown = true;
                ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            }
            put(hwnd, &pixels, scene.width as _, scene.height as _);
            std::thread::sleep(FRAME.saturating_sub(start.elapsed() - elapsed));
            let mut message: MSG = zeroed();
            while PeekMessageW(&mut message, null_mut(), 0, 0, PM_REMOVE) != 0 {
                if message.message == WM_QUIT {
                    break 'open;
                }
                DispatchMessageW(&message);
            }
        }
        if !installer.is_null() {
            CloseHandle(installer);
        }
        DestroyWindow(hwnd);
    }
    Ok(())
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

/// Hidden, in the middle of the main screen.
unsafe fn create_window(width: i32, height: i32) -> ResultType<HWND> {
    let class = wide("NorvexUpdateSplash");
    let title = wide(crate::norvex::DISPLAY_NAME);
    let instance = GetModuleHandleW(null());
    let mut desc: WNDCLASSW = zeroed();
    desc.lpfnWndProc = Some(on_message);
    desc.hInstance = instance;
    desc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
    desc.lpszClassName = class.as_ptr();
    RegisterClassW(&desc);
    let hwnd = CreateWindowExW(
        WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE,
        class.as_ptr(),
        title.as_ptr(),
        WS_POPUP,
        (GetSystemMetrics(SM_CXSCREEN) - width) / 2,
        (GetSystemMetrics(SM_CYSCREEN) - height) / 2,
        width,
        height,
        null_mut(),
        null_mut(),
        instance,
        null_mut(),
    );
    if hwnd.is_null() {
        bail!("{}", std::io::Error::last_os_error());
    }
    Ok(hwnd)
}

unsafe extern "system" fn on_message(hwnd: HWND, msg: UINT, w: WPARAM, l: LPARAM) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => MA_NOACTIVATE as _,
        // A click puts it away, should the new window never be seen.
        WM_LBUTTONDOWN | WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, w, l),
    }
}

unsafe fn put(hwnd: HWND, pixels: &[u8], width: i32, height: i32) {
    let mut info: BITMAPINFO = zeroed();
    info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as _;
    info.bmiHeader.biWidth = width;
    // Negative: the first row is the top one.
    info.bmiHeader.biHeight = -height;
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    info.bmiHeader.biCompression = BI_RGB;
    let dc = GetDC(hwnd);
    SetDIBitsToDevice(
        dc,
        0,
        0,
        width as _,
        height as _,
        0,
        0,
        0,
        height as _,
        pixels.as_ptr() as _,
        &info,
        DIB_RGB_COLORS,
    );
    ReleaseDC(hwnd, dc);
}

/// The main windows on screen of the program installed at `exe`, by process.
fn main_windows(exe: &Path) -> Vec<u32> {
    unsafe extern "system" fn each(hwnd: HWND, list: LPARAM) -> BOOL {
        let mut class = [0u16; 64];
        let len = GetClassNameW(hwnd, class.as_mut_ptr(), class.len() as _);
        if IsWindowVisible(hwnd) != 0
            && String::from_utf16_lossy(&class[..len as usize]) == FLUTTER_RUNNER_WIN32_WINDOW_CLASS
        {
            let mut pid = 0;
            GetWindowThreadProcessId(hwnd, &mut pid);
            (*(list as *mut Vec<u32>)).push(pid);
        }
        TRUE
    }
    let mut pids: Vec<u32> = Vec::new();
    unsafe { EnumWindows(Some(each), &mut pids as *mut _ as _) };
    pids.retain(|pid| exe_of(*pid).map_or(false, |path| same_path(&path, exe)));
    pids
}

fn exe_of(pid: u32) -> Option<PathBuf> {
    let mut path = [0u16; 1024];
    let mut len = path.len() as u32;
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE, pid);
        if process.is_null() {
            return None;
        }
        let ok = QueryFullProcessImageNameW(process, 0, path.as_mut_ptr(), &mut len);
        CloseHandle(process);
        (ok != 0).then(|| PathBuf::from(String::from_utf16_lossy(&path[..len as usize])))
    }
}

fn same_path(a: &Path, b: &Path) -> bool {
    a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase()
}

/// What is drawn, at the size of the window.
struct Scene {
    width: usize,
    height: usize,
    scale: f32,
    /// Per pixel: the line, its glow, the halo of the logo and the dots.
    light: RgbaImage,
    /// The logo and the name, multiplied by their alpha.
    front: RgbaImage,
}

impl Scene {
    fn new(scale: f32) -> ResultType<Self> {
        let (width, height) = ((W * scale).round() as u32, (H * scale).round() as u32);
        let load = |png| -> ResultType<RgbaImage> {
            let picture = image::load_from_memory(png)
                .map_err(|err| anyhow!("{err}"))?
                .into_rgba8();
            Ok(image::imageops::resize(
                &picture,
                width,
                height,
                FilterType::Triangle,
            ))
        };
        Ok(Self {
            width: width as _,
            height: height as _,
            scale,
            light: load(LIGHT)?,
            front: load(FRONT)?,
        })
    }

    /// The picture at `t` of the loop (0 to 1), as BGRA.
    fn draw(&self, pixels: &mut [u8], t: f32) {
        let breath = 0.5 - 0.5 * (TAU * t).cos();
        let sparks: Vec<f32> = (0..self.width)
            .map(|x| sparks(x as f32 / self.width as f32, t))
            .collect();
        let bar_top = self.height - (BAR * self.scale).round() as usize;
        let bar = ((t * 3.).fract() * 1.3 - 0.3) * self.width as f32;
        let bar = bar..bar + 0.3 * self.width as f32;
        let layers = self.light.pixels().zip(self.front.pixels());
        for (i, (out, (light, front))) in pixels.chunks_exact_mut(4).zip(layers).enumerate() {
            let (column, row) = (i % self.width, i / self.width);
            let [line, glow, halo, dot] = light.0.map(|v| v as f32 / 255.);
            let [r, g, b, alpha] = front.0.map(|v| v as f32 / 255.);
            let spark = sparks[column];
            let blue = line * (0.35 + 0.65 * spark)
                + glow * (0.5 + 1.6 * spark)
                + halo * (0.28 + 0.30 * breath);
            let (x, y) = (column as f32 / self.scale, row as f32 / self.scale);
            let front_light = if alpha > 0. && x < LOGO_X + LOGO {
                0.94 + 0.08 * breath + 0.75 * sheen(x, y, t)
            } else {
                1.
            };
            for (c, front) in [b, g, r].into_iter().enumerate() {
                let mut v = BACKGROUND[c] + 0.13 * dot + blue * BLUE[c];
                v = v * (1. - alpha) + front * front_light;
                if row >= bar_top {
                    v = if bar.contains(&(column as f32)) {
                        BLUE[c]
                    } else {
                        v * 0.92 + 0.08
                    };
                }
                out[c] = (v.clamp(0., 1.) * 255.).round() as u8;
            }
            out[3] = 255;
        }
    }
}

/// How lit the line is at `x` (0 to 1 across the window): two sparks half a turn apart, off the window at both ends, so that one is
/// always on its way.
fn sparks(x: f32, t: f32) -> f32 {
    [t, t + 0.5]
        .into_iter()
        .map(|u| (-((x - (u.fract() * 1.6 - 0.3)) / 0.10).powi(2)).exp())
        .sum()
}

/// The light that crosses the logo in the middle of the loop.
fn sheen(x: f32, y: f32, t: f32) -> f32 {
    let across = (x - LOGO_X + (y - LOGO_Y) * 0.45) / LOGO;
    (-((across - (t * 3.4 - 0.95)) / 0.11).powi(2)).exp()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_closes_with_the_new_window_or_without_it() {
        let s = Duration::from_secs;
        assert!(!is_over(s(30), None, None));
        assert!(!is_over(s(30), Some(s(30)), None));
        assert!(is_over(s(31), Some(s(30)), None));
        assert!(!is_over(s(31), None, Some(s(30))));
        assert!(is_over(s(38), None, Some(s(30))));
        assert!(is_over(s(120), None, None));
    }

    #[test]
    fn it_draws_and_moves_at_any_scale() {
        for scale in [1., 1.25, 2.5] {
            let scene = Scene::new(scale).unwrap();
            let mut first = vec![0; scene.width * scene.height * 4];
            let mut later = first.clone();
            scene.draw(&mut first, 0.2);
            scene.draw(&mut later, 0.5);
            assert_ne!(first, later);
            assert_eq!(first[..3], [10, 7, 5]);
        }
    }
}
