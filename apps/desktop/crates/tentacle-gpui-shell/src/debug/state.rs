//! L'ÉTAT du menu de débogage : ouvert ou non (et par quoi), l'onglet, les places du bouton et du
//! panneau, la taille du panneau, les sections repliées — gardés sur l'appareil sous les clés de la
//! référence (`tentacle_debug_*`) — et le glisser en cours.
use std::collections::{HashMap, HashSet};
use std::time::Instant;

use gpui::{App, Context, Pixels, Point, Size, point, px, size};
use serde_json::{Value, json};
use tentacle_gpui_kit::debug::{DebugSection, DebugStatus};
use tentacle_gpui_kit::device;

pub const BUTTON_POS_KEY: &str = "tentacle_debug_bouton_pos";
pub const PANEL_POS_KEY: &str = "tentacle_debug_panel_pos";
pub const PANEL_SIZE_KEY: &str = "tentacle_debug_panel_size";
pub const TAB_KEY: &str = "tentacle_debug_onglet";
pub const FOLDED_KEY: &str = "tentacle_debug_sections_pliees";
/// Épinglé (`"1"`) : le menu reste pendant la lecture ; sinon (défaut) il se retire avec les
/// commandes du lecteur et revient avec elles (I-2).
pub const PINNED_KEY: &str = "tentacle_debug_epingle";

/// La taille du bouton replié (« DEBUG »), pour le poser en bas à droite au départ.
pub const BUTTON_SIZE: Size<Pixels> = size(px(72.0), px(26.0));
/// Le plus petit panneau qu'on puisse tirer.
const MIN_PANEL: Size<Pixels> = size(px(320.0), px(240.0));

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Actions,
    Diagnostic,
}

/// Ouvert au POINTEUR, le panneau se pose (180 ms, depuis 97 %) ; au CLAVIER (F9), il est là.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenedBy {
    Pointer(Instant),
    Key,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragWhat {
    Button,
    Panel,
    Resize,
}

#[derive(Clone, Copy, Debug)]
pub struct Drag {
    pub what: DragWhat,
    /// Où le pointeur a saisi (le bouton, l'en-tête, la poignée).
    pub grab: Point<Pixels>,
    pub from: Size<Pixels>,
    pub moved: bool,
}

pub struct DebugMenu {
    pub opened: Option<OpenedBy>,
    pub tab: Tab,
    pub button: Option<Point<Pixels>>,
    pub panel: Point<Pixels>,
    pub panel_size: Option<Size<Pixels>>,
    pub folded: HashSet<String>,
    /// Épinglé : visible même quand les commandes du lecteur se retirent.
    pub pinned: bool,
    pub drag: Option<Drag>,
    /// La phrase du pied : le retour du dernier geste.
    pub feedback: Option<(String, Instant)>,
    pub statuses: HashMap<&'static str, DebugStatus>,
    pub sections: Vec<DebugSection>,
    /// Ce que le panneau relève pour les sections de la coquille (carte de l'interface, mémoire).
    pub probes: super::sections::Probes,
    /// L'état HDR des écrans du bureau, relu de loin en loin (`screen.rs`).
    pub screens: super::screen::ScreenProbe,
    /// La relecture programmée (une seule à la fois, panneau ouvert).
    pub refresh_task: Option<gpui::Task<()>>,
    /// Le focus du panneau : les lettres n'y agissent que lui focalisé (jamais dans un champ).
    pub focus: gpui::FocusHandle,
    /// Le panneau vient de s'ouvrir : il prend le focus au prochain rendu.
    pub focus_pending: bool,
}

fn read_point(key: &str, cx: &App) -> Option<Point<Pixels>> {
    let value: Value = serde_json::from_str(&device::get(key, cx)?).ok()?;
    Some(point(px(value["x"].as_f64()? as f32), px(value["y"].as_f64()? as f32)))
}

fn read_size(cx: &App) -> Option<Size<Pixels>> {
    let value: Value = serde_json::from_str(&device::get(PANEL_SIZE_KEY, cx)?).ok()?;
    Some(size(px(value["w"].as_f64()? as f32), px(value["h"].as_f64()? as f32)))
}

/// La règle d'I-2 : épinglé, toujours là ; désépinglé, avec les commandes du lecteur (toujours
/// « visibles » hors lecture) ; jamais retiré au milieu d'un glisser.
pub fn menu_shown(pinned: bool, controls_visible: bool, dragging: bool) -> bool {
    pinned || controls_visible || dragging
}

impl DebugMenu {
    pub fn new(cx: &mut App) -> Self {
        let folded = device::get(FOLDED_KEY, cx)
            .and_then(|raw| serde_json::from_str::<Vec<String>>(&raw).ok())
            .unwrap_or_default();
        Self {
            opened: None,
            tab: if device::get(TAB_KEY, cx).as_deref() == Some("diagnostic") {
                Tab::Diagnostic
            } else {
                Tab::Actions
            },
            button: read_point(BUTTON_POS_KEY, cx),
            panel: read_point(PANEL_POS_KEY, cx).unwrap_or(point(px(16.0), px(16.0))),
            panel_size: read_size(cx),
            folded: folded.into_iter().collect(),
            pinned: device::get(PINNED_KEY, cx).as_deref() == Some("1"),
            drag: None,
            feedback: None,
            statuses: HashMap::new(),
            sections: Vec::new(),
            probes: super::sections::Probes::default(),
            screens: super::screen::ScreenProbe::default(),
            refresh_task: None,
            focus: cx.focus_handle(),
            focus_pending: false,
        }
    }

    /// La place du bouton : la mémorisée, sinon en bas à droite (12 du bord).
    pub fn button_at(&self, viewport: Size<Pixels>) -> Point<Pixels> {
        self.button.unwrap_or(point(
            viewport.width - BUTTON_SIZE.width - px(12.0),
            viewport.height - BUTTON_SIZE.height - px(12.0),
        ))
    }

    /// La taille du panneau : la mémorisée, sinon 460 × min(760, 88 % de la hauteur).
    pub fn size_in(&self, viewport: Size<Pixels>) -> Size<Pixels> {
        self.panel_size
            .unwrap_or(size(px(460.0), (viewport.height * 0.88).min(px(760.0)).round()))
    }

    pub fn select_tab(&mut self, tab: Tab, cx: &mut Context<Self>) {
        self.tab = tab;
        let name = if tab == Tab::Diagnostic {
            "diagnostic"
        } else {
            "actions"
        };
        device::set(TAB_KEY, name, cx);
        cx.notify();
    }

    pub fn toggle_section(&mut self, title: &str, cx: &mut Context<Self>) {
        if !self.folded.remove(title) {
            self.folded.insert(title.to_owned());
        }
        let list: Vec<&String> = self.folded.iter().collect();
        device::set(FOLDED_KEY, &json!(list).to_string(), cx);
        cx.notify();
    }

    /// Épingler / désépingler ; le choix se garde sur l'appareil.
    pub fn toggle_pin(&mut self, cx: &mut Context<Self>) {
        self.pinned = !self.pinned;
        device::set(PINNED_KEY, if self.pinned { "1" } else { "0" }, cx);
        let said = if self.pinned {
            "épinglé : il reste pendant la lecture"
        } else {
            "désépinglé : il se retire avec les commandes du lecteur"
        };
        self.say(said.to_owned(), cx);
    }

    /// Le menu se montre-t-il ? Désépinglé, il suit les commandes du lecteur (toujours là hors
    /// lecture : le kit les dit visibles) ; jamais retiré au milieu d'un glisser.
    pub fn shown(&self, controls_visible: bool) -> bool {
        menu_shown(self.pinned, controls_visible, self.drag.is_some())
    }

    pub fn say(&mut self, text: String, cx: &mut Context<Self>) {
        self.feedback = Some((text, Instant::now()));
        cx.notify();
    }

    pub fn start_drag(&mut self, what: DragWhat, at: Point<Pixels>, viewport: Size<Pixels>) {
        let origin = match what {
            DragWhat::Button => self.button_at(viewport),
            DragWhat::Panel => self.panel,
            // La poignée : `grab` garde le point de départ ; la taille suit le déplacement.
            DragWhat::Resize => point(px(0.0), px(0.0)),
        };
        self.drag = Some(Drag {
            what,
            grab: at - origin,
            from: self.size_in(viewport),
            moved: false,
        });
    }

    /// Le pointeur bouge pendant un glisser : le bouton ou le panneau suit, gardé dans la fenêtre.
    pub fn drag_to(&mut self, at: Point<Pixels>, viewport: Size<Pixels>) {
        let Some(drag) = self.drag.as_mut() else {
            return;
        };
        drag.moved = true;
        let drag = *drag;
        let clamp = |p: Point<Pixels>, s: Size<Pixels>| {
            point(
                p.x.clamp(px(0.0), (viewport.width - s.width).max(px(0.0))),
                p.y.clamp(px(0.0), (viewport.height - s.height).max(px(0.0))),
            )
        };
        match drag.what {
            DragWhat::Button => self.button = Some(clamp(at - drag.grab, BUTTON_SIZE)),
            DragWhat::Panel => self.panel = clamp(at - drag.grab, self.size_in(viewport)),
            DragWhat::Resize => {
                let grown = at - drag.grab;
                self.panel_size = Some(size(
                    (drag.from.width + grown.x).max(MIN_PANEL.width),
                    (drag.from.height + grown.y).max(MIN_PANEL.height),
                ));
            }
        }
    }

    /// Le glisser finit : la place se garde ; un appui SANS déplacement sur le bouton l'ouvre.
    pub fn end_drag(&mut self, cx: &mut Context<Self>) {
        let Some(drag) = self.drag.take() else {
            return;
        };
        let save = |key: &str, p: Point<Pixels>, cx: &mut App| {
            device::set(
                key,
                &json!({ "x": f32::from(p.x), "y": f32::from(p.y) }).to_string(),
                cx,
            );
        };
        match (drag.what, drag.moved) {
            (DragWhat::Button, false) => {
                self.opened = Some(OpenedBy::Pointer(Instant::now()));
                self.focus_pending = true;
            }
            (DragWhat::Button, true) => {
                if let Some(at) = self.button {
                    save(BUTTON_POS_KEY, at, cx);
                }
            }
            (DragWhat::Panel, _) => save(PANEL_POS_KEY, self.panel, cx),
            (DragWhat::Resize, _) => {
                if let Some(s) = self.panel_size {
                    let text = json!({ "w": f32::from(s.width), "h": f32::from(s.height) }).to_string();
                    device::set(PANEL_SIZE_KEY, &text, cx);
                }
            }
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::menu_shown;

    #[test]
    fn unpinned_menu_follows_the_player_controls() {
        assert!(
            menu_shown(false, true, false),
            "commandes visibles (ou hors lecture) : là"
        );
        assert!(!menu_shown(false, false, false), "commandes retirées : retiré");
        assert!(menu_shown(false, false, true), "jamais retiré pendant un glisser");
    }

    #[test]
    fn pinned_menu_stays_during_playback() {
        assert!(menu_shown(true, false, false));
        assert!(menu_shown(true, true, false));
    }
}
