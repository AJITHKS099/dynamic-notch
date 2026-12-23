//! A movable, always-on-top web window that opens under the island.

use raw_window_handle::{HandleError, HasWindowHandle, RawWindowHandle, Win32WindowHandle, WindowHandle};
use std::cell::RefCell;
use std::num::NonZeroIsize;
use windows::core::{w, Result, HSTRING};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Gdi::{CreateSolidBrush, HBRUSH};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;
use wry::dpi::{PhysicalPosition, PhysicalSize};
use wry::{Rect, WebContext, WebView, WebViewBuilder};

struct H(HWND);
impl HasWindowHandle for H {
    fn window_handle(&self) -> std::result::Result<WindowHandle<'_>, HandleError> {
        let h = NonZeroIsize::new(self.0 .0 as isize).ok_or(HandleError::Unavailable)?;
        Ok(unsafe { WindowHandle::borrow_raw(RawWindowHandle::Win32(Win32WindowHandle::new(h))) })
    }
}

struct Open {
    hwnd: isize,
    tag: String,
    view: WebView,
}
thread_local! {
    static OPEN: RefCell<Option<Open>> = const { RefCell::new(None) };
    static CTX: RefCell<Option<WebContext>> = const { RefCell::new(None) };
}

fn bounds(h: HWND) -> Rect {
    let mut c = RECT::default();
    let _ = unsafe { GetClientRect(h, &mut c) };
    Rect { position: PhysicalPosition::new(0, 0).into(), size: PhysicalSize::new(c.right.max(1) as u32, c.bottom.max(1) as u32).into() }
}

extern "system" fn proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match m {
        WM_SIZE => {
            OPEN.with(|o| {
                if let Ok(o) = o.try_borrow() {
                    if let Some(o) = o.as_ref().filter(|o| o.hwnd == h.0 as isize) {
                        let _ = o.view.set_bounds(bounds(h));
                    }
                }
            });
            LRESULT(0)
        }
        WM_CLOSE => {
            let old = OPEN.with(|o| o.try_borrow_mut().ok().and_then(|mut o| o.take()));
            drop(old);
            unsafe {
                let _ = DestroyWindow(h);
            }
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(h, m, wp, lp) },
    }
}

/// The tag of the open drawer, if any.
pub fn current() -> Option<String> {
    OPEN.with(|o| o.try_borrow().ok().and_then(|o| o.as_ref().map(|o| o.tag.clone())))
}

pub fn close() {
    let h = OPEN.with(|o| o.borrow().as_ref().map(|o| o.hwnd));
    if let Some(h) = h {
        unsafe { SendMessageW(HWND(h as _), WM_CLOSE, None, None) };
    }
}

/// Opens `url` centred at `cx`, below `top`, both in pixels.
pub fn open(tag: &str, title: &str, url: &str, cx: i32, top: i32, w: i32, h: i32) -> Result<()> {
    close();
    unsafe {
        let inst = GetModuleHandleW(None)?.into();
        let class = w!("DynamicIslandDrawer");
        let wc = WNDCLASSW { lpfnWndProc: Some(proc), hInstance: inst, lpszClassName: class, hCursor: LoadCursorW(None, IDC_ARROW)?, hbrBackground: HBRUSH(CreateSolidBrush(COLORREF(0x0C0C0C)).0), ..Default::default() };
        RegisterClassW(&wc);
        let win = CreateWindowExW(WS_EX_TOPMOST | WS_EX_TOOLWINDOW, class, &HSTRING::from(title), WS_OVERLAPPEDWINDOW & !WS_MINIMIZEBOX & !WS_MAXIMIZEBOX, cx - w / 2, top, w, h, None, None, Some(inst), None)?;
        let on: i32 = 1;
        let _ = DwmSetWindowAttribute(win, DWMWA_USE_IMMERSIVE_DARK_MODE, &on as *const _ as _, 4);
        let round = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(win, DWMWA_WINDOW_CORNER_PREFERENCE, &round as *const _ as _, 4);
        let cap = COLORREF(0x0C0C0C);
        let _ = DwmSetWindowAttribute(win, DWMWA_CAPTION_COLOR, &cap as *const _ as _, 4);
        let _ = ShowWindow(win, SW_SHOW);
        let _ = SetForegroundWindow(win);
        let view = CTX.with(|c| {
            let mut c = c.borrow_mut();
            let ctx = c.get_or_insert_with(|| WebContext::new(Some(crate::store::dir().join("web"))));
            WebViewBuilder::new_with_web_context(ctx).with_url(url).with_bounds(bounds(win)).with_background_color((12, 12, 12, 255)).build_as_child(&H(win))
        });
        match view {
            Ok(view) => {
                let _ = view.set_bounds(bounds(win));
                OPEN.with(|o| *o.borrow_mut() = Some(Open { hwnd: win.0 as isize, tag: tag.into(), view }));
                Ok(())
            }
            Err(_) => {
                let _ = DestroyWindow(win);
                Err(E_FAIL.into())
            }
        }
    }
}
