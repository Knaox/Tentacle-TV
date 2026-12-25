//! Windows : la fenêtre de GPUI (son `HWND`) et les noms des formats de la chaîne de mpv (preuve HDR
//! des bancs).

use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_FORMAT, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_FORMAT_R10G10B10A2_UNORM,
    DXGI_FORMAT_R16G16B16A16_FLOAT,
};

/// La fenêtre de GPUI (son `HWND`) : là où poser la cible « en dessous ».
#[derive(Clone, Copy)]
pub struct WindowAnchor(isize);

impl WindowAnchor {
    pub fn of(window: &gpui::Window) -> Option<Self> {
        let handle = HasWindowHandle::window_handle(window).ok()?;
        let RawWindowHandle::Win32(win32) = handle.as_raw() else {
            return None;
        };
        Some(Self(win32.hwnd.get()))
    }

    pub(crate) fn hwnd(self) -> HWND {
        HWND(self.0 as *mut std::ffi::c_void)
    }
}

pub(super) fn format_name(format: DXGI_FORMAT) -> &'static str {
    match format {
        DXGI_FORMAT_R10G10B10A2_UNORM => "RGB10A2Unorm",
        DXGI_FORMAT_R16G16B16A16_FLOAT => "RGBA16Float",
        DXGI_FORMAT_R8G8B8A8_UNORM => "RGBA8Unorm",
        DXGI_FORMAT_B8G8R8A8_UNORM => "BGRA8Unorm",
        _ => "?",
    }
}
