//! LES ARRIVÉES : une liste à affiches dont des éléments avancent (`progress`) se montre en MUR — chaque affiche reprend
//! ses couleurs à mesure que l'élément arrive, le pourcentage en grand, ce qu'il reste dessous. Un élément qui attend
//! est en gris ; un élément arrivé (sa pastille de succès, sans avancement) est en couleurs.
//!
//! Tout ce qu'une ligne sait faire reste là : l'ouvrir, son action, le menu « ⋯ », la sélection, le détail dépliable.
use gpui::{AnyElement, Context, Div, div, prelude::*, px};
use tentacle_client::{ViewListItem, ViewListLook, ViewThumb, ViewTone};
use tentacle_gpui_kit::bench;
use tentacle_gpui_kit::cards::clip::CardClip;
use tentacle_gpui_kit::components::{ButtonSize, TitleSize, check, title};
use tentacle_gpui_kit::theme::{self, Scope, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};

use crate::pane::Pane;
use crate::{look, parts};

pub(super) const GAP: f32 = 20.0;
const RADIUS: f32 = 14.0;
/// La largeur de repos d'une affiche du mur ; ses colonnes remplissent la page.
const REST: f32 = 196.0;

/// Une liste se montre-t-elle en mur ? L'extension le dit (`look`) ; sinon : des affiches, dont une au moins avance.
/// PUR, testé.
pub(super) fn is_wall(look: Option<ViewListLook>, thumb: ViewThumb, items: &[ViewListItem]) -> bool {
    if let Some(look) = look {
        return look == ViewListLook::Wall;
    }
    thumb == ViewThumb::Poster
        && items.iter().any(|item| item.progress.is_some())
        && items.iter().all(|item| item.controls.is_empty())
}

/// Ce que l'affiche a de ses couleurs : son avancement ; sinon ce que l'extension en dit (`reveal`) ; sans rien, tout si l'élément est là, rien sinon. PUR, testé.
#[allow(clippy::cast_possible_truncation)]
fn share_of(item: &ViewListItem, value: Option<f64>) -> f32 {
    let arrived = item.badges.iter().any(|badge| badge.tone == ViewTone::Success);
    match (&item.progress, value) {
        (Some(_), Some(value)) => value as f32,
        _ => item
            .reveal
            .map_or(if arrived { 1.0 } else { 0.0 }, |share| share as f32),
    }
}

/// `(largeur, colonnes)` d'un mur qui remplit `width`. PUR, testé.
fn columns(width: f32) -> (f32, usize) {
    let count = ((width + GAP) / (REST + GAP)).floor().max(1.0);
    (
        (((width - GAP * (count - 1.0)) / count) * 2.0).floor() / 2.0,
        count as usize,
    )
}

impl Pane {
    /// Le mur ; `width` : la largeur mesurée de son bloc.
    pub(super) fn arrivals(
        &mut self,
        key: &str,
        items: &[&ViewListItem],
        width: f32,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) -> Div {
        // La page s'éclaire de ce qui arrive en premier.
        let nearest = items
            .iter()
            .filter(|item| item.image.is_some())
            .filter_map(|item| Some((item.progress.as_ref()?.value?, item)))
            .max_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, item)) = nearest {
            self.feature(item.image.as_ref(), cx);
        }
        let (card, _) = columns(width);
        let places = self.ui.rows.clone();
        let cards: Vec<AnyElement> = items
            .iter()
            .map(|item| {
                let scope = format!("{key}/{}", item.id);
                // Loin de l'écran, une affiche n'est qu'une cale de sa hauteur.
                let far = places.far_height(&scope, window);
                let content = match far {
                    Some(height) => div().w(px(card)).h(px(height)).into_any_element(),
                    None => self.arrival(key, item, card, window, cx),
                };
                div()
                    .relative()
                    .flex_none()
                    .w(px(card))
                    .child(content)
                    .child(places.probe(scope, far.is_some(), window))
                    .into_any_element()
            })
            .collect();
        div()
            .w_full()
            .flex()
            .flex_wrap()
            .gap_x(px(GAP))
            .gap_y(px(28.0))
            .children(cards)
    }

    fn arrival(
        &mut self,
        key: &str,
        item: &ViewListItem,
        width: f32,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let film = item.image.as_ref().and_then(|image| self.skin_of(image, cx));
        match film {
            Some(skin) => {
                theme::scoped(Scope::Film(skin), || self.arrival_card(key, item, width, window, cx)).into_any_element()
            }
            None => self.arrival_card(key, item, width, window, cx).into_any_element(),
        }
    }

    fn arrival_card(
        &mut self,
        key: &str,
        item: &ViewListItem,
        width: f32,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let p = theme::palette();
        let scope = format!("{key}/{}", item.id);
        let height = (width * 1.5).round();
        let clip = CardClip::new(px(RADIUS));
        let value = item.progress.as_ref().and_then(|progress| self.progress_now(progress));
        let share = share_of(item, value);
        let selecting = self.is_selecting(key);
        let chosen = selecting && self.ui.selected.contains(&item.id);
        let hovered = self.ui.hovered.as_deref() == Some(scope.as_str());
        let menu_open = self.ui.menu.as_deref() == Some(format!("{scope}/menu").as_str());

        let mut frame = div()
            .relative()
            .w(px(width))
            .h(px(height))
            .rounded(px(RADIUS))
            .bg(p.surface_2)
            .shadow(theme::elev_1());
        frame = match &item.image {
            Some(image) => frame.child(self.revealed_image(&scope, image, (width, height), clip, share, cx)),
            None => frame.child(
                clip.fill().p(px(16.0)).flex().items_center().justify_center().child(
                    title(item.title.clone(), TitleSize::D3)
                        .max_width(px(width - 32.0))
                        .lines(4),
                ),
            ),
        };
        // En haut à gauche : le pourcentage de ce qui avance, sinon l'état en pastille.
        let mark: AnyElement = match value {
            Some(value) => title(parts::percent(value), TitleSize::D2)
                .points(px((width * 0.2).clamp(34.0, 48.0)))
                .color(theme::hex(0xFFFFFF))
                .into_any_element(),
            None => div()
                .flex()
                .flex_wrap()
                .gap(px(6.0))
                .children(item.badges.iter().map(look::badge_on_media))
                .into_any_element(),
        };
        frame = frame.child(
            div()
                .absolute()
                .top(px(12.0))
                .left(px(12.0))
                .right(px(48.0))
                .child(mark),
        );
        if selecting {
            frame = frame.child(div().absolute().top(px(10.0)).right(px(10.0)).child(check(chosen)));
        } else if hovered || menu_open {
            frame = frame.child(div().absolute().top(px(8.0)).right(px(8.0)).children(self.action_menu(
                &item.actions,
                &scope,
                cx,
            )));
        }
        let journey = item
            .journey
            .as_ref()
            .map(|journey| super::journey::ribbon(journey, false).mt(px(10.0)));
        let gap = if journey.is_some() { 9.0 } else { 12.0 };
        let mut caption = div().w_full().mt(px(gap)).flex().flex_col().gap(px(2.0)).child(
            div()
                .text_size(px(15.0))
                .line_height(px(21.0))
                .font_weight(WEIGHT_SEMIBOLD)
                .text_color(p.text_primary)
                .truncate()
                .child(item.title.clone()),
        );
        for (index, line) in super::arrival_words::lines_of(item).into_iter().enumerate() {
            caption = caption.child(
                div()
                    .text_size(px(if index == 0 { 14.0 } else { 13.0 }))
                    .line_height(px(20.0))
                    .font_weight(WEIGHT_MEDIUM)
                    .text_color(if index == 0 { p.text_secondary } else { p.text_tertiary })
                    .line_clamp(2)
                    .text_ellipsis()
                    .child(line),
            );
        }
        caption = caption.children(crate::media::logos(&scope, &item.logos, 20.0, 5, cx).map(|row| row.mt(px(4.0))));
        if let Some(primary) = item.primary.as_ref().filter(|_| !selecting) {
            let button = self.action_button_sized(primary, &scope, ButtonSize::Small, cx);
            caption = caption.child(div().mt(px(8.0)).flex().child(button));
        }
        if !item.detail.is_empty() {
            caption = caption.child(self.arrival_detail(item, &scope, window, cx));
        }
        let (hover_scope, click_scope, item_id, open) =
            (scope.clone(), scope.clone(), item.id.clone(), item.open.clone());
        div()
            .id(look::id(&scope, "arrival"))
            .relative()
            .w(px(width))
            .flex()
            .flex_col()
            .children(bench::probe(format!("ext.item.{}", item.id)))
            .child(frame.when(chosen, |frame| {
                frame.child(clip.fill().border_3().border_color(p.accent))
            }))
            .children(journey)
            .child(caption)
            .when(selecting || open.is_some(), |card| card.cursor_pointer())
            .on_hover(cx.listener(move |pane, hovered: &bool, _, cx| {
                // Quitter une affiche n'efface pas le survol d'une AUTRE.
                if *hovered || pane.ui.hovered.as_deref() == Some(hover_scope.as_str()) {
                    pane.ui.hovered = hovered.then(|| hover_scope.clone());
                    cx.notify();
                }
            }))
            .on_click(cx.listener(move |pane, _, _, cx| {
                if pane.ui.selecting.is_some() {
                    pane.ui.toggle_selected(&item_id);
                    cx.notify();
                } else if let Some(open) = &open {
                    pane.act(open, &click_scope, Default::default(), None, cx);
                }
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::super::arrival_words::lines_of;
    use super::*;
    use tentacle_client::{ViewBadge, ViewProgress};

    fn item(progress: Option<f64>, tone: ViewTone) -> ViewListItem {
        ViewListItem {
            id: "a".into(),
            title: "Un élément".into(),
            subtitle: Some("Ce que c'est".into()),
            text: None,
            image: None,
            icon: None,
            badges: vec![ViewBadge {
                label: "État".into(),
                tone,
                icon: None,
            }],
            meta: vec!["hier".into(), "ici".into(), "là".into()],
            logos: Vec::new(),
            progress: progress.map(|value| ViewProgress {
                value: Some(value),
                label: Some("encore 14 min".into()),
                tone: ViewTone::Info,
                eta_sec: None,
                at: None,
            }),
            subject: None,
            open: None,
            primary: None,
            actions: Vec::new(),
            controls: Vec::new(),
            detail: Vec::new(),
            reveal: None,
            journey: None,
        }
    }

    #[test]
    fn a_list_of_posters_that_arrive_is_a_wall() {
        let (coming, waiting) = (item(Some(0.4), ViewTone::Info), item(None, ViewTone::Brand));
        assert!(is_wall(None, ViewThumb::Poster, &[coming.clone(), waiting.clone()]));
        assert!(!is_wall(None, ViewThumb::Square, std::slice::from_ref(&coming)));
        assert!(!is_wall(None, ViewThumb::Poster, std::slice::from_ref(&waiting)));
        // L'extension tranche, si elle le dit.
        assert!(is_wall(Some(ViewListLook::Wall), ViewThumb::Poster, &[waiting]));
        assert!(!is_wall(Some(ViewListLook::Rows), ViewThumb::Poster, &[coming]));
    }

    #[test]
    fn what_waits_is_gray_and_what_is_here_has_all_its_colors() {
        assert_eq!(share_of(&item(None, ViewTone::Brand), None), 0.0);
        assert_eq!(share_of(&item(None, ViewTone::Success), None), 1.0);
        assert!((share_of(&item(Some(0.4), ViewTone::Info), Some(0.4)) - 0.4).abs() < 1e-6);
    }

    #[test]
    fn the_wall_fills_its_page() {
        assert_eq!(columns(1140.0), (212.0, 5));
        assert_eq!(columns(100.0).1, 1);
        let lines = lines_of(&item(Some(0.4), ViewTone::Info));
        assert_eq!(lines, ["encore 14 min", "Ce que c'est", "hier"]);
    }
}
