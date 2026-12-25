//! Le GROUPE du bas du survol d'une carte : les étoiles (si le moteur offre la note), puis le
//! plateau d'actions dans l'ordre partagé.
use gpui::{AnyElement, App, ClickEvent, Context, IntoElement, Window, canvas, div, prelude::*};
use tentacle_client::CardOverlay;

use super::card::TitleCard;
use super::frame::Scale;
use super::shared::rating_identity;
use super::stars::{HoverHalf, Pick, hover_stars};
use super::tray::{TrayAction, TraySize, TrayTitle, action_tray};
use super::tray_fit::{TrayFit, tray_fit};

/// Des étoiles qui cèdent la vue à la bande-annonce ; à demi parties, elles ne prennent plus un clic.
pub(super) fn yielding(stars: AnyElement, playing: f32) -> AnyElement {
    div()
        .opacity(1.0 - playing)
        .when(playing > 0.5, |stars| stars.invisible())
        .child(stars)
        .into_any_element()
}

impl TitleCard {
    /// Le groupe du bas du survol : les étoiles (si le moteur offre la note), puis le plateau.
    pub(super) fn hover_group(
        &self,
        s: Scale,
        overlay: &CardOverlay,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let corner = self.landscape();
        let details = corner && !self.detail_click;
        let id = format!("card.{}", self.model.key);
        let fit = (!corner).then(|| self.tray_fit(overlay));
        let s = fit.map_or(s, |fit| Scale(s.0 * fit.scale));
        let mut group = Vec::new();
        let playing = self.playing(cx);
        // Une carte tranquille reste une affiche : une seule ligne de gestes, la note vit sur sa fiche.
        if overlay.rate && !self.still() {
            let stars = match rating_identity(&self.model) {
                Some(identity) => {
                    let value = self.shared.read(cx).rating_of(&identity);
                    let (hover, pick) = self.star_acts(cx);
                    hover_stars(&id, s, 16.0, value, self.star_hover, hover, pick)
                        .child(self.control_zone(0))
                        .into_any_element()
                }
                // La note n'est pas encore connue : sa place est tenue (`h-4`).
                None => div().h(s.px(16.0)).into_any_element(),
            };
            group.push(yielding(stars, playing));
        }
        let size = if corner { TraySize::Md } else { TraySize::Sm };
        let title = match (corner, self.model.item.r#type.as_str(), &self.model.item.series_name) {
            (true, "Episode", Some(series)) => format!("{series} — {}", self.model.item.name),
            _ => self.model.item.name.clone(),
        };
        let episode = self.model.item.r#type == "Episode";
        let about = TrayTitle {
            size,
            title: &title,
            episode,
            states: self.states,
            device: self.shared.read(cx).device_state(&self.model.item.id),
        };
        let entity = cx.entity();
        let trailer = self.offers_trailer(cx);
        let tray = action_tray(
            &id,
            s,
            about,
            overlay,
            |action| match action {
                // Cinq ronds au plus : la bande-annonce prend la place du hors ligne, que la fiche garde.
                TrayAction::Offline if trailer && !corner => None,
                TrayAction::Play | TrayAction::Toggle(_) | TrayAction::Offline => Some(Self::click(&entity, action)),
                // « Plus d'infos » d'une vignette ouvre la fiche ; sur une affiche, le clic de la carte le fait.
                TrayAction::Details if details => Some(Self::click(&entity, action)),
                TrayAction::Trailer if trailer => Some(Self::click(&entity, action)),
                _ => None,
            },
            window,
            cx,
        );
        let tray = match fit {
            Some(fit) => fit.lay(tray),
            None => tray,
        };
        group.push(tray.child(self.control_zone(1)).into_any_element());
        group
    }

    /// Le plateau se resserre sur une affiche étroite, ou passe sur deux lignes (`tray_fit`).
    fn tray_fit(&self, overlay: &CardOverlay) -> TrayFit {
        let play = usize::from(overlay.play_in_tray && overlay.play.is_some());
        tray_fit(
            f32::from(self.width),
            play + overlay.toggles.len() + overlay.extras.len(),
        )
    }

    /// Le survol et le clic d'un cran d'étoile.
    pub(super) fn star_acts(&self, cx: &Context<Self>) -> (impl Fn(u8) -> HoverHalf, impl Fn(u8) -> Pick) {
        let (hovering, picking) = (cx.entity(), cx.entity());
        let hover = move |score: u8| -> HoverHalf {
            let entity = hovering.clone();
            Box::new(move |hovered: &bool, _: &mut Window, cx: &mut App| {
                let hovered = *hovered;
                entity.update(cx, |card, cx| {
                    // Quitter un cran n'efface que SON survol (le suivant a déjà pris la main).
                    if hovered || card.star_hover == Some(score) {
                        card.star_hover = hovered.then_some(score);
                        cx.notify();
                    }
                });
            })
        };
        let pick = move |score: u8| -> Pick {
            let entity = picking.clone();
            Box::new(move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                entity.update(cx, |card, cx| card.rate(score, cx));
            })
        };
        (hover, pick)
    }

    /// Relève, au dessin, la zone d'une commande (0 : les étoiles, 1 : le plateau) : le pointeur
    /// qui s'y tient ne lance pas d'aperçu, même entre deux boutons (`pointerSpot`, `engage.rs`).
    pub(super) fn control_zone(&self, slot: usize) -> impl IntoElement {
        let zones = self.controls.clone();
        canvas(
            move |bounds, _, _| {
                let mut all = zones.get();
                all[slot] = Some(bounds);
                zones.set(all);
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }
}
