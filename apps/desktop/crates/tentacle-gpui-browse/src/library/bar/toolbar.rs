//! La BARRE D'OUTILS d'une bibliothèque — `LibraryToolbarPanel` du web : la recherche, le nombre
//! de titres, le tri et son sens ; puis le visionnage (Tous / Non vus / En cours), les favoris et
//! les genres. Chaque geste part au moteur (`browse.apply`), qui rend l'état suivant.
use gpui::{ClickEvent, Context, Div, MouseButton, MouseDownEvent, SharedString, Stateful, div, prelude::*, px};
use tentacle_client::LibraryBrowseGesture;
use tentacle_gpui_kit::components::ThemedInput;
use tentacle_gpui_kit::glass::{self, GlassSpec, GlassSurface};
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, i18n, icon};

use super::{BrowseBar, OpenMenu};

/// Les pastilles du visionnage : le filtre posé, son libellé.
const STATUSES: [(Option<&str>, &str); 3] = [
    (None, "common:allFilter"),
    (Some("IsUnplayed"), "common:unwatched"),
    (Some("IsResumable"), "common:inProgress"),
];

/// Une puce de la barre (`.btn.btn-sm.btn-soft`) : 32 de haut, en pilule ; `on` : allumée.
pub fn chip(name: &'static str, on: bool) -> Stateful<Div> {
    let p = theme::palette();
    let (rest, hover, ink) = if on {
        (p.accent_soft, gpui::Rgba { a: 0.26, ..p.accent }, p.accent)
    } else {
        (p.fill_soft, p.fill_strong, p.text_primary)
    };
    div()
        .id(name)
        .relative()
        .children(bench::probe(name))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.0))
        .h(px(32.0))
        .px(px(13.0))
        .rounded(theme::RADIUS_PILL)
        .bg(rest)
        .hover(move |style| style.bg(hover))
        .text_size(px(13.0))
        .line_height(px(13.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .text_color(ink)
        .whitespace_nowrap()
        .cursor_pointer()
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
            bar.open_menu = if bar.open_menu == Some(which) {
                None
            } else {
                Some(which)
            };
            cx.notify();
        })
    }

    /// Le champ de recherche (`.field.field-pill`) : en pilule, sa loupe à gauche. Toute la pilule
    /// prend le clic : le champ seul n'a que la hauteur d'une ligne (23 sur 40), la loupe et les
    /// marges n'y menaient pas. Le curseur à l'encre du thème (`ThemedInput`), sinon noir sur sombre.
    fn search_field(&self) -> Div {
        let p = theme::palette();
        let search = self.search.clone();
        div()
            .flex_1()
            .max_w(px(448.0))
            .h(px(40.0))
            .flex()
            .items_center()
            .gap(px(8.0))
            .pl(px(14.0))
            .pr(px(4.0))
            .rounded(theme::RADIUS_PILL)
            .bg(p.surface_2)
            .border_1()
            .border_color(p.border_subtle)
            .text_size(px(14.0))
            .text_color(p.text_primary)
            .cursor_text()
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                search.update(cx, |search, cx| search.focus(window, cx));
                // Comme le champ lui-même : sans quoi la page (focalisable) reprend le focus.
                window.prevent_default();
            })
            .child(icon(Icon::MagnifyingGlass, px(16.0), p.text_tertiary))
            .child(div().flex_1().child(ThemedInput::new(&self.search)))
    }

    /// Le visionnage en pastilles (`SegmentedControl`) : celle qui est posée porte le marqueur.
    fn status_segment(&self, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let options = STATUSES.into_iter().map(|(value, key)| {
            let selected = !self.state.is_favorite && self.state.status_filter.as_deref() == value;
            let name = SharedString::from(format!("library.status.{}", value.unwrap_or("all")));
            let option = div()
                .id(name.clone())
                .relative()
                .children(bench::probe(name))
                .flex()
                .items_center()
                .min_h(px(32.0))
                .px(px(14.0))
                .rounded(theme::RADIUS_PILL)
                .text_size(px(13.0))
                .line_height(px(19.5))
                .font_weight(WEIGHT_SEMIBOLD)
                .whitespace_nowrap()
                .cursor_pointer()
                .on_click(self.gesture(
                    LibraryBrowseGesture::PickStatus {
                        value: value.map(str::to_owned),
                    },
                    cx,
                ))
                .child(i18n::tr(key));
            if selected {
                // `.lg-seg-marker` : `--surface-4`, reflet du haut, ombre courte.
                option.bg(p.surface_4).text_color(p.text_primary).shadow(vec![
                    gpui::BoxShadow {
                        color: theme::hex_alpha(0xFFFFFF, 0.07).into(),
                        offset: gpui::point(px(0.0), px(1.0)),
                        blur_radius: px(0.0),
                        spread_radius: px(0.0),
                        inset: true,
                    },
                    gpui::BoxShadow {
                        color: theme::hex_alpha(0x000000, 0.3).into(),
                        offset: gpui::point(px(0.0), px(2.0)),
                        blur_radius: px(6.0),
                        spread_radius: px(0.0),
                        inset: false,
                    },
                ])
            } else {
                option
                    .text_color(p.text_secondary)
                    .hover(|style| style.text_color(p.text_primary))
            }
        });
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(2.0))
            .p(px(3.0))
            .rounded(theme::RADIUS_PILL)
            .bg(p.surface_2)
            .children(options)
    }

    /// Le panneau entier (`.ui-panel` : `--surface-1`, reflet du haut, rayon 20, 16 de marge) ; en
    /// haut la recherche, le tri et les actions de l'hôte ; en bas son emplacement, le visionnage,
    /// les favoris, puis les menus.
    pub(super) fn toolbar(&self, window: &mut gpui::Window, cx: &mut Context<Self>) -> GlassSurface {
        let p = theme::palette();
        let favorites = self.options.show_favorite.then(|| {
            chip("library.favorites", self.state.is_favorite)
                .on_click(self.gesture(LibraryBrowseGesture::ToggleFavorite, cx))
                .child(icon(
                    if self.state.is_favorite {
                        Icon::HeartFill
                    } else {
                        Icon::Heart
                    },
                    px(14.0),
                    if self.state.is_favorite {
                        p.accent
                    } else {
                        p.text_primary
                    },
                ))
                .child(i18n::tr("common:favorites"))
        });
        let status = self.options.show_status.then(|| self.status_segment(cx));
        let segment = self.segment.clone().map(|slot| slot(window, cx));
        let actions = self.actions.clone().map(|slot| slot(window, cx));
        let leading = status.is_some() || favorites.is_some() || segment.is_some();
        // `lg-content lg-content-frosted` : une surface de verre (verre coupé : cet habit, au pixel près),
        // GIVRÉE : le ton du thème, jamais mesuré, ses encres faibles relevées (`verre`).
        glass::surface("library.toolbar", GlassSpec::surface().frosted())
            .relative()
            .children(bench::probe("library.toolbar"))
            .p(px(16.0))
            .rounded(px(20.0))
            .bg(p.surface_1)
            .shadow(theme::box_shadow(theme::shadows().shadow_edge))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0))
                    .child(self.search_field())
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .gap(px(8.0))
                            .child(self.sort_controls(cx))
                            .children(actions),
                    ),
            )
            .child(div().my(px(12.0)).h(px(1.0)).bg(p.border_subtle))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.0))
                    .children(segment)
                    .children(status)
                    .children(favorites)
                    .when(leading, |row| {
                        row.child(div().mx(px(2.0)).w(px(1.0)).h(px(20.0)).bg(p.border_subtle))
                    })
                    .child(self.genres_menu(cx))
                    .child(self.year_menu(cx))
                    .child(self.rating_menu(cx))
                    .child(self.platforms_menu(cx)),
            )
            .children(self.active_pills(cx))
    }
}
