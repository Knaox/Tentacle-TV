//! Ce que le panneau RELÈVE de loin en loin, hors du fil de l'interface : la relecture du diagnostic
//! (une par seconde, panneau ouvert), la mémoire du processus, et l'état HDR de l'écran de la fenêtre.
//! Panneau fermé et sans badge : rien ne tourne.
use gpui::{Context, Window};
use tentacle_gpui_kit::debug;

use super::state::{DebugMenu, Tab};
use super::{REFRESH, memory, screen};

impl DebugMenu {
    /// L'écran de la fenêtre est-il en HDR ? Relu (hors du fil de l'interface) quand la dernière
    /// lecture a vieilli, tant que le panneau est ouvert ou qu'un badge est posé ; la réponse passe
    /// au kit, où le lecteur la lit pour son verdict et son badge.
    pub(super) fn watch_screen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.screens.is_stale(std::time::Instant::now()) || !screen::available() {
            return;
        }
        self.screens.pending = true;
        cx.spawn_in(window, async move |menu, cx| {
            let outputs = cx.background_executor().spawn(async { screen::read_outputs() }).await;
            let _ = menu.update_in(cx, |menu, window, cx| {
                menu.screens = screen::ScreenProbe {
                    outputs,
                    read_at: Some(std::time::Instant::now()),
                    pending: false,
                };
                menu.apply_screen(window, cx);
            });
        })
        .detach();
    }

    /// Rattache la fenêtre à sa sortie (elle a pu changer d'écran depuis la lecture) et le dit au kit.
    pub(super) fn apply_screen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.screens.read_at.is_none() {
            return;
        }
        let origin = window.display(cx).map(|display| {
            let origin = display.bounds().origin;
            (f32::from(origin.x), f32::from(origin.y))
        });
        let read = screen::screen_hdr(&self.screens.outputs, origin);
        if self.probes.screen.as_ref() != Some(&read) {
            debug::set_screen_hdr(cx, read.0);
            self.probes.screen = Some(read);
            cx.notify();
        }
    }

    /// Panneau ouvert : une relecture par seconde (rien quand il est fermé ; une seule à la fois).
    /// La mémoire du processus se relève d'abord, HORS du fil de l'interface (des fichiers du
    /// noyau, un `nvidia-smi`), et seulement devant le diagnostic.
    pub(super) fn schedule_refresh(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.refresh_task.is_some() {
            return;
        }
        let wants_memory = self.tab == Tab::Diagnostic;
        self.refresh_task = Some(cx.spawn_in(window, async move |menu, cx| {
            if wants_memory {
                let sample = cx.background_executor().spawn(async { memory::sample() }).await;
                let _ = menu.update(cx, |menu, cx| {
                    menu.probes.memory = Some(sample);
                    if menu.opened.is_some() {
                        menu.refresh(cx);
                        cx.notify();
                    }
                });
            }
            cx.background_executor().timer(REFRESH).await;
            let _ = menu.update(cx, |menu, cx| {
                menu.refresh_task = None;
                if menu.opened.is_some() {
                    menu.refresh(cx);
                    cx.notify();
                }
            });
        }));
    }
}
