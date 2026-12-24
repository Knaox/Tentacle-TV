//! Le MENU DE DÉBOGAGE de la référence (`apps/web/src/dev/` : `DebugButton`, `PlayerDebugPanel`,
//! `debugMenu/`) — demandé par Damien. Un bouton « DEBUG » déplaçable en bas à droite (sa place se
//! garde), F9 qui ouvre et ferme (fn F9 sur un Mac aux touches multimédia : `toggle_key`), et deux
//! onglets : « Actions » (des bascules et des gestes avec leur état ; une lettre les lance, panneau
//! ouvert) et « Diagnostic » (le verdict de la lecture, puis des relevés par section, repliables ;
//! « Copier » en fait un texte). Pendant une lecture, un BADGE dit le HDR dans le coin de la vidéo.
//!
//! Ce qui n'existe pas sur ce système ne s'affiche PAS (`kit::debug::Need`, une règle pure testée
//! par plateforme) : ni le verre natif hors de macOS 26, ni la bascule HDR de l'écran hors de
//! Windows, ni les bascules de mpv hors d'une lecture. Une option visible marche.
//!
//! Présent dans l'app d'ESSAI (`apps/desktop/run.sh`, l'équivalent de la coquille de développement de
//! CEF : `TENTACLE_DEBUG_MENU=1`), jamais dans un paquet livré ni dans un banc. Ce qui n'est pas
//! affiché ne consomme rien : panneau fermé, rien n'est relu ; ouvert, le diagnostic se relit une
//! fois par seconde.
mod actions;
mod badge;
mod capture;
mod diagnostic;
mod head;
mod memory;
mod meter;
mod notices;
mod panel;
mod probes;
mod report;
mod screen;
mod sections;
mod state;
mod toggle_key;
mod views;

use std::time::Duration;

use gpui::{
    App, AppContext as _, Context, Entity, Global, KeyBinding, KeyDownEvent, Render, WeakEntity, Window, actions, div,
    prelude::*,
};
use tentacle_gpui_kit::debug::{self, DebugAction};
use tentacle_gpui_kit::{layers, theme};

pub use state::DebugMenu;
use state::{OpenedBy, Tab};

actions!(debug_menu, [ToggleDebugMenu]);

/// Le diagnostic se relit à ce rythme, panneau ouvert.
const REFRESH: Duration = Duration::from_secs(1);

/// Le menu est-il demandé pour ce lancement ? (`apps/desktop/run.sh` le demande.)
pub fn wanted() -> bool {
    debug::wanted()
}

/// Le menu posé : ce qui finit APRÈS le geste (une capture par l'outil du bureau) y dit son résultat.
struct MenuHandle(WeakEntity<DebugMenu>);

impl Global for MenuHandle {}

/// La phrase du pied, dite après coup (hors du geste qui l'a lancée).
fn say_later(text: String, cx: &mut App) {
    if let Some(menu) = cx.try_global::<MenuHandle>().and_then(|handle| handle.0.upgrade()) {
        menu.update(cx, |menu, cx| menu.say(text, cx));
    }
}

/// Pose le menu : F9, le calque de racine (au-dessus de tout), les actions de la coquille, et le
/// moyen de capture de ce système (lu une fois).
pub fn install(cx: &mut App) {
    let menu = cx.new(|cx| DebugMenu::new(cx));
    cx.set_global(MenuHandle(menu.downgrade()));
    debug::update_platform(cx, |traits| traits.ui_capture = capture::method());
    actions::install(cx);
    cx.bind_keys([KeyBinding::new("f9", ToggleDebugMenu, None)]);
    let toggled = menu.clone();
    cx.on_action(move |_: &ToggleDebugMenu, cx| {
        toggled.update(cx, |menu, cx| menu.toggle_by_key(cx));
    });
    let shown: Entity<DebugMenu> = menu;
    layers::register(cx, layers::TOAST + 50, move |_, _| {
        Some(shown.clone().into_any_element())
    });
}

impl DebugMenu {
    fn toggle_by_key(&mut self, cx: &mut Context<Self>) {
        self.opened = match self.opened {
            None => Some(OpenedBy::Key),
            Some(_) => None,
        };
        self.focus_pending = self.opened.is_some();
        self.refresh(cx);
        cx.notify();
    }

    /// Panneau focalisé, sans ⌘ / ctrl / alt : la lettre d'une action la lance.
    fn on_letter(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let stroke = &event.keystroke;
        let plain = !stroke.modifiers.platform && !stroke.modifiers.control && !stroke.modifiers.alt;
        if self.opened.is_none() || !plain {
            return;
        }
        // Parmi les actions qui EXISTENT ici, maintenant : une lettre ne lance jamais une action cachée.
        let Some(action) = self
            .shown_actions(cx)
            .into_iter()
            .find(|action| action.key == stroke.key)
        else {
            return;
        };
        if let Some(why) = self
            .statuses
            .get(action.id)
            .and_then(|status| status.unavailable.clone())
        {
            self.say(format!("{} : {why}", action.label), cx);
            return;
        }
        self.run_action(&action, None, window, cx);
    }

    /// Joue une action ; sa phrase passe au pied, l'état de chacune est relu.
    pub fn run_action(
        &mut self,
        action: &DebugAction,
        choice: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let said = (action.run)(choice, window, cx);
        let text = if said.is_empty() { action.label.clone() } else { said };
        self.say(text, cx);
        self.refresh(cx);
    }

    /// Les actions qui existent ici, maintenant (la règle du kit), dans l'ordre du menu.
    fn shown_actions(&self, cx: &App) -> Vec<DebugAction> {
        debug::visible(&actions::ordered(debug::actions(cx)), &debug::context(cx))
    }

    /// Relit l'état des actions montrées et les sections du diagnostic.
    pub(super) fn refresh(&mut self, cx: &mut Context<Self>) {
        self.statuses = self
            .shown_actions(cx)
            .iter()
            .map(|action| (action.id, (action.status)(cx)))
            .collect();
        self.sections = sections::all(&self.probes, cx);
    }

    /// Le rapport texte de « Copier » : ce que le panneau montre, à cet instant.
    fn report(&self, cx: &App) -> String {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.as_secs());
        report::report(
            &debug::platform_traits(cx).shell_label(),
            &report::utc_stamp(now),
            &self.shown_actions(cx),
            &self.statuses,
            &self.sections,
        )
    }
}

impl Render for DebugMenu {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport = window.viewport_size();
        let mut root = div().absolute().inset_0();
        // Le badge de la vidéo : là pendant une lecture, que le menu soit ouvert, fermé ou retiré.
        let shown_badge = debug::shown_badge(cx).filter(|_| badge::wanted(cx));
        if shown_badge.is_some() || self.opened.is_some() {
            self.watch_screen(window, cx);
            self.apply_screen(window, cx);
        }
        if let Some(shown) = &shown_badge {
            root = root.child(badge::element(shown));
        }
        // Désépinglé, pendant une lecture : retiré avec les commandes du lecteur (le kit relance le
        // rendu à chaque bascule), revenu avec elles. Rien n'est relu tant qu'il est retiré.
        if !self.shown(tentacle_gpui_kit::playback::player_controls_visible()) {
            return root.children(meter::element(window));
        }
        match self.opened {
            None => root = root.child(panel::launch_button(self, viewport, cx)),
            Some(opened) => {
                if self.probes.ui_gpu.is_none() {
                    self.probes.ui_gpu = window
                        .gpu_specs()
                        .map(|gpu| (gpu.device_name, gpu.driver_info, gpu.is_software_emulated));
                }
                if self.sections.is_empty() {
                    self.refresh(cx);
                }
                if std::mem::take(&mut self.focus_pending) {
                    window.focus(&self.focus, cx);
                }
                self.schedule_refresh(window, cx);
                // Ouvert au POINTEUR, il se pose (`--duration-menu-in`, `--ease-out`) ; au clavier, il est là.
                let appear = match opened {
                    OpenedBy::Pointer(since) => {
                        let t = since.elapsed().as_secs_f32() / theme::DURATION_MENU_IN.as_secs_f32();
                        if t < 1.0 {
                            window.request_animation_frame();
                        }
                        (theme::ease_out())(t.min(1.0))
                    }
                    OpenedBy::Key => 1.0,
                };
                let body = match self.tab {
                    Tab::Actions => {
                        let waiting = debug::waiting_for_playback(&debug::actions(cx), &debug::context(cx));
                        views::actions_view(self, &self.shown_actions(cx), waiting, cx)
                    }
                    Tab::Diagnostic => diagnostic::diagnostic_view(self, cx),
                };
                let focus = self.focus.clone();
                let frame = panel::panel(self, viewport, body, appear, cx)
                    .track_focus(&focus)
                    .on_key_down(
                        cx.listener(|menu, event: &KeyDownEvent, window, cx| menu.on_letter(event, window, cx)),
                    );
                root = root.child(frame);
            }
        }
        root = root.children(meter::element(window));
        if self.drag.is_some() {
            root = root.child(panel::drag_catcher(cx));
        }
        // Le retour du dernier geste s'efface après quatre secondes.
        if self
            .feedback
            .as_ref()
            .is_some_and(|(_, at)| at.elapsed() > Duration::from_secs(4))
        {
            self.feedback = None;
        }
        root
    }
}
