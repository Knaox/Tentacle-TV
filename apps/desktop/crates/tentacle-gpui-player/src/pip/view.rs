//! La VUE de la fenêtre PiP (`PipControls.tsx`) : une fenêtre GPUI transparente, la couche vidéo
//! rangée SOUS elle. Le cadre (`bezel.rs`) et ce qui se pose sur l'image (`overlay.rs`) ; au
//! survol les contrôles paraissent (200 ms), en pause ils restent. Flottante, un appui qui bouge
//! sur la vidéo glisse la fenêtre ; ancrée, elle ne bouge pas. Linux (superposition) : le glisser,
//! lâché, est dit au lecteur, qui rouvre la fenêtre dans le coin visé ; ni ancrage à l'application,
//! ni son bouton ; ses bords libres se TIRENT (`view_pull.rs`). Double clic : revenir au lecteur ;
//! molette : la taille ; Espace : pause (`view_input.rs`). Les gestes partent au lecteur par son
//! canal (`PipSignal`), jamais par un appel direct : aucune mise à jour imbriquée.

use std::time::Duration;

use futures_channel::mpsc::UnboundedSender;
use gpui::{
    App, Context, FocusHandle, Focusable, InteractiveElement, IntoElement, MouseButton, ParentElement, Pixels, Point,
    Render, SharedString, StatefulInteractiveElement, Styled, Window, div, px,
};
use tentacle_gpui_kit::{Icon, motion, t, theme};

use super::PipSnapshot;
use super::geometry::PipFrame;
use super::overlay::{self, ButtonLook, Variant};
use super::{PipAction, PipSignal};

/// `transition-opacity duration-200` : les commandes paraissent et s'effacent.
const FADE: Duration = Duration::from_millis(200);
/// Linux : le cadre paraît autour de l'image posée, s'efface quand elle repart.
#[cfg(target_os = "linux")]
const PRESENCE: Duration = Duration::from_millis(140);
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
    /// Le verre natif (macOS 26, allumé d'office) : lecture à l'encre, progression blanche.
    pub(super) plain: bool,
    /// Le pointeur est sur la fenêtre.
    hovered: bool,
    /// Linux : où l'appui a commencé (le glisser se mesure au lâcher).
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub(super) drag_from: Option<Point<Pixels>>,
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
    /// Linux : l'image VOLE (entrée, retour au lecteur) — le cadre et les commandes s'effacent.
    #[cfg(target_os = "linux")]
    pub(crate) flying: bool,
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
            plain: cfg!(target_os = "macos"),
            hovered: false,
            drag_from: None,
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
            #[cfg(target_os = "linux")]
            flying: false,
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
        let level = motion::transition("pip.visible", shown, FADE, tailwind(), window, cx);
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
                let size = window.viewport_size();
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
            let dock_icon = if self.docked {
                Icon::ArrowSquareUpLeft
            } else {
                Icon::ArrowSquareDownRight
            };
            let play_tip = if paused {
                t!("player:pip.play")
            } else {
                t!("player:pip.pause")
            };
            let play_color = overlay::glyph_color(
                Variant::Play,
                ButtonLook {
                    hover: 0.0,
                    press: 0.0,
                    plain: self.plain,
                },
            );
            let top_left = div().absolute().left(px(8.0)).top(px(8.0)).child(self.button(
                "expand",
                Variant::Chrome,
                t!("player:pip.expand").into(),
                overlay::corner_icon(Icon::ArrowSquareOut),
                PipAction::Restore,
                window,
                cx,
            ));
            // Linux : l'ancrage à l'application est impossible (Wayland) — pas de bouton.
            let dock = (!cfg!(target_os = "linux")).then(|| {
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
                            overlay::play_icon(paused, play_color),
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
            surface.child(overlay::progress(level, fraction, self.plain))
        };
        let root = div()
            .id("pip.root")
            .size_full()
            .relative()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                this.hovered = *hovered;
                cx.notify();
            }))
            .on_scroll(cx.listener(Self::on_wheel))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_up))
            .child(surface)
            .child(super::bezel::bezel(self.frame, level));
        // Linux : les bords libres se tirent (zones de saisie, coin éclairé, suivi de la main) ;
        // pendant l'envol de l'image, le cadre et les commandes s'effacent (et reparaissent posée).
        #[cfg(target_os = "linux")]
        let root = {
            let present = motion::transition("pip.present", !self.flying, PRESENCE, tailwind(), window, cx);
            self.with_grips(root, level, window, cx).opacity(present)
        };
        root
    }
}
