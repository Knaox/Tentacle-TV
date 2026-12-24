//! Les menus « Année », « Note minimum » et « Plateformes » de la barre d'outils —
//! `YearMenu`, `RatingMenu`, `PlatformMenu` (`LibraryFilterMenus.tsx`) dans leur `FilterMenu` :
//! une pastille qui ouvre un petit panneau dessous ; posée, elle dit la sélection et porte une
//! croix qui l'efface sans ouvrir le menu.
use gpui::{ClickEvent, Context, Div, Entity, SharedString, div, prelude::*, px};
use tentacle_client::LibraryBrowseGesture;
use tentacle_gpui_kit::components::{Field, InputState, Range, menu};
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, i18n, icon};

use super::anchor::anchored_menu;
use super::toolbar::chip;
use super::{BrowseBar, OpenMenu};

impl BrowseBar {
    /// La pastille d'un filtre : son libellé (ou la sélection), le chevron, ou la croix qui efface.
    pub(super) fn filter_chip(
        &self,
        name: &'static str,
        which: OpenMenu,
        label: String,
        value: Option<String>,
        clear: Vec<LibraryBrowseGesture>,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let active = value.is_some();
        let ink = super::toolbar::chip_ink(active);
        let trigger = chip(name, active)
            .on_click(Self::toggle_menu(which, cx))
            .child(div().max_w(px(224.0)).truncate().child(value.unwrap_or(label)));
        if !active {
            return trigger.child(
                div()
                    .mr(px(-2.0))
                    .opacity(0.7)
                    .child(icon(Icon::CaretDownBold, px(12.0), ink)),
            );
        }
        trigger.child(
            div()
                .id(SharedString::from(format!("{name}.clear")))
                .mr(px(-6.0))
                .size(px(20.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .hover(move |style| style.bg(gpui::Rgba { a: 0.18, ..ink }))
                .on_click(cx.listener(move |bar, _: &ClickEvent, window, cx| {
                    cx.stop_propagation();
                    bar.open_menu = None;
                    bar.rating_draft = None;
                    if which == OpenMenu::Year {
                        for input in [bar.year_from.clone(), bar.year_to.clone()] {
                            input.update(cx, |input, cx| input.set_value("", window, cx));
                        }
                    }
                    bar.apply(clear.clone(), cx);
                }))
                .child(icon(Icon::XBold, px(11.0), ink)),
        )
    }

    /// « Année » : deux champs, de… à… (`De — À`).
    pub(super) fn year_menu(&self, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let (from, to) = (self.state.year_from, self.state.year_to);
        let value = (from.is_some() || to.is_some()).then(|| {
            let side = |year: Option<i64>| year.map_or_else(|| "…".to_owned(), |year| year.to_string());
            format!("{} — {}", side(from), side(to))
        });
        let trigger = self.filter_chip(
            "library.year",
            OpenMenu::Year,
            i18n::tr("common:sortYear"),
            value,
            vec![LibraryBrowseGesture::ClearYears],
            cx,
        );
        let field = |input: &Entity<InputState>| div().flex_1().min_w_0().child(Field::new(input).compact());
        let panel = menu().w(px(270.0)).child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .p(px(4.0))
                .child(field(&self.year_from))
                .child(div().text_size(px(15.0)).text_color(p.text_tertiary).child("—"))
                .child(field(&self.year_to)),
        );
        anchored_menu(
            "library.year.menu",
            self.open_menu == Some(OpenMenu::Year),
            trigger,
            panel,
            Self::close_menu(cx),
            self.anchor(OpenMenu::Year),
            false,
        )
    }

    /// « Note minimum » : le curseur de 0 à 10 par demi-point, la valeur à droite, ses repères.
    pub(super) fn rating_menu(&self, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let current = self.rating_draft.unwrap_or(self.state.rating_min).unwrap_or(0.0);
        let value = (current > 0.0).then(|| format!("★ {current:.1}+"));
        let trigger = self.filter_chip(
            "library.rating",
            OpenMenu::Rating,
            i18n::tr("common:ratingMin"),
            value,
            vec![LibraryBrowseGesture::ClearRating],
            cx,
        );
        let bar = cx.entity().downgrade();
        let track = Range::new("library.rating.range", current as f32, 0.0..=10.0)
            .step(0.5)
            .on_change(move |value, _, cx| {
                bar.update(cx, |bar, cx| bar.set_rating(f64::from(value), cx)).ok();
            });
        let legend = |text: &'static str| div().child(text);
        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .text_size(px(15.0))
            .line_height(px(20.0))
            .child(div().text_color(p.text_secondary).child(i18n::tr("common:ratingMin")))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .font_weight(WEIGHT_SEMIBOLD)
                    .text_color(p.text_primary)
                    .children((current > 0.0).then(|| icon(Icon::StarFill, px(13.0), p.text_primary)))
                    .child(if current > 0.0 {
                        format!("{current:.1}+")
                    } else {
                        i18n::tr("common:ratingAny")
                    }),
            );
        let panel = menu().w(px(270.0)).child(
            div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .px(px(10.0))
                .pt(px(6.0))
                .pb(px(8.0))
                .child(header)
                .child(track)
                .child(
                    div()
                        .flex()
                        .justify_between()
                        .text_size(px(12.0))
                        .line_height(px(18.0))
                        .text_color(p.text_tertiary)
                        .child(legend("0"))
                        .child(legend("5"))
                        .child(legend("10")),
                ),
        );
        anchored_menu(
            "library.rating.menu",
            self.open_menu == Some(OpenMenu::Rating),
            trigger,
            panel,
            Self::close_menu(cx),
            self.anchor(OpenMenu::Rating),
            false,
        )
    }

    /// Une note posée au curseur : un geste seulement quand elle change de demi-point.
    fn set_rating(&mut self, value: f64, cx: &mut Context<Self>) {
        let next = (value > 0.0).then_some(value);
        if self.rating_draft.unwrap_or(self.state.rating_min) != next {
            // Le curseur suit la main tout de suite ; la grille suit le geste du moteur.
            self.rating_draft = Some(next);
            self.apply(vec![LibraryBrowseGesture::SetRatingMin { value: next }], cx);
        }
    }

    /// Une année tapée : un nombre la pose, un champ vide l'enlève (`parseInt`).
    pub(super) fn year_typed(&mut self, from: bool, cx: &mut Context<Self>) {
        let input = if from { &self.year_from } else { &self.year_to };
        let value = input.read(cx).value().trim().parse::<i64>().ok();
        let current = if from { self.state.year_from } else { self.state.year_to };
        if value != current {
            let gesture = if from {
                LibraryBrowseGesture::SetYearFrom { value }
            } else {
                LibraryBrowseGesture::SetYearTo { value }
            };
            self.apply(vec![gesture], cx);
        }
    }
}
