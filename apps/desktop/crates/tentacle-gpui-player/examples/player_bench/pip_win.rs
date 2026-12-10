//! Windows : la MESURE du mouvement du PiP (entrée, retour, un cran de molette). Deux sources :
//! - l'ÉCRAN : chaque image que le compositeur présente (Desktop Duplication — `AcquireNextFrame`
//!   rend la main à chaque image du bureau qui change ; le curseur seul ne compte pas) ; une
//!   transition fluide présente une image à chaque rafraîchissement, un trou est un saut vu ;
//! - la TRACE du lecteur (`video::pip_trace`) : les gestes de fenêtre joués et leur coût, les
//!   tailles demandées à mpv et celles où il rend, ce que la couche attend de son tampon — d'où le
//!   temps où l'image à l'écran n'avait PAS la taille de son tampon (écrasée, rognée ou vide).
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use tentacle_gpui_player::video::pip_trace::{self, Mark};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_UNKNOWN;
use windows::Win32::Graphics::Direct3D11::{D3D11_CREATE_DEVICE_FLAG, D3D11_SDK_VERSION, D3D11CreateDevice};
use windows::Win32::Graphics::Dwm::{DWM_TIMING_INFO, DwmGetCompositionTimingInfo};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, DXGI_ERROR_WAIT_TIMEOUT, DXGI_OUTDUPL_FRAME_INFO, IDXGIAdapter1, IDXGIFactory1, IDXGIOutput1,
    IDXGISwapChain1,
};
use windows::core::Interface;

use crate::report::{Report, pause};
use crate::stage::BenchStage;

#[path = "pip_win_hand.rs"]
mod hand;

/// Les images présentées à l'écran, relevées sur un fil à part jusqu'à `stop` ; et, sur un autre,
/// la largeur du tampon de mpv à chacune de SES présentations (sa chaîne, sondée toutes les 1 ms).
pub struct Presents {
    stop: Arc<AtomicBool>,
    frames: Arc<Mutex<Vec<Instant>>>,
    buffers: Arc<Mutex<Vec<(Instant, f64)>>>,
    thread: Option<JoinHandle<Result<(), String>>>,
    probe: Option<JoinHandle<()>>,
}

impl Presents {
    pub fn start() -> Self {
        let (stop, frames) = (Arc::new(AtomicBool::new(false)), Arc::new(Mutex::new(Vec::new())));
        let (until, into) = (stop.clone(), frames.clone());
        let thread = std::thread::spawn(move || record(&until, &into));
        let (until, buffers) = (stop.clone(), Arc::new(Mutex::new(Vec::new())));
        let into = buffers.clone();
        let probe = std::thread::spawn(move || probe(&until, &into));
        // Le premier `AcquireNextFrame` rend l'image courante : on la laisse passer.
        std::thread::sleep(Duration::from_millis(60));
        Self {
            stop,
            frames,
            buffers,
            thread: Some(thread),
            probe: Some(probe),
        }
    }

    /// Arrête le relevé ; une erreur dit pourquoi l'écran n'a pas pu être lu.
    pub fn stop(mut self) -> (Vec<Instant>, Vec<(Instant, f64)>, Option<String>) {
        self.stop.store(true, Ordering::Relaxed);
        let error = self.thread.take().and_then(|t| t.join().ok()).and_then(Result::err);
        let _ = self.probe.take().map(JoinHandle::join);
        let frames = std::mem::take(&mut *self.frames.lock().unwrap());
        let buffers = std::mem::take(&mut *self.buffers.lock().unwrap());
        (frames, buffers, error)
    }
}

/// La largeur du tampon de mpv à chacune de ses présentations (un changement de largeur noté une
/// fois). La chaîne est tenue par la surface du lecteur pendant toute l'épreuve.
fn probe(stop: &AtomicBool, into: &Mutex<Vec<(Instant, f64)>>) {
    let (mut count, mut width) = (0_u32, 0_u32);
    while !stop.load(Ordering::Relaxed) {
        let raw = pip_trace::chain() as *mut std::ffi::c_void;
        // SAFETY : la chaîne vit tant que la surface la retient (toute la mesure) ; lecture seule.
        if let Some(chain) = unsafe { IDXGISwapChain1::from_raw_borrowed(&raw) } {
            let presented = unsafe { chain.GetLastPresentCount() }.unwrap_or(count);
            let desc = unsafe { chain.GetDesc1() }.map(|d| d.Width).unwrap_or(width);
            if presented != count && desc != width {
                width = desc;
                into.lock().unwrap().push((Instant::now(), f64::from(desc)));
            }
            count = presented;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn record(stop: &AtomicBool, frames: &Mutex<Vec<Instant>>) -> Result<(), String> {
    // SAFETY : appels COM d'un fil à nous ; tout ce qui est créé ici y meurt.
    unsafe {
        let factory: IDXGIFactory1 = CreateDXGIFactory1().map_err(|e| e.to_string())?;
        let (mut adapter_index, mut found) = (0, None);
        while found.is_none() {
            let adapter: IDXGIAdapter1 = factory.EnumAdapters1(adapter_index).map_err(|e| e.to_string())?;
            if let Ok(output) = adapter.EnumOutputs(0) {
                found = Some((adapter, output.cast::<IDXGIOutput1>().map_err(|e| e.to_string())?));
            }
            adapter_index += 1;
        }
        let (adapter, output) = found.ok_or("aucun écran")?;
        let mut device = None;
        D3D11CreateDevice(
            &adapter,
            D3D_DRIVER_TYPE_UNKNOWN,
            Default::default(),
            D3D11_CREATE_DEVICE_FLAG(0),
            None,
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            None,
        )
        .map_err(|e| e.to_string())?;
        let duplication = output
            .DuplicateOutput(&device.ok_or("pas de périphérique")?)
            .map_err(|e| e.to_string())?;
        while !stop.load(Ordering::Relaxed) {
            let (mut info, mut resource) = (DXGI_OUTDUPL_FRAME_INFO::default(), None);
            match duplication.AcquireNextFrame(50, &mut info, &mut resource) {
                Ok(()) => {
                    if info.LastPresentTime != 0 {
                        frames.lock().unwrap().push(Instant::now());
                    }
                    let _ = duplication.ReleaseFrame();
                }
                Err(e) if e.code() == DXGI_ERROR_WAIT_TIMEOUT => {}
                Err(e) => return Err(e.to_string()),
            }
        }
    }
    Ok(())
}

/// La période de rafraîchissement de l'écran, en millisecondes (le compositeur la dit).
pub fn refresh_ms() -> f64 {
    let mut info = DWM_TIMING_INFO {
        cbSize: std::mem::size_of::<DWM_TIMING_INFO>() as u32,
        ..Default::default()
    };
    // SAFETY : une structure à nous ; sans fenêtre, le minutage du compositeur entier.
    let ok = unsafe { DwmGetCompositionTimingInfo(HWND::default(), &mut info) }.is_ok();
    let rate = info.rateRefresh;
    if ok && rate.uiNumerator > 0 {
        1000.0 * f64::from(rate.uiDenominator) / f64::from(rate.uiNumerator)
    } else {
        1000.0 / 60.0
    }
}

/// Un cran de molette sur la fenêtre PiP ouverte, mesuré.
pub async fn wheel(handle: gpui::WindowHandle<BenchStage>, cx: &mut gpui::AsyncApp, report: &mut Report) {
    let measure = begin();
    let _ = handle.update(cx, |s, _, cx| s.player.update(cx, |p, _| p.pip_wheel(1.1)));
    pause(cx, 700).await;
    end("mesure_molette", measure, report);
    // Puis la main : les prises des bords et un bord tiré (`pip_win_hand.rs`).
    hand::check(handle, cx, report).await;
}

/// Une mesure commence : la trace est armée, l'écran relevé.
pub fn begin() -> (Presents, Instant) {
    hand::grab_flight();
    let presents = Presents::start();
    pip_trace::arm();
    (presents, Instant::now())
}

fn ms(from: Instant, at: Instant) -> f64 {
    at.saturating_duration_since(from).as_secs_f64() * 1000.0
}

fn width_of(mark: &Mark, field: usize) -> Option<f64> {
    mark.detail.split_whitespace().nth(field)?.parse().ok()
}

/// La mesure finit : ce que l'écran et la trace disent de la transition partie à `t0`.
pub fn end(label: &str, measure: (Presents, Instant), report: &Report) {
    let (presents, t0) = measure;
    let marks = pip_trace::take();
    let (frames, buffers, error) = presents.stop();
    let period = refresh_ms();
    let places: Vec<&Mark> = marks.iter().filter(|m| m.what == "place").collect();
    // La fin : le dernier geste qui change ce qu'on voit (fenêtre, couche, sortie de mpv).
    let settled = marks
        .iter()
        .filter(|m| matches!(m.what, "place" | "expect" | "motion-end" | "visual"))
        .map(|m| m.at)
        .chain(buffers.iter().map(|(at, _)| *at).filter(|at| *at >= t0))
        .max()
        .unwrap_or(t0);
    let span = ms(t0, settled);
    let steps: Vec<f64> = places.windows(2).map(|w| ms(w[0].at, w[1].at)).collect();
    let cost: Vec<f64> = places
        .iter()
        .filter_map(|m| width_of(m, 4))
        .map(|us| us / 1000.0)
        .collect();
    let mean = |v: &[f64]| {
        if v.is_empty() {
            0.0
        } else {
            v.iter().sum::<f64>() / v.len() as f64
        }
    };
    let max = |v: &[f64]| v.iter().copied().fold(0.0, f64::max);
    report.fact(
        &format!("{label}_gestes"),
        format!(
            "{} pas de fenêtre en {span:.0} ms (écart moyen {:.1} ms, max {:.1}) ; coût SetWindowPos moyen {:.2} ms, max {:.2} ; tailles demandées à mpv {}",
            places.len(),
            mean(&steps),
            max(&steps),
            mean(&cost),
            max(&cost),
            marks.iter().filter(|m| m.what == "output").count(),
        ),
    );
    // L'image fausse : la couche attend un tampon d'une largeur (celle de la fenêtre, ou celle que
    // la couche dit attendre), mpv en a PRÉSENTÉ un d'une autre (sa chaîne, sondée).
    let explicit = marks.iter().any(|m| m.what == "expect");
    let mut events: Vec<(Instant, Option<f64>, Option<f64>)> = marks
        .iter()
        .filter_map(|m| match m.what {
            "expect" => Some((m.at, width_of(m, 0), None)),
            "place" if !explicit => Some((m.at, width_of(m, 2), None)),
            _ => None,
        })
        .collect();
    let presented_before = buffers.iter().rev().find(|(at, _)| *at <= t0).map(|(_, w)| *w);
    events.extend(buffers.iter().map(|(at, w)| (*at, None, Some(*w))));
    events.sort_by_key(|(at, ..)| *at);
    let (mut expect, mut rendered, mut wrong, mut since) = (None::<f64>, presented_before, 0.0, t0);
    for (at, e, r) in events.into_iter().filter(|(at, ..)| *at >= t0 && *at <= settled) {
        if matches!((expect, rendered), (Some(e), Some(r)) if (e - r).abs() > 2.0) {
            wrong += ms(since, at);
        }
        since = at;
        expect = e.or(expect);
        rendered = r.or(rendered);
    }
    let shown: Vec<&Instant> = frames.iter().filter(|f| **f >= t0 && **f <= settled).collect();
    let gaps: Vec<f64> = shown.windows(2).map(|w| ms(*w[0], *w[1])).collect();
    let longest = max(&gaps).max(shown.first().map_or(span, |f| ms(t0, **f)));
    report.fact(
        &format!("{label}_ecran"),
        match error {
            Some(e) => format!("écran non relevé : {e}"),
            None => format!(
                "{} images présentées sur {:.1} rafraîchissements ({period:.1} ms) ; plus long trou {longest:.0} ms ({:.1} rafraîchissements) ; image à une autre taille que son tampon {wrong:.0} ms",
                shown.len(),
                span / period,
                longest / period,
            ),
        },
    );
    for mark in &marks {
        eprintln!(
            "[pip-win] {:>7.1} ms {:<10} {}",
            ms(t0, mark.at),
            mark.what,
            mark.detail
        );
    }
    for (at, width) in &buffers {
        eprintln!("[pip-win] {:>7.1} ms presented  {width}", ms(t0, *at));
    }
    let times: Vec<String> = shown.iter().map(|f| format!("{:.0}", ms(t0, **f))).collect();
    eprintln!("[pip-win] images à l'écran (ms) : {}", times.join(" "));
}

/// La couche dans la fenêtre PiP (points) : elle la remplit, à la taille de sa sortie (`pixels`).
pub fn layer_size(inside: &serde_json::Value, scale: f32) -> (f64, f64) {
    let k = if scale > 0.0 { f64::from(scale) } else { 1.0 };
    let side = |i: usize| inside["pixels"][i].as_f64().unwrap_or(0.0) / k;
    (side(0), side(1))
}
