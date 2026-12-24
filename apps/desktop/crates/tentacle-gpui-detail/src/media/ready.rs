//! LA FICHE, SON TITRE CONNU : ce qu'elle demande, ses couleurs, l'arrivée, puis la scène — son image s'y fond
//! quand elle est décodée (`known.rs`).
use gpui::{AnyElement, App, Bounds, Context, IntoElement, Window, point, px, size};
use tentacle_client::FicheView;
use tentacle_gpui_kit::paint::ambient::{self, Backdrop};
use tentacle_gpui_kit::{comeback, page, theme::film};

use super::geometry::Geometry;
use super::{MediaPage, stage, title};
use crate::paint::art::Art;

/// Les images de la scène, demandées à chaque rendu (elles restent « en service »).
pub(crate) struct StageArt {
    pub backdrop: Art,
    /// L'affiche : elle fait la scène d'un titre sans décor, et le visuel du vol.
    pub poster: Art,
    /// Le logo du TITRE (`title::LOGO`), pas celui qu'un épisode emprunte à sa série.
    pub logo: Art,
}

impl StageArt {
    fn fetch(view: &FicheView, window: &mut Window, cx: &mut App) -> Self {
        let backdrop = Art::fetch(view.backdrop_url.as_deref(), window, cx);
        let alone = matches!(backdrop, Art::Missing | Art::Failed);
        Self {
            poster: Art::fetch(view.poster_url.as_deref().filter(|_| alone), window, cx),
            logo: Art::fetch(
                (view.logo_url.as_deref()).filter(|url| title::LOGO && url.contains(&format!("/Items/{}/", view.id))),
                window,
                cx,
            ),
            backdrop,
        }
    }

    fn settled(&self) -> bool {
        self.backdrop.settled() && self.poster.settled() && self.logo.settled()
    }

    /// Son image se charge : la place est déjà la sienne, sombre dans les deux schémas.
    pub(super) fn coming(&self) -> bool {
        matches!(self.backdrop, Art::Loading) || matches!(self.poster, Art::Loading)
    }

    pub(super) fn any(&self) -> bool {
        self.backdrop.image().is_some() || self.poster.image().is_some()
    }
}

impl MediaPage {
    /// La fiche, son titre connu.
    pub(super) fn ready(
        &mut self,
        view: &FicheView,
        geometry: &Geometry,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.ensure_actions(view, cx);
        self.ensure_together(cx);
        self.ensure_kept(view, cx);
        self.ensure_deletion(view, cx);
        // Les couleurs de son film, sans attendre son image ; le nom que le retour dira d'elle.
        film::show_any(&[view.halo_url.as_deref(), view.poster_url.as_deref()], cx);
        comeback::name(view.name.clone(), cx);
        let art = StageArt::fetch(view, window, cx);
        if page::speaks() && art.settled() {
            // La scène couvre les lumières du fond ; sans image, ce sont elles qui l'éclairent.
            ambient::set_backdrop(if art.any() { Backdrop::Plain } else { Backdrop::Ours }, cx);
        }
        let holding = self.arrival.holding(art.settled(), window);
        // La porte d'arrivée (`arrival.rs`) ; les sections viennent une fois la fiche montrée.
        let revealed = self.report_arrival(holding, art.any(), cx);
        // Ce que montrent les sections se demande dès le titre connu, pendant que son image se charge : montées,
        // elles n'attendent plus un aller-retour de plus. Leurs images, elles, ne partent qu'avec elles.
        self.ensure_seasons(view, cx);
        self.ensure_rows(view, cx);
        // La scène d'abord, ses sections à l'image d'après : la première image d'une page est la plus chère.
        let staged = std::mem::replace(&mut self.staged, true);
        if !staged {
            window.request_animation_frame();
        }
        if staged && (revealed || self.scroll.offset().y < px(-1.0)) {
            self.sections_ready = true;
            self.ensure_reel(view, cx);
            self.center_ribbons(geometry);
        }
        // Le visuel de la carte grandit jusqu'à la boîte de l'image, et s'y fond.
        let poster_scene = art.backdrop.image().is_none();
        let left = if poster_scene {
            geometry.width + geometry.bleed_right - geometry.poster_width()
        } else {
            -geometry.bleed
        };
        let target = Bounds::new(
            point(px(left), px(0.0)),
            size(
                px(geometry.width + geometry.bleed_right - left),
                px(geometry.scene_height),
            ),
        );
        let flying = self.flight.as_mut().and_then(|flight| {
            let picture = art.poster.image().cloned().zip(view.poster_url.clone());
            flight.element(target, picture, revealed, window, cx)
        });
        if self.flight.as_ref().is_some_and(|flight| flight.over()) {
            self.flight = None;
        }
        let cascade = self.arrival.cascade();
        stage::scene(self, view, (&art, geometry), (cascade, flying), window, cx).into_any_element()
    }
}
