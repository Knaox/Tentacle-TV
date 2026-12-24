//! La VUE de la fenêtre PiP (`PipControls.tsx`) : une fenêtre GPUI transparente, la couche vidéo
//! rangée SOUS elle. Le cadre (`bezel.rs`) et ce qui se pose sur l'image (`overlay.rs`) ; au
//! survol les contrôles paraissent (200 ms), en pause ils restent. Flottante, un appui qui bouge
//! sur la vidéo glisse la fenêtre. ANCRÉE, la main PORTE la carte dans l'application, et ses bords
//! libres se TIRENT — macOS : `view_hand.rs` (les deux modes) ; Linux : une carte dans un popup
//! (`view_carry.rs`, `view_pull.rs`), flottante un glisser lâché la rouvre dans le coin visé ;
//! Windows : ancrée, elle ne bouge pas. Double clic : revenir au lecteur ; molette : la taille ;
//! Espace : pause (`view_input.rs`). Les gestes partent au lecteur par son canal (`PipSignal`), jamais par un appel direct : aucune mise à jour imbriquée.

use std::time::Duration;

use futures_channel::mpsc::UnboundedSender;
use gpui::{
    App, Context, FocusHandle, Focusable, InteractiveElement, IntoElement, MouseButton, ParentElement, Render,
    SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use tentacle_gpui_kit::{Icon, motion, t, theme};

use super::PipSnapshot;
use super::geometry::PipFrame;
use super::overlay::{self, Variant};
use super::{PipAction, PipSignal};

/// `transition-opacity duration-200` : les commandes paraissent et s'effacent.
const FADE: Duration = Duration::from_millis(200);
/// `transition-colors duration-[160ms]` : le fond d'un bouton au survol.
pub(super) const HOVER: Duration = Duration::from_millis(160);

/// La courbe par défaut des transitions de Tailwind (`cubic-bezier(.4, 0, .2, 1)`).
pub(super) fn tailwind() -> impl Fn(f32) -> f32 + Clone {
    theme::cubic_bezier(0.4, 0.0, 0.2, 1.0)
}

pub struct PipView {
    /// Ce que le lecteur a POUSSÉ en dernier (il ne se lit jamais d'ici : la fenêtre se dessine
    /// dès son ouverture, pendant que le lecteur est encore en cours de mise à jour).
    pub(crate) snapshot: PipSnapshot,
    signals: UnboundedSender<PipSignal>,
    pub(crate) title: SharedString,
    /// L'image de ce qui se charge (un épisode enchaîné).
    pub(crate) poster: Option<String>,
    pub(super) frame: PipFrame,
    pub(crate) docked: bool,
    /// L'image regagne le lecteur (0 → 1) : le cadre et les commandes s'effacent avec le chemin.
    pub(crate) growth: f32,
    /// Le pointeur est sur la fenêtre.
    pub(super) hovered: bool,
    /// Linux : les bords que la main peut tirer (ceux d'en face du coin tenu par le compositeur).
    #[cfg(target_os = "linux")]
    pub(crate) grips: super::resize::Grips,
    /// Linux : le tirage en cours, et le pointeur posé sur une zone de saisie.
    #[cfg(target_os = "linux")]
    pub(super) pull: Option<super::resize::Pull>,
    #[cfg(target_os = "linux")]
    pub(super) grip_hot: bool,
    /// Linux : la main a bougé pendant le tirage en cours.
    #[cfg(target_os = "linux")]
    pub(super) pulled: bool,
    /// Linux : les tailles demandées, et celles déjà À L'ÉCRAN (`view_pull.rs` : entre les deux,
    /// la position du pointeur ne dit plus sa distance au bord tenu).
    #[cfg(target_os = "linux")]
    pub(super) sizes: (u64, u64),
    /// Linux, Windows : l'image VOLE (entrée, retour au lecteur) — le cadre et les commandes s'effacent.
    #[cfg(any(target_os = "linux", windows))]
    pub(crate) flying: bool,
    /// Linux, ancrée : la carte dans le popup qui couvre la fenêtre de l'application.
    #[cfg(target_os = "linux")]
    pub(crate) card: super::view_carry::Card,
    /// macOS : la main qui porte la carte ancrée ou tire un bord (`view_hand.rs`).
    #[cfg(target_os = "macos")]
    pub(crate) hand: super::view_hand::Hand,
    focus: FocusHandle,
}

impl PipView {
    #[cfg_attr(not(any(target_os = "macos", windows)), allow(dead_code))]
    pub(crate) fn new(
        snapshot: PipSnapshot,
        signals: UnboundedSender<PipSignal>,
        title: SharedString,
        docked: bool,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            snapshot,
            signals,
            title,
            frame: PipFrame::of_platform(),
            docked,
            growth: 0.0,
            hovered: false,
            #[cfg(target_os = "linux")]
            grips: Default::default(),
            #[cfg(target_os = "linux")]
            pull: None,
            #[cfg(target_os = "linux")]
            grip_hot: false,
            #[cfg(target_os = "linux")]
            pulled: false,
            #[cfg(target_os = "linux")]
            sizes: (0, 0),
            #[cfg(any(target_os = "linux", windows))]
            flying: false,
            #[cfg(target_os = "linux")]
            card: Default::default(),
            #[cfg(target_os = "macos")]
            hand: Default::default(),
            poster: None,
            focus: cx.focus_handle(),
        }
    }

    pub(super) fn send(&self, action: PipAction) {
        self.signal(PipSignal::Action(action));
    }

    pub(super) fn signal(&self, signal: PipSignal) {
        let _ = self.signals.unbounded_send(signal);
    }
}

impl Focusable for PipView {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for PipView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let PipSnapshot {
            paused,
            position,
            duration,
            loading,
        } = self.snapshot;
        // Visibles : survol, ou en pause (hors chargement) — en fondu dans les deux sens.
        let shown = self.hovered || (paused && !loading);
        let level = motion::transition("pip.visible", shown, FADE, tailwind(), window, cx) * (1.0 - self.growth);
        // La vue de chargement : posée pendant le chargement, effacée en 320 ms à la première image.
        let exit = Duration::from_millis(super::loading::EXIT_MS);
        let loading_level = motion::transition("pip.loading", loading, exit, tailwind(), window, cx);
        let inset = self.frame.inset() as f32;
        let (_, inner_radius) = self.frame.radii();
        let fraction = if duration > 0.0 {
            (position / duration) as f32
        } else {
            0.0
        };
        let surface = div()
            .id("pip.surface")
            .absolute()
            .top(px(inset))
            .left(px(inset))
            .right(px(inset))
            .bottom(px(inset))
            .rounded(px(inner_radius as f32))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_surface_down))
            .children((loading_level > 0.0).then(|| {
                let size = self.face_size(window);
                super::loading::pip_loading(self.poster.clone(), &self.title, size, loading_level)
            }))
            .child(overlay::scrims(level, loading));
        let controls = shown || level > 0.0;
        let surface = if controls {
            let dock_tip = if self.docked {
                t!("player:pip.undock")
            } else {
                t!("player:pip.dock")
            };
            // K-9 : ancrée, l'image SORT du cadre (détacher) ; détachée, elle y est (ranger).
            let dock_icon = if self.docked {
                Icon::PipUndockGlyph
            } else {
                Icon::PipDockGlyph
            };
            let play_tip = if paused {
                t!("player:pip.play")
            } else {
                t!("player:pip.pause")
            };
            let top_left = div().absolute().left(px(8.0)).top(px(8.0)).child(self.button(
                "expand",
                Variant::Chrome,
                t!("player:pip.expand").into(),
                overlay::corner_icon(Icon::ArrowSquareOut),
                PipAction::Restore,
                window,
                cx,
            ));
            // Linux : un seul mode, aucun bouton d'ancrage (`rules::detaches`).
            let dock = super::rules::detaches().then(|| {
                self.button(
                    "dock",
                    Variant::Chrome,
                    dock_tip.into(),
                    overlay::corner_icon(dock_icon),
                    PipAction::SetDocked(!self.docked),
                    window,
                    cx,
                )
            });
            let top_right = overlay::row(px(6.0))
                .absolute()
                .right(px(8.0))
                .top(px(8.0))
                .children(dock)
                .child(self.button(
                    "close",
                    Variant::Chrome,
                    t!("player:pip.close").into(),
                    overlay::corner_icon(Icon::X),
                    PipAction::Close,
                    window,
                    cx,
                ));
            let mut layer = div()
                .absolute()
                .inset_0()
                .opacity(level)
                .child(top_left)
                .child(top_right);
            if !loading {
                let center = div().absolute().inset_0().flex().items_center().justify_center().child(
                    overlay::row(px(16.0))
                        .child(self.button(
                            "back",
                            Variant::Skip,
                            t!("player:pip.back10").into(),
                            overlay::skip_icon(true),
                            PipAction::Skip(-10),
                            window,
                            cx,
                        ))
                        .child(self.button(
                            "play",
                            Variant::Play,
                            play_tip.into(),
                            overlay::play_icon(paused),
                            PipAction::TogglePlay,
                            window,
                            cx,
                        ))
                        .child(self.button(
                            "forward",
                            Variant::Skip,
                            t!("player:pip.forward30").into(),
                            overlay::skip_icon(false),
                            PipAction::Skip(30),
                            window,
                            cx,
                        )),
                );
                layer = layer
                    .child(center)
                    .child(overlay::caption(&self.title, position, duration));
            }
            surface.child(layer)
        } else {
            surface
        };
        let surface = if loading {
            surface
        } else {
            surface.child(
                div()
                    .absolute()
                    .inset_0()
                    .opacity(1.0 - self.growth)
                    .child(overlay::progress(level, fraction)),
            )
        };
        let root = div()
            .id("pip.root")
            .size_full()
            .relative()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .on_hover(cx.listener(Self::on_hover_changed))
            .on_scroll(cx.listener(Self::on_wheel))
            .child(surface)
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .opacity(1.0 - self.growth)
                    .child(super::bezel::bezel(self.frame, level)),
            );
        // Linux : les bords libres se tirent ; pendant l'envol de l'image, le cadre et les
        // commandes s'effacent ; ancrée, la vue est une carte dans son popup (`view_carry.rs`).
        #[cfg(target_os = "linux")]
        let root = self.linux_root(root, level, window, cx);
        // Windows : pendant l'envol de l'image, la fenêtre (posée à l'arrivée) ne montre rien.
        #[cfg(windows)]
        let root = if self.flying { root.opacity(0.0) } else { root };
        // macOS : la main porte la carte ancrée et tire les bords libres (`view_hand.rs`).
        #[cfg(target_os = "macos")]
        let root = self.mac_root(root, level, window, cx);
        root
    }
}
