//! LE VISAGE d'une carte : son image et ce qui s'y pose au repos (la note, les états, « +3 », le ruban
//! d'une affiche entamée), puis au survol le plateau d'une carte qui ne s'ouvre pas.
use gpui::{AnyElement, Context, Corners, IntoElement, Pixels, SharedString, Size, Window, div, prelude::*, px};

use super::caption::card_title;
use super::card::{CardShape, TitleCard};
use super::frame::{self, Scale};
use super::hover::{Shell, hover_shell};
use super::markers::{RatingPlace, added_count_badge, match_badge, rating_badge, status_markers};
use crate::components::title;
use crate::images::{ImageBox, Placeholder};
use crate::ribbon::{Ribbon, RibbonLook, RibbonSource};
use crate::theme::{self, TitleSize};

/// L'image d'une vignette grandit un peu sous le pointeur (`.wide:hover img`).
const ZOOM: f32 = 0.04;

impl TitleCard {
    pub(super) fn landscape(&self) -> bool {
        self.shape == CardShape::Landscape
    }

    /// L'image de la carte, aux coins `corners` ; `lift` : l'avancée du survol.
    pub(super) fn picture(
        &self,
        size: Size<Pixels>,
        corners: Corners<Pixels>,
        lift: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        // L'hôte la dessine lui-même (une affiche qui reprend ses couleurs).
        if let Some(drawn) = self.outside_layer(|dress| &dress.picture, size, window, cx) {
            return vec![drawn];
        }
        let key = &self.model.key;
        let landscape = self.landscape();
        let url = if landscape {
            self.model.banner_url.clone()
        } else {
            self.model.poster_url.clone()
        };
        // Pas d'image du tout : son titre tient l'affiche, jamais un rectangle vide.
        if url.is_none() {
            return vec![self.titled_ground(size, corners).into_any_element()];
        }
        let zoom = if landscape { 1.0 + ZOOM * lift } else { 1.0 };
        let base = ImageBox::new(SharedString::from(format!("card-image-{key}")), url)
            .display_size(size)
            .corners(corners)
            .zoom(zoom);
        // Une vignette entamée montre l'instant de sa REPRISE (la case de la planche trickplay), posé
        // par-dessus l'image du titre : une planche qui ne charge pas la laisse voir.
        let resume = self.model.resume_frame.as_ref().filter(|_| landscape).map(|frame| {
            let sheet = ImageBox::new(
                SharedString::from(format!("card-resume-{key}")),
                Some(frame.url.clone()),
            )
            // La case SEULE, découpée au décodage (I-7) : jamais la planche entière en mémoire.
            .tile(
                frame.columns as u32,
                frame.rows as u32,
                frame.col as u32,
                frame.row as u32,
            )
            .display_size(size)
            .placeholder(Placeholder::None)
            .corners(corners)
            .zoom(zoom);
            // En absolu : dans le flux, elle se poserait SOUS l'image du titre, hors du cadre.
            div().absolute().inset_0().child(sheet).into_any_element()
        });
        std::iter::once(base.into_any_element()).chain(resume).collect()
    }

    fn titled_ground(&self, size: Size<Pixels>, corners: Corners<Pixels>) -> gpui::Div {
        let p = theme::palette();
        let ground = div()
            .absolute()
            .inset_0()
            .bg(p.surface_2)
            .flex()
            .items_center()
            .p(px(16.0));
        let name = title(card_title(&self.model), TitleSize::D3);
        ground
            .rounded_tl(corners.top_left)
            .rounded_tr(corners.top_right)
            .rounded_bl(corners.bottom_left)
            .rounded_br(corners.bottom_right)
            .child(name.max_width(size.width - px(32.0)).lines(4).color(p.text_secondary))
    }

    /// Ce qui se lit au repos ; il s'efface (`rest`, 1 → 0) quand le survol prend sa place.
    pub(super) fn marks(&self, rest: f32) -> Vec<AnyElement> {
        let s = Scale(1.0);
        let (key, watched, landscape) = (&self.model.key, self.is_watched(), self.landscape());
        let started = !watched && self.model.progress_percent >= 1.0;
        let mut marks: Vec<AnyElement> = Vec::new();
        if !landscape {
            let grouped = i64::from(self.model.item.recently_added_count.unwrap_or(0));
            marks.extend(added_count_badge(s, grouped).map(IntoElement::into_any_element));
        }
        marks.extend(
            self.matched
                .map(|percent| match_badge(percent, rest).into_any_element()),
        );
        let foot = self.outside_foot();
        let place = if foot > 0.0 {
            RatingPlace::Above(foot)
        } else if started && !landscape {
            RatingPlace::AboveProgress
        } else {
            RatingPlace::BottomLeft
        };
        let rating = rating_badge(format!("card-rating-{key}"), s, &self.model.markers, place, rest);
        marks.extend(rating.map(IntoElement::into_any_element));
        let statuses = status_markers(s, &self.statuses(), self.model.markers.device, rest);
        marks.extend(statuses.map(IntoElement::into_any_element));
        // Une affiche entamée porte son ruban ; une vignette l'a sous son image.
        if started && !landscape {
            let ribbon = Ribbon::new(self.ribbon_source())
                .look(RibbonLook::Thin)
                .progress((self.model.progress_percent / 100.0) as f32);
            let strip = div()
                .absolute()
                .left(px(8.0))
                .right(px(8.0))
                .bottom(px(9.0))
                .opacity(rest);
            marks.push(strip.child(ribbon).into_any_element());
        }
        marks
    }

    pub(super) fn ribbon_source(&self) -> RibbonSource {
        let (poster, banner) = (self.model.poster_url.as_deref(), self.model.banner_url.as_deref());
        let picture = if self.landscape() {
            banner.or(poster)
        } else {
            poster.or(banner)
        };
        RibbonSource::new(&self.model.item.id, picture)
    }

    /// Le plateau au survol, et les puces de qualité ; rien pour une affiche qui s'ouvre.
    /// Une bande-annonce ne garde que les gestes : ni voile, ni étoiles, ni puces.
    pub(super) fn hover_layers(&self, reveal: f32, window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        // Il n'existe que pendant le survol, et le temps de son fondu de sortie.
        if !(self.hovered || reveal > 0.001) || self.opens(cx) {
            return Vec::new();
        }
        let film = self.film(window, cx);
        let veil = 1.0 - film.playing;
        // La souris immobile, les gestes laissent la vidéo seule ; ils ne bougent pas en partant.
        let still = |layer: gpui::Div| {
            div()
                .absolute()
                .inset_0()
                .opacity(film.awake)
                .child(layer)
                .into_any_element()
        };
        let shell = Shell {
            corner: self.landscape(),
            foot: 0.0,
            veil,
            slim: self.still(),
        };
        if let Some(group) = self.outside_hover(window, cx) {
            let shell = Shell {
                foot: self.outside_foot(),
                ..shell
            };
            let shell = hover_shell(Scale(1.0), shell, reveal, group);
            return vec![still(shell)];
        }
        let Some(overlay) = self.overlay(cx) else {
            return Vec::new();
        };
        let s = Scale(1.0);
        let group = self.hover_group(s, &overlay, window, cx);
        let shell = hover_shell(s, shell, reveal, group);
        let meta = self.meta.as_ref();
        let meta = meta.map(|meta| super::meta_chips::meta_layer(s, meta, reveal * veil).into_any_element());
        std::iter::once(still(shell)).chain(meta).collect()
    }

    /// Les coins de l'image : tous au repos ; ouverte, ceux de droite sont au volet.
    pub(super) fn picture_corners(open: f32) -> Corners<Pixels> {
        let all = frame::clip().corners(true, true);
        if open <= 0.001 {
            return all;
        }
        Corners {
            top_right: px(0.0),
            bottom_right: px(0.0),
            ..all
        }
    }
}
