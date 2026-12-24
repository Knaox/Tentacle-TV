//! LA RANGÉE D'OUTILS d'une grille (`.chips`) : les tris en puces — la choisie s'inverse, la toucher encore
//! retourne son sens —, puis à droite la recherche, « Filtrer », et ce que la page y ajoute (« Sélectionner »,
//! grille ou liste). Les filtres sont dans un tiroir, sous la rangée ; ce qui est posé reste dit, un par un.
//! Une liste met en tête ses étapes ou son regroupement, et ses tris dans le tiroir.
use gpui::{ClickEvent, Context, Div, MouseButton, MouseDownEvent, SharedString, Stateful, Window, div, prelude::*, px};
use tentacle_client::LibraryBrowseGesture;
use tentacle_gpui_kit::components::{Chip, Segmented, ThemedInput, focus_on_press, tip};
use tentacle_gpui_kit::motion;
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, i18n, icon, t};

use super::{BrowseBar, OpenMenu};
use crate::library::sort::COLOR;

/// Le visionnage : le filtre posé, son libellé. Une clé vide : tous.
const STATUSES: [(&str, &str); 3] = [
    ("", "common:allFilter"),
    ("IsUnplayed", "common:unwatched"),
    ("IsResumable", "common:inProgress"),
];

/// Une puce de la rangée (`.chip`) : 36 de haut, en pilule ; allumée, elle s'inverse. Celle du kit, ouverte :
/// un menu s'y ancre, une croix s'y pose.
pub fn chip(name: &'static str, on: bool) -> Stateful<Div> {
    let p = theme::palette();
    let (rest, hover, ink) = if on {
        (p.cta_primary_bg, p.cta_primary_bg_hover, p.cta_primary_fg)
    } else {
        (p.fill_subtle, p.fill_medium, p.text_secondary)
    };
    div()
        .id(name)
        .relative()
        .children(bench::probe(name))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(7.0))
        .h(px(36.0))
        .px(px(15.0))
        .rounded(theme::RADIUS_PILL)
        .bg(rest)
        .hover(move |style| style.bg(hover))
        .text_size(px(13.5))
        .line_height(px(18.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .text_color(ink)
        .whitespace_nowrap()
        .cursor_pointer()
}

/// L'encre d'une puce, pour l'icône qu'on y pose.
pub fn chip_ink(on: bool) -> gpui::Rgba {
    let p = theme::palette();
    if on { p.cta_primary_fg } else { p.text_secondary }
}

impl BrowseBar {
    pub(super) fn gesture(
        &self,
        gesture: LibraryBrowseGesture,
        cx: &mut Context<Self>,
    ) -> impl Fn(&ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static {
        cx.listener(move |bar, _: &ClickEvent, _, cx| {
            bar.open_menu = None;
            bar.apply(vec![gesture.clone()], cx);
        })
    }

    /// Referme le panneau ouvert ; y en avait-il un ?
    pub(super) fn dismiss_menu(&mut self, cx: &mut Context<Self>) -> bool {
        self.open_menu.take().inspect(|_| cx.notify()).is_some()
    }

    pub(super) fn close_menu(
        cx: &mut Context<Self>,
    ) -> impl Fn(&MouseDownEvent, &mut gpui::Window, &mut gpui::App) + 'static {
        cx.listener(|bar, _: &MouseDownEvent, _, cx| {
            bar.open_menu = None;
            cx.notify();
        })
    }

    pub(super) fn toggle_menu(
        which: OpenMenu,
        cx: &mut Context<Self>,
    ) -> impl Fn(&ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static {
        cx.listener(move |bar, _: &ClickEvent, _, cx| {
            bar.open_menu = (bar.open_menu != Some(which)).then_some(which);
            cx.notify();
        })
    }

    /// Les tris. Celui qui est posé dit son sens par une flèche ; le toucher le retourne.
    fn sorts(&self, cx: &mut Context<Self>) -> Div {
        let chips = self.options.sorts.iter().map(|(by, key, order)| {
            let on = self.state.sort_by == *by;
            let descending = self.state.sort_order == "Descending";
            let next = match (on, descending) {
                (true, true) => "Ascending",
                (true, false) => "Descending",
                (false, _) => order,
            };
            let gestures = vec![
                LibraryBrowseGesture::SetSortBy { value: (*by).to_owned() },
                LibraryBrowseGesture::SetSortOrder { value: next.to_owned() },
            ];
            let hint = on.then(|| {
                let way = if descending { "common:sortOrderDesc" } else { "common:sortOrderAsc" };
                format!("{} · {}", i18n::tr(way), t!("library:reverseOrder"))
            });
            let name: SharedString = format!("library.sort.{by}").into();
            let glyph = if *by == COLOR {
                Some(Icon::PaletteFill)
            } else {
                on.then_some(if descending { Icon::ArrowDown } else { Icon::ArrowUp })
            };
            let chip = Chip::new(name, i18n::tr(key)).on(on);
            let chip = glyph.into_iter().fold(chip, Chip::icon);
            hint.into_iter().fold(chip, Chip::title).on_click(cx.listener(
                move |bar, _: &ClickEvent, _, cx| {
                    bar.open_menu = None;
                    bar.apply(gestures.clone(), cx);
                },
            ))
        });
        div().flex().flex_wrap().gap(px(8.0)).children(chips)
    }

    /// La loupe ; touchée, elle s'ouvre en champ. Une recherche posée le garde ouvert.
    fn search(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let p = theme::palette();
        let written = !self.search.read(cx).value().is_empty();
        if !self.searching && !written {
            return chip("library.search", false)
                .w(px(36.0))
                .px(px(0.0))
                .justify_center()
                .tooltip(tip(self.invite.clone()))
                .on_click(cx.listener(|bar, _: &ClickEvent, window, cx| {
                    bar.searching = true;
                    bar.search.update(cx, |search, cx| search.focus(window, cx));
                    cx.notify();
                }))
                .child(icon(Icon::MagnifyingGlass, px(17.0), p.text_secondary))
                .into_any_element();
        }
        let close = div()
            .id("library.search.close")
            .children(bench::probe("library.search.close"))
            .size(px(26.0))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded_full()
            .cursor_pointer()
            .hover(move |style| style.bg(p.fill_medium))
            .on_click(cx.listener(|bar, _: &ClickEvent, window, cx| {
                bar.searching = false;
                bar.search.update(cx, |search, cx| search.set_value("", window, cx));
                cx.notify();
            }))
            .child(icon(Icon::X, px(13.0), p.text_secondary));
        div()
            .children(bench::probe("library.search"))
            .relative()
            .w(px(250.0))
            .h(px(36.0))
            .flex()
            .items_center()
            .gap(px(8.0))
            .pl(px(13.0))
            .pr(px(5.0))
            .rounded(theme::RADIUS_PILL)
            .bg(p.fill_subtle)
            .text_size(px(13.5))
            .text_color(p.text_primary)
            .cursor_text()
            .on_mouse_down(MouseButton::Left, focus_on_press(&self.search))
            .child(icon(Icon::MagnifyingGlass, px(16.0), p.text_tertiary))
            .child(div().flex_1().min_w_0().child(ThemedInput::new(&self.search)))
            .child(close)
            .into_any_element()
    }

    /// Le visionnage : tous, non vus, en cours.
    fn status(&self, cx: &mut Context<Self>) -> Segmented {
        let bar = cx.entity().downgrade();
        let posed = if self.state.is_favorite {
            None
        } else {
            Some(self.state.status_filter.clone().unwrap_or_default())
        };
        let base = Segmented::new("library.status").on_select(move |value, _, cx| {
            let value = (!value.is_empty()).then(|| value.to_owned());
            let _ = bar.update(cx, |bar, cx| {
                bar.open_menu = None;
                bar.apply(vec![LibraryBrowseGesture::PickStatus { value }], cx);
            });
        });
        let segments = STATUSES.iter().fold(base, |view, (key, label)| view.option(*key, i18n::tr(label)));
        posed.into_iter().fold(segments, Segmented::selected)
    }

    fn favorites(&self, cx: &mut Context<Self>) -> Chip {
        let on = self.state.is_favorite;
        Chip::new("library.favorites", i18n::tr("common:favorites"))
            .icon(if on { Icon::HeartFill } else { Icon::Heart })
            .on(on)
            .on_click(self.gesture(LibraryBrowseGesture::ToggleFavorite, cx))
    }

    /// Le tiroir des filtres.
    fn drawer(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let slot = self.drawer_slot.clone().map(|slot| slot(window, cx));
        let row = div()
            .pt(px(12.0))
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.0))
            .children((!self.options.sorts_lead).then(|| self.sorts(cx)))
            .children(slot)
            .children(self.options.show_status.then(|| self.status(cx)))
            .children(self.options.show_favorite.then(|| self.favorites(cx)))
            .child(self.genres_menu(cx))
            .child(self.year_menu(cx))
            .child(self.rating_menu(cx))
            .child(self.platforms_menu(cx));
        motion::fade_in("library.drawer", row, theme::DURATION_BASE)
    }

    /// Combien de filtres sont posés (la recherche n'en est pas un).
    fn posed(&self) -> usize {
        let state = &self.state;
        [
            !state.genre_ids.is_empty(),
            !state.platform_ids.is_empty(),
            state.year_from.is_some() || state.year_to.is_some(),
            state.rating_min.is_some(),
            self.options.show_favorite && state.is_favorite,
            self.options.show_status && state.status_filter.is_some(),
        ]
        .into_iter()
        .filter(|posed| *posed)
        .count()
    }

    pub(super) fn toolbar(&self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let segment = self.segment.clone().map(|slot| slot(window, cx));
        let actions = self.actions.clone().map(|slot| slot(window, cx));
        let filter = Chip::new("library.filter", t!("mue:library.filter"))
            .icon(Icon::Funnel)
            .count(self.posed())
            .on(self.drawer_open)
            .on_click(cx.listener(|bar, _: &ClickEvent, _, cx| {
                bar.drawer_open = !bar.drawer_open;
                bar.open_menu = None;
                cx.notify();
            }));
        let right = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.0))
            .child(self.search(cx))
            .child(filter)
            .children(actions);
        div()
            .children(bench::probe("library.toolbar"))
            .relative()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap(px(10.0))
                    .children(self.options.sorts_lead.then(|| self.sorts(cx)))
                    .children(segment)
                    .child(right),
            )
            .children(self.drawer_open.then(|| self.drawer(window, cx)))
            .children(self.active_pills(cx))
    }
}
