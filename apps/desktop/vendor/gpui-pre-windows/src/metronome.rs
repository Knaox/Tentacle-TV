//! TENTACLE (retouche n° 13) — LE DÉPART DES IMAGES SUIT L'ÉCRAN DE LA FENÊTRE.
//!
//! `DwmFlush` attend « la prochaine composition » du bureau, sans dire de quel écran : avec deux écrans de cadences
//! différentes, rien ne garantit que ce soit celui où l'app se trouve. S'il bat trop lentement pour lui, plusieurs mesures
//! de suite (`pace.rs`), le départ se prend au balayage de CET écran (`IDXGIOutput::WaitForVBlank`). La fenêtre change
//! d'écran : on revient à `DwmFlush`, et on juge à nouveau. Tant qu'il est à l'heure — un seul écran, deux semblables —,
//! rien ne change.
use std::time::{Duration, Instant};

use gpui::PlatformDisplay as _;
use gpui_util::ResultExt as _;
use windows::Win32::{
    Foundation::HWND,
    Graphics::{
        Dxgi::{CreateDXGIFactory1, IDXGIFactory1, IDXGIOutput},
        Gdi::{HMONITOR, MONITOR_DEFAULTTONULL, MonitorFromWindow},
    },
};

use crate::{WindowsDisplay, pace::Pace};

/// L'écran de la fenêtre se relit à ce rythme.
const LOOKS: Duration = Duration::from_secs(1);

pub(crate) struct Metronome {
    pace: Pace,
    last_beat: Instant,
    last_look: Option<Instant>,
    monitor: HMONITOR,
    /// La durée d'une image de cet écran.
    frame: Option<Duration>,
    /// Le balayage de cet écran, quand `DwmFlush` ne le suit pas.
    output: Option<IDXGIOutput>,
}

impl Metronome {
    pub(crate) fn new() -> Self {
        Self {
            pace: Pace::default(),
            last_beat: Instant::now(),
            last_look: None,
            monitor: HMONITOR::default(),
            frame: None,
            output: None,
        }
    }

    pub(crate) fn output(&self) -> Option<&IDXGIOutput> {
        self.output.as_ref()
    }

    /// Le balayage n'a pas répondu (écran débranché) : `DwmFlush` reprend.
    pub(crate) fn let_go(&mut self) {
        self.output = None;
        self.pace = Pace::default();
    }

    /// Un battement vient d'arriver ; `window` : la première fenêtre visible de l'app.
    pub(crate) fn beat(&mut self, window: Option<HWND>) {
        let now = Instant::now();
        let since = now.saturating_duration_since(std::mem::replace(&mut self.last_beat, now));
        let Some(window) = window else {
            return;
        };
        if self.last_look.is_none_or(|last| now.saturating_duration_since(last) >= LOOKS) {
            self.last_look = Some(now);
            self.look(window);
        }
        let Some(frame) = self.frame.filter(|_| self.output.is_none()) else {
            return;
        };
        if self.pace.beat(since, frame) {
            self.pace = Pace::default();
            self.output = output_of(self.monitor);
            log::info!(
                "DwmFlush bat trop lentement pour cet écran ({:.1} ms par image) : son balayage donne le départ ({})",
                frame.as_secs_f32() * 1000.0,
                if self.output.is_some() { "trouvé" } else { "introuvable" },
            );
        }
    }

    fn look(&mut self, window: HWND) {
        let monitor = unsafe { MonitorFromWindow(window, MONITOR_DEFAULTTONULL) };
        if monitor.is_invalid() || monitor == self.monitor {
            return;
        }
        self.monitor = monitor;
        self.frame = WindowsDisplay::new(WindowsDisplay::display_id_for_monitor(monitor))
            .and_then(|display| display.refresh_interval());
        self.let_go();
    }
}

/// La sortie graphique de cet écran, sur n'importe quelle carte.
fn output_of(monitor: HMONITOR) -> Option<IDXGIOutput> {
    let factory: IDXGIFactory1 = unsafe { CreateDXGIFactory1() }.log_err()?;
    (0..)
        .map_while(|index| unsafe { factory.EnumAdapters1(index) }.ok())
        .flat_map(|adapter| (0..).map_while(move |index| unsafe { adapter.EnumOutputs(index) }.ok()))
        .find(|output| unsafe { output.GetDesc() }.is_ok_and(|desc| desc.Monitor == monitor))
}
