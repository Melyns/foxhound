//! Optional in-game performance monitor (F2): a small top-left overlay.

#[cfg(windows)]
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
#[cfg(windows)]
use std::sync::OnceLock;
#[cfg(windows)]
use std::thread;
#[cfg(windows)]
use std::time::{Duration, Instant};

#[cfg(windows)]
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
#[cfg(windows)]
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::core::Interface;
#[cfg(windows)]
use windows_sys::Win32::UI::WindowsAndMessaging::*;

#[cfg(windows)]
static STARTED: OnceLock<()> = OnceLock::new();
#[cfg(windows)]
static VISIBLE: AtomicBool = AtomicBool::new(false);
#[cfg(windows)]
static HWND: AtomicU64 = AtomicU64::new(0);

#[cfg(windows)]
pub fn ensure_started() {
    let _ = STARTED.get_or_init(|| {
        thread::spawn(|| run());
    });
}

#[cfg(windows)]
fn run() {
    unsafe {
        let class = "FoxhoundPerfMonitor\0".encode_utf16().collect::<Vec<u16>>();
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(wndproc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: std::ptr::null_mut(),
            hIcon: std::ptr::null_mut(),
            hCursor: std::ptr::null_mut(),
            hbrBackground: std::ptr::null_mut(),
            lpszMenuName: std::ptr::null(),
            lpszClassName: class.as_ptr(),
            hIconSm: std::ptr::null_mut(),
        };
        RegisterClassExW(&wc);
        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            class.as_ptr(),
            "Foxhound Perf\0".encode_utf16().collect::<Vec<u16>>().as_ptr(),
            WS_POPUP | WS_VISIBLE,
            8,
            8,
            260,
            120,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        );
        HWND.store(hwnd as u64, Ordering::Relaxed);
        ShowWindow(hwnd, SW_HIDE);
        // message loop
        let mut msg = MSG::default();
        let mut last = Instant::now();
        let mut last_frames = crate::queue::presents_so_far();
        let mut last_fg = crate::streamline::fg_shown_all();
        loop {
            while PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                if msg.message == WM_QUIT {
                    return;
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            // F2 toggle
            let f2 = (windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(0x71) as u16 & 0x8000) != 0;
            // simple edge: toggle when pressed (debounce by sleep)
            static mut LAST_F2: bool = false;
            let last_f2 = LAST_F2;
            if f2 && !last_f2 {
                let v = !VISIBLE.load(Ordering::Relaxed);
                VISIBLE.store(v, Ordering::Relaxed);
                if v {
                    ShowWindow(hwnd, SW_SHOW);
                } else {
                    ShowWindow(hwnd, SW_HIDE);
                }
            }
            LAST_F2 = f2;
            if last.elapsed() >= Duration::from_secs(1) {
                last = Instant::now();
                let frames = crate::queue::presents_so_far();
                let fps = frames.saturating_sub(last_frames) as f64;
                last_frames = frames;
                let fg = crate::streamline::fg_shown_all();
                let fg_fps = fg.saturating_sub(last_fg) as f64;
                last_fg = fg;
                let (w, h) = crate::dxgi::display_size();
                let (ram_used, ram_total) = system_ram();
                let (vram_used, vram_total) = vram();
                if VISIBLE.load(Ordering::Relaxed) {
                    let text = format!(
                        "FPS: {:.0}\nFG FPS: {:.0}\nRes: {}x{}\nRAM: {:.1}/{:.1} GB\nVRAM: {:.1}/{:.1} GB\n(F2 toggle)",
                        fps, fg_fps, w, h, ram_used as f64 / 1e9, ram_total as f64 / 1e9, vram_used as f64 / 1e9, vram_total as f64 / 1e9
                    );
                    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
                    SetWindowTextW(hwnd, wide.as_ptr());
                }
            }
            thread::sleep(Duration::from_millis(16));
        }
    }
}

#[cfg(windows)]
unsafe fn system_ram() -> (u64, u64) {
    let mut ms = MEMORYSTATUSEX {
        dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
        dwMemoryLoad: 0,
        ullTotalPhys: 0,
        ullAvailPhys: 0,
        ullTotalPageFile: 0,
        ullAvailPageFile: 0,
        ullTotalVirtual: 0,
        ullAvailVirtual: 0,
        ullAvailExtendedVirtual: 0,
    };
    if unsafe { GlobalMemoryStatusEx(&mut ms) } != 0 {
        let used = ms.ullTotalPhys - ms.ullAvailPhys;
        (used, ms.ullTotalPhys)
    } else {
        (0, 0)
    }
}

#[cfg(windows)]
unsafe fn vram() -> (u64, u64) {
    use windows::Win32::Graphics::Dxgi::*;
    let factory: IDXGIFactory4 = match unsafe { CreateDXGIFactory1() } { Ok(f) => f, Err(_) => return (0, 0) };
    let adapter = match unsafe { factory.EnumAdapters(0) } { Ok(a) => a, Err(_) => return (0, 0) };
    let adapter3: IDXGIAdapter3 = match adapter.cast() { Ok(a) => a, Err(_) => return (0, 0) };
    let mut info = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
    if unsafe { adapter3.QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &mut info) }.is_err() {
        return (0, 0);
    }
    (info.CurrentUsage, info.Budget)
}

#[cfg(windows)]
unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}
