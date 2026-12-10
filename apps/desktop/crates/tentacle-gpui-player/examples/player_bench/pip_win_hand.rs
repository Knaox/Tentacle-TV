//! Bancs, Windows : la MAIN sur la fenêtre PiP, sans souris. Les zones que la fenêtre répond au
//! pointeur (`WM_NCHITTEST` envoyé à la fenêtre même : sa sous-classe répond comme au vrai
//! pointeur) ; puis un bord tiré, joué par les messages de la boucle de redimensionnement du
//! système (`WM_ENTERSIZEMOVE`, `WM_SIZING`, la taille, `WM_EXITSIZEMOVE`) : pendant le tirage
//! l'image suit la fenêtre à l'échelle, mpv ne rend à la nouvelle taille qu'au lâcher.
//! `TENTACLE_PIP_GRAB=<dossier>` : l'écran sous la fenêtre, capturé pendant et après le tirage
//! (des PPM, à regarder).

use windows::Win32::Foundation::{LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_UNKNOWN;
use windows::Win32::Graphics::Direct3D11::{
    D3D11_CPU_ACCESS_READ, D3D11_CREATE_DEVICE_FLAG, D3D11_MAP_READ, D3D11_SDK_VERSION, D3D11_TEXTURE2D_DESC,
    D3D11_USAGE_STAGING, D3D11CreateDevice, ID3D11Texture2D,
};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, DXGI_OUTDUPL_FRAME_INFO, IDXGIAdapter1, IDXGIFactory1, IDXGIOutput1,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GA_ROOT, GetAncestor, GetWindowRect, HTBOTTOMRIGHT, HTCLIENT, HTLEFT, HTRIGHT, HTTOP, HTTOPLEFT, SWP_NOACTIVATE,
    SWP_NOZORDER, SendMessageW, SetWindowPos, WM_ENTERSIZEMOVE, WM_EXITSIZEMOVE, WM_NCHITTEST, WM_SIZING, WMSZ_TOPLEFT,
    WindowFromPoint,
};
use windows::core::Interface;

use super::super::cycles;
use crate::report::{Report, pause};
use crate::stage::BenchStage;
use tentacle_gpui_player::contract::PipMode;

type Handle = gpui::WindowHandle<BenchStage>;

/// Le cadre de la fenêtre PiP à l'écran (pixels) et la fenêtre elle-même.
fn pip_window(handle: Handle, cx: &mut gpui::AsyncApp) -> Option<(windows::Win32::Foundation::HWND, RECT)> {
    let (frame, k) = handle
        .update(cx, |s, window, cx| {
            (s.player.read(cx).pip_frame(), f64::from(window.scale_factor()))
        })
        .ok()?;
    let (x, y, w, h) = frame?;
    let center = POINT {
        x: ((x + w / 2.0) * k) as i32,
        y: ((y + h / 2.0) * k) as i32,
    };
    // SAFETY : lectures sur des fenêtres vivantes du processus.
    unsafe {
        let hwnd = GetAncestor(WindowFromPoint(center), GA_ROOT);
        let mut rect = RECT::default();
        GetWindowRect(hwnd, &mut rect).ok()?;
        Some((hwnd, rect))
    }
}

/// La zone que la fenêtre répond au pointeur en `(x, y)` (pixels d'écran).
fn hit(hwnd: windows::Win32::Foundation::HWND, x: i32, y: i32) -> u32 {
    let lparam = LPARAM(((y & 0xffff) << 16 | (x & 0xffff)) as isize);
    // SAFETY : un message à une fenêtre vivante du processus, du fil qui la tient.
    unsafe { SendMessageW(hwnd, WM_NCHITTEST, None, Some(lparam)) }.0 as u32
}

pub async fn check(handle: Handle, cx: &mut gpui::AsyncApp, report: &mut Report) {
    let Some((hwnd, r)) = pip_window(handle, cx) else {
        return report.check("la fenêtre PiP est à l'écran", false, "introuvable");
    };
    let (mid_x, mid_y) = ((r.left + r.right) / 2, (r.top + r.bottom) / 2);
    let floating = cycles::mode() == PipMode::Floating;
    // Ancrée (coin en bas à droite tenu) : gauche, haut et leur coin ; flottante : tout.
    let free = if floating { HTRIGHT } else { HTCLIENT };
    let cases = [
        ("bord gauche", hit(hwnd, r.left + 3, mid_y), HTLEFT),
        ("bord haut", hit(hwnd, mid_x, r.top + 3), HTTOP),
        (
            "coin, 20 px le long du haut",
            hit(hwnd, r.left + 20, r.top + 3),
            HTTOPLEFT,
        ),
        (
            "coin, 20 px le long de la gauche",
            hit(hwnd, r.left + 3, r.top + 20),
            HTTOPLEFT,
        ),
        ("bord droit", hit(hwnd, r.right - 3, mid_y), free),
        ("milieu de l'image", hit(hwnd, mid_x, mid_y), HTCLIENT),
        (
            "bouton du haut (à 10 px des bords)",
            hit(hwnd, r.left + 10, r.top + 10),
            HTCLIENT,
        ),
    ];
    for (name, got, want) in cases {
        report.check(
            &format!("prise : {name}"),
            got == want,
            format!("zone {got}, attendue {want}"),
        );
    }
    if floating {
        let got = hit(hwnd, r.right - 20, r.bottom - 3);
        report.check("prise : coin bas droit", got == HTBOTTOMRIGHT, format!("zone {got}"));
    }
    pull(handle, cx, report, hwnd, r).await;
}

/// Le coin haut gauche tiré de 25 % : la garde du système, la taille, le lâcher.
async fn pull(
    handle: Handle,
    cx: &mut gpui::AsyncApp,
    report: &mut Report,
    hwnd: windows::Win32::Foundation::HWND,
    r: RECT,
) {
    let shots = std::env::var("TENTACLE_PIP_GRAB").ok();
    let grow = (r.right - r.left) / 4;
    let mut proposed = RECT {
        left: r.left - grow,
        top: r.top - grow,
        ..r
    };
    // SAFETY : les messages de la boucle du système, à une fenêtre vivante, de son fil ; le
    // cadre proposé vit le temps de l'appel.
    unsafe {
        SendMessageW(hwnd, WM_ENTERSIZEMOVE, None, None);
        SendMessageW(
            hwnd,
            WM_SIZING,
            Some(WPARAM(WMSZ_TOPLEFT as usize)),
            Some(LPARAM(&raw mut proposed as isize)),
        );
        let (w, h) = (proposed.right - proposed.left, proposed.bottom - proposed.top);
        let _ = SetWindowPos(
            hwnd,
            None,
            proposed.left,
            proposed.top,
            w,
            h,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
    let ratio = f64::from(proposed.right - proposed.left) / f64::from(proposed.bottom - proposed.top);
    report.fact("tirage_propose_garde", format!("{proposed:?} (ratio {ratio:.3})"));
    pause(cx, 300).await;
    let during = handle.update(cx, |s, _, cx| s.player.read(cx).diagnostics()).ok();
    if let Some(dir) = &shots {
        shot(dir, "pendant", &proposed);
    }
    // SAFETY : comme plus haut.
    unsafe {
        SendMessageW(hwnd, WM_EXITSIZEMOVE, None, None);
    }
    pause(cx, 800).await;
    let after = handle.update(cx, |s, _, cx| s.player.read(cx).diagnostics()).ok();
    if let Some(dir) = &shots {
        shot(dir, "apres", &proposed);
    }
    let pixels = |d: &Option<serde_json::Value>| d.as_ref().map(|d| d["pixels"].clone()).unwrap_or_default();
    report.check(
        "pendant le tirage, mpv garde sa taille ; au lâcher il rend à la nouvelle",
        pixels(&during) != pixels(&after)
            && pixels(&after)[0].as_f64() == Some(f64::from(proposed.right - proposed.left)),
        format!("pendant {} ; après {}", pixels(&during), pixels(&after)),
    );
}

/// Avec `TENTACLE_PIP_GRAB` et `TENTACLE_PIP_FLIGHT_MS` (l'envol étiré) : l'écran entier au milieu
/// de l'envol qui commence (`envol-<n>.ppm`), sur un fil à part.
pub fn grab_flight() {
    static COUNT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let (Ok(dir), Some(ms)) = (
        std::env::var("TENTACLE_PIP_GRAB"),
        std::env::var("TENTACLE_PIP_FLIGHT_MS")
            .ok()
            .and_then(|v| v.parse::<u64>().ok()),
    ) else {
        return;
    };
    let n = COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    std::thread::spawn(move || {
        // L'entrée attend que le fil de l'interface réponde avant de partir (≈ 150 ms).
        std::thread::sleep(std::time::Duration::from_millis(ms / 2 + 150));
        let screen = RECT {
            left: 16,
            top: 16,
            right: 1920 - 16,
            bottom: 1080 - 16,
        };
        shot(&dir, &format!("envol-{n}"), &screen);
    });
}

/// L'écran sous `r` (et autour), écrit en PPM dans `dir` (`<nom>.ppm`).
fn shot(dir: &str, name: &str, r: &RECT) {
    let path = std::path::Path::new(dir).join(format!("{name}.ppm"));
    // Avec 16 px autour : les bords de l'image se voient.
    let around = RECT {
        left: r.left - 16,
        top: r.top - 16,
        right: r.right + 16,
        bottom: r.bottom + 16,
    };
    match grab(&around) {
        Ok((w, h, rgb)) => {
            let mut out = format!("P6 {w} {h} 255\n").into_bytes();
            out.extend_from_slice(&rgb);
            let _ = std::fs::write(&path, out);
            eprintln!("[pip-win] capture {}", path.display());
        }
        Err(e) => eprintln!("[pip-win] capture impossible : {e}"),
    }
}

/// Une image de l'écran (Desktop Duplication), la région `r` en RVB.
fn grab(r: &RECT) -> Result<(i32, i32, Vec<u8>), String> {
    let e = |e: windows::core::Error| e.to_string();
    // SAFETY : appels COM d'un fil à nous ; tout ce qui est créé ici y meurt.
    unsafe {
        let factory: IDXGIFactory1 = CreateDXGIFactory1().map_err(e)?;
        let adapter: IDXGIAdapter1 = factory.EnumAdapters1(0).map_err(e)?;
        let output = adapter.EnumOutputs(0).map_err(e)?.cast::<IDXGIOutput1>().map_err(e)?;
        let (mut device, mut context) = (None, None);
        D3D11CreateDevice(
            &adapter,
            D3D_DRIVER_TYPE_UNKNOWN,
            Default::default(),
            D3D11_CREATE_DEVICE_FLAG(0),
            None,
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            Some(&mut context),
        )
        .map_err(e)?;
        let (device, context) = (device.ok_or("périphérique")?, context.ok_or("contexte")?);
        let duplication = output.DuplicateOutput(&device).map_err(e)?;
        // La première image d'une duplication neuve peut être vide : une image vraiment présentée.
        let mut texture = None;
        for _ in 0..20 {
            let (mut info, mut resource) = (DXGI_OUTDUPL_FRAME_INFO::default(), None);
            if duplication.AcquireNextFrame(200, &mut info, &mut resource).is_err() {
                continue;
            }
            if info.LastPresentTime != 0 {
                texture = resource;
                break;
            }
            let _ = duplication.ReleaseFrame();
        }
        let texture: ID3D11Texture2D = texture.ok_or("aucune image présentée")?.cast().map_err(e)?;
        let mut desc = D3D11_TEXTURE2D_DESC::default();
        texture.GetDesc(&mut desc);
        desc.Usage = D3D11_USAGE_STAGING;
        desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
        desc.BindFlags = 0;
        desc.MiscFlags = 0;
        let mut staging = None;
        device.CreateTexture2D(&desc, None, Some(&mut staging)).map_err(e)?;
        let staging = staging.ok_or("copie")?;
        context.CopyResource(&staging, &texture);
        let _ = duplication.ReleaseFrame();
        let mut map = Default::default();
        context.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut map)).map_err(e)?;
        let (x0, y0) = (r.left.max(0), r.top.max(0));
        let (x1, y1) = (r.right.min(desc.Width as i32), r.bottom.min(desc.Height as i32));
        let mut rgb = Vec::with_capacity(((x1 - x0) * (y1 - y0) * 3) as usize);
        for y in y0..y1 {
            let row = (map.pData as *const u8).add(y as usize * map.RowPitch as usize);
            for x in x0..x1 {
                let px = row.add(x as usize * 4);
                rgb.extend_from_slice(&[*px.add(2), *px.add(1), *px]); // BGRA → RVB
            }
        }
        context.Unmap(&staging, 0);
        Ok((x1 - x0, y1 - y0, rgb))
    }
}
