//! LES ARRIVÉES : une liste à affiches dont des éléments avancent (`progress`) se montre en MUR — chaque affiche reprend
//! ses couleurs à mesure que l'élément arrive, le pourcentage en grand, ce qu'il reste dessous. Un élément qui attend
//! est en gris ; un élément arrivé (sa pastille de succès, sans avancement) est en couleurs.
//!
//! Tout ce qu'une ligne sait faire reste là : l'ouvrir, son action, le menu « ⋯ », la sélection, le détail dépliable.
use gpui::{AnyElement, Context, Div, div, prelude::*, px};
use tentacle_client::view_wall::share_of;
use tentacle_client::{ViewGridItem, ViewListItem};
use tentacle_gpui_kit::bench;
use tentacle_gpui_kit::cards::clip::CardClip;
use tentacle_gpui_kit::cards::outside::title_of;
use tentacle_gpui_kit::cards::{self, Seat};
use tentacle_gpui_kit::components::{ButtonSize, TitleSize, check, title};
use tentacle_gpui_kit::theme::{self, Scope, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};

use super::arrival_rules::{GAP, columns};
use super::card::CardShape;
use super::title_card::Spot;
use crate::pane::Pane;
use crate::{look, parts};

const RADIUS: f32 = 14.0;

/// Une ligne du mur, telle que la carte d'un titre la lit : ce qui s'écrit dessous reste au mur.
fn as_case(item: &ViewListItem, share: f32) -> ViewGridItem {
    ViewGridItem {
        id: item.id.clone(),
        title: item.title.clone(),
        subtitle: item.subtitle.clone(),
        image: item.image.clone(),
        backdrop: None,
        badges: item.badges.clone(),
        band: None,
        lines: Vec::new(),
        logos: Vec::new(),
        progress: None,
        rating: None,
        subject: item.subject.clone(),
        open: item.open.clone(),
        primary: item.primary.clone(),
        actions: item.actions.clone(),
        reveal: Some(f64::from(share)),
    }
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
        let (card, columns) = columns(width);
        let places = self.ui.rows.clone();
        let cards: Vec<AnyElement> = items
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let scope = format!("{key}/{}", item.id);
                // Loin de l'écran, une affiche n'est qu'une cale de sa hauteur.
                let far = places.far_height(&scope, window);
                let content = match far {
                    Some(height) => div().w(px(card)).h(px(height)).into_any_element(),
                    None => {
                        let seat = Seat::of(key, index, columns, GAP);
                        self.arrival(key, item, (card, seat), window, cx)
                    }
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
        width: (f32, Seat),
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

    /// L'image d'un élément qui n'est pas un titre, ou qu'on est en train de cocher.
    fn arrival_frame(
        &mut self,
        item: &ViewListItem,
        scope: &str,
        (width, share, value): (f32, f32, Option<f64>),
        cx: &mut Context<Self>,
    ) -> Div {
        let p = theme::palette();
        let height = (width * 1.5).round();
        let clip = CardClip::new(px(RADIUS));
        let selecting = self.ui.selecting.is_some();
        let chosen = selecting && self.ui.selected.contains(&item.id);
        let hovered = self.ui.hovered.as_deref() == Some(scope);
        let menu_open = self.ui.menu.as_deref() == Some(format!("{scope}/menu").as_str());
        let mut frame = div()
            .relative()
            .w(px(width))
            .h(px(height))
            .rounded(px(RADIUS))
            .bg(p.surface_2)
            .shadow(theme::elev_1());
        frame = match &item.image {
            Some(image) => frame.child(self.revealed_image(scope, image, (width, height), clip, share, cx)),
            None => frame.child(
                clip.fill().p(px(16.0)).flex().items_center().justify_center().child(
                    title(item.title.clone(), TitleSize::D3)
                        .max_width(px(width - 32.0))
                        .lines(4),
                ),
            ),
        };
        if value.is_some() && item.image.is_some() {
            frame = frame.child(super::reveal::figure_shade(clip));
        }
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
                scope,
                cx,
            )));
        }
        frame
    }

    fn arrival_card(
        &mut self,
        key: &str,
        item: &ViewListItem,
        (width, seat): (f32, Seat),
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let p = theme::palette();
        let scope = format!("{key}/{}", item.id);
        let height = (width * 1.5).round();
        let value = item.progress.as_ref().and_then(|progress| self.progress_now(progress));
        // Une part de 0 à 1 : un flottant simple suffit à la dessiner.
        #[allow(clippy::cast_possible_truncation)]
        let share = share_of(item, value) as f32;
        let selecting = self.is_selecting(key);
        let chosen = selecting && self.ui.selected.contains(&item.id);

        // Un titre : la carte de l'app, son survol, sa bande-annonce ; ici, ce qui se dit dessous.
        let titled = item.subject.as_deref().and_then(title_of).is_some() && item.image.is_some() && !selecting;
        // Sa ligne se déroule : l'affiche et ce qui se dit dessous s'écartent ensemble.
        let mut aside = (0.0, 1.0);
        let frame = if titled {
            let spot = Spot {
                shape: CardShape::Poster,
                width,
                row: false,
                gap: GAP,
                seat: Some(seat),
                figure: value,
                bare: true,
            };
            let card = self.title_card(&scope, &as_case(item, share), spot, window, cx);
            aside = cards::aside(&card, cx);
            // La carte réserve dix points sous son image, pour une légende qu'elle n'écrit pas ici.
            div().w(px(width)).h(px(height)).child(card)
        } else {
            self.arrival_frame(item, &scope, (width, share, value), cx)
        };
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
            .left(px(aside.0))
            .opacity(aside.1)
            .when(aside.1 <= 0.001, |card| card.invisible())
            .w(px(width))
            .flex()
            .flex_col()
            .children(bench::probe(format!("ext.item.{}", item.id)))
            .child(frame.when(chosen, |frame| {
                frame.child(CardClip::new(px(RADIUS)).fill().border_3().border_color(p.accent))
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
