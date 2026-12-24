//! LA BANDE-ANNONCE SUR SA CARTE (24/12, Damien : « le hover, moi je l'aime bien ») : l'IMAGE devient la vidéo, en
//! fondu, et rien d'autre ne change. Les boutons, le titre, les étoiles sont ceux du survol, au même endroit, le même
//! élément — la vidéo passe DESSOUS. Seul le bouton du son s'ajoute, dans le coin de l'image.
//!
//! - la carte ouverte d'une rangée : la vidéo remplit la carte, le volet reste écrit dessus (`flap::veil`) ;
//! - une vignette : la vidéo remplit l'image, son plateau reste dessus ;
//! - une affiche de grille, où rien ne peut s'écarter : la vidéo couvre des colonnes entières à la hauteur de
//!   l'affiche, et le plateau reste où il était, sur sa colonne.
use gpui::{
    AnyElement, App, ClickEvent, Context, Div, IntoElement, Pixels, Size, Window, deferred, div, prelude::*, px,
};

use super::metrics::MuteMetrics;
use super::mute::mute_button;
use super::{port, sound, volume};
use crate::cards::TitleCard;
use crate::cards::clip::CardClip;
use crate::cards::frame::LIFT;
use crate::cards::hover::hover_veil;
use crate::cards::open::geometry;
use crate::theme::{self, Scope};

/// Ouverte de tant, la carte a la taille de sa vidéo : avant, elle la déformerait.
const OPENED: f32 = 0.98;

impl TitleCard {
    /// De combien l'image a cédé à la vidéo : 0, l'image ; 1, la vidéo. Rien avant sa première image : jamais un
    /// rectangle noir.
    pub(crate) fn playing(&self, cx: &App) -> f32 {
        let started = self.preview.as_ref().is_some_and(|drive| drive.video_since.is_some());
        let opening = self.opens(cx) && self.open.target() >= 1.0;
        if !started || (opening && self.open.value(theme::ease_out()) < OPENED) {
            return 0.0;
        }
        self.mini.value(theme::ease_out())
    }

    /// La bande-annonce se joue-t-elle DANS la carte ? Une vignette, où qu'elle soit ; une affiche qui s'ouvre.
    pub(crate) fn plays_in_place(&self, cx: &App) -> bool {
        self.landscape() || self.opens(cx)
    }

    /// La taille où la vidéo se joue : la carte ouverte, la vignette, ou des colonnes entières d'une grille.
    pub(crate) fn scene_size(&self, cx: &App) -> (f32, f32) {
        let width = f32::from(self.width);
        if self.landscape() {
            return (width, width * 9.0 / 16.0);
        }
        if self.opens(cx) {
            return (f32::from(self.open_width()), width * 1.5);
        }
        let page = f32::from(self.page_area.size.width);
        let (wide, tall) = geometry::floating_size(page, (width, width * 1.5), self.grid_gap);
        // Levée comme sa carte, elle descend jusqu'au pied de l'affiche : rien n'en dépasse, ni des voisines.
        (wide, tall + LIFT)
    }

    /// « Ouvrir la carte » coupé, l'aperçu flotte sur sa rangée : la place qu'il lui demande de chaque côté de
    /// la carte (points). Rien quand la bande-annonce se joue dans la carte.
    pub fn room(&self, cx: &App) -> (f32, f32) {
        if !self.in_rail || self.plays_in_place(cx) {
            return (0.0, 0.0);
        }
        let placement = self.preview.as_ref().and_then(|drive| drive.placement.as_ref());
        let (Some(anchor), Some(placement)) = (self.placed_anchor, placement) else {
            return (0.0, 0.0);
        };
        let playing = self.playing(cx);
        let left = f32::from(anchor.origin.x) - placement.left as f32;
        let right = (placement.left + placement.width) as f32 - f32::from(anchor.origin.x + anchor.size.width);
        (left.max(0.0) * playing, right.max(0.0) * playing)
    }

    /// La vidéo, à sa taille finale et à l'opacité de son fondu ; rien tant qu'elle ne joue pas.
    pub(crate) fn video_layer(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.mini.is_running() || self.sound_open.is_running() {
            window.request_animation_frame();
        }
        let playing = self.playing(cx);
        if playing <= 0.001 {
            return None;
        }
        self.watch_window(window, cx);
        let ticket = self.preview.as_ref()?.ticket?;
        let video = port::port(cx).and_then(|port| port.element(ticket, cx))?;
        let (width, height) = self.scene_size(cx);
        let key = &self.model.key;
        Some(
            div()
                .absolute()
                .top_0()
                .left_0()
                .w(px(width))
                .h(px(height))
                .opacity(playing)
                .children(crate::bench::probe(format!("card.{key}.mini")))
                .children(crate::bench::probe(format!("card.{key}.mini.video")))
                .child(video)
                .into_any_element(),
        )
    }

    /// Le bouton du son et sa réglette, au coin haut droit d'une image large de `width` ; `None` : rien ne joue.
    pub(crate) fn sound_layer(&self, width: f32, cx: &mut Context<Self>) -> Option<AnyElement> {
        let playing = self.playing(cx);
        if playing <= 0.001 {
            return None;
        }
        let m = MuteMetrics::of(width);
        let muted = self.preview.as_ref().is_none_or(|drive| drive.muted);
        let (toggles, slides, hovers) = (cx.entity(), cx.entity(), cx.entity());
        let parts = volume::VolumeParts {
            shown: if muted { 0.0 } else { sound::volume(cx) },
            open: self.sound_open.value(theme::ease_out()),
            on_volume: std::rc::Rc::new(move |volume: f64, _: &mut Window, cx: &mut App| {
                slides.update(cx, |card, cx| card.set_preview_volume(volume, cx));
            }),
            on_hover: Box::new(move |hovered: &bool, _: &mut Window, cx: &mut App| {
                let hovered = *hovered;
                hovers.update(cx, |card, cx| card.sound_hovered(hovered, cx));
            }),
        };
        let toggle = Box::new(move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
            toggles.update(cx, |card, cx| card.toggle_preview_sound(cx));
        });
        let button = mute_button(self.named(".mini.sound"), &m, muted, toggle);
        let group = volume::sound_group(self.named(".mini.sound-group"), &m, button, parts);
        let corner = div()
            .absolute()
            .top_0()
            .left_0()
            .w(px(width))
            .h(px(m.mute + m.edge * 2.0));
        Some(corner.opacity(playing).child(group).into_any_element())
    }

    /// Au-dessus d'une grille : la vidéo, peinte après le reste de la page. `controls` : le plateau de la carte, à
    /// sa place au pixel près. `rest` : la taille de l'affiche.
    pub(crate) fn floating_layer(
        &mut self,
        rest: Size<Pixels>,
        controls: Vec<AnyElement>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let video = self.video_layer(window, cx)?;
        let placement = self.preview.as_ref()?.placement.clone()?;
        let anchor = self.placed_anchor?;
        let playing = self.playing(cx);
        let (width, height) = self.scene_size(cx);
        // Où tombe l'affiche dans la vidéo ; la carte est levée, la vidéo aussi.
        let x = f32::from(anchor.origin.x) - placement.left as f32;
        let y = f32::from(anchor.origin.y) - placement.top as f32;
        let sound = self.sound_layer(width, cx);
        let shadow = |color: gpui::Rgba, y: f32, blur: f32, spread: f32| gpui::BoxShadow {
            color: color.into(),
            offset: gpui::point(px(0.0), px(y)),
            blur_radius: px(blur),
            spread_radius: px(spread),
            inset: false,
        };
        let ground = div()
            .absolute()
            .inset_0()
            .rounded(theme::RADIUS_LG)
            .opacity(playing)
            .shadow(vec![
                shadow(theme::hex_alpha(0x000000, 0.8), 22.0, 40.0, -18.0),
                shadow(theme::palette().accent, 0.0, 0.0, crate::cards::frame::RING),
            ]);
        let veil = hover_veil(CardClip::new(theme::RADIUS_LG), false).opacity(playing);
        let tray: Div = div().absolute().left(px(x)).top(px(y)).w(rest.width).h(rest.height);
        let surface = div().id(self.named(".mini.surface"));
        let surface = TitleCard::mini_pointer(surface, cx)
            .absolute()
            .left(px(-x))
            .top(px(-y - LIFT))
            .w(px(width))
            .h(px(height))
            .when(self.leads_somewhere(), |surface| surface.cursor_pointer())
            // Elle prend le pointeur (les cartes qu'elle recouvre ne réagissent pas dessous), SAUF la
            // molette : elle la traverse jusqu'à la page, qui défile (D-13).
            .block_mouse_except_scroll()
            .on_click(cx.listener(|card, _: &ClickEvent, _, cx| card.open(cx)))
            // Un appui ailleurs : elle se ferme en douceur.
            .on_mouse_down_out(cx.listener(|card, _: &gpui::MouseDownEvent, _, cx| card.dismiss_preview(true, cx)))
            .child(ground)
            .child(video)
            .child(veil)
            .child(tray.children(controls))
            .children(sound.map(|sound| theme::scoped(Scope::Video, || sound)));
        Some(deferred(surface).with_priority(1).into_any_element())
    }
}
