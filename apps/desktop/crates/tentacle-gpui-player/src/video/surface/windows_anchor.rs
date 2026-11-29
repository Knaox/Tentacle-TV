//! Windows : la fenêtre de GPUI (son `HWND`), le périphérique DirectComposition de la surface et
//! les noms des formats de la chaîne de mpv (preuve HDR des bancs).

use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::Foundation::{HMODULE, HWND};
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
use windows::Win32::Graphics::Direct3D11::{
    D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION, D3D11CreateDevice, ID3D11Device,
};
use windows::Win32::Graphics::DirectComposition::{DCompositionCreateDevice, IDCompositionDevice};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_FORMAT, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_FORMAT_R10G10B10A2_UNORM,
    DXGI_FORMAT_R16G16B16A16_FLOAT,
};
use windows::Win32::Graphics::Dxgi::{IDXGIAdapter, IDXGIDevice};
use windows::core::Interface;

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

/// Le périphérique DirectComposition de la surface (sur un périphérique D3D11 matériel, comme
/// `dcomp_context_windows.cpp`).
pub(super) fn composition_device() -> Option<IDCompositionDevice> {
    let mut device: Option<ID3D11Device> = None;
    // SAFETY : appels COM documentés ; les sorties sont à nous.
    unsafe {
        D3D11CreateDevice(
            None::<&IDXGIAdapter>,
            D3D_DRIVER_TYPE_HARDWARE,
            HMODULE::default(),
            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            None,
        )
        .ok()?;
        let dxgi: IDXGIDevice = device?.cast().ok()?;
        DCompositionCreateDevice(&dxgi).ok()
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
