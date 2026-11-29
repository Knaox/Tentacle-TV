//! Le panneau « Plus » de la barre du haut (`NavMorePanel.tsx`) : 620 de large, ancré sous son
//! onglet à 14, bord gauche aligné — les BIBLIOTHÈQUES en tuiles (le fond d'un de leurs titres,
//! leur nombre de titres, l'épingle), MES LISTES (Ma liste, Mes favoris, chacune son épingle), puis
//! « Jumeler la TV » et « Personnaliser la barre ».
//!
//! Mesures de la référence (`controles-etat-menu-plus.md`) : marge de 16, tuiles de 76 (56 au-delà
//! de neuf bibliothèques) en 1, 2 ou 3 colonnes à 8 d'écart, épingle de 28 à 6 du coin ; lignes de
//! 36, leur épingle de 32 à 4.
//!
//! Épingler passe par le MOTEUR (`NavBarIntent::NavBarPin`) : la barre se redessine telle qu'il la
//! rend. Ce que personne ne sait ouvrir ne paraît pas (`route::knows`, `bar::provided`).
use gpui::{
    App, ClickEvent, Div, SharedString, Stateful, WeakEntity, Window, div, linear_color_stop, linear_gradient,
    prelude::*, px,
};
use tentacle_client::{NavBarLibrary, NavBarView};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, IconButton, eyebrow};
use tentacle_gpui_kit::glass::{self, GlassSpec, GlassSurface};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::images::{ImageBox, Placeholder, image_id};
use tentacle_gpui_kit::theme::{self, hex, hex_alpha};
use tentacle_gpui_kit::{i18n, route};

use crate::more_rules::{COMPACT_ABOVE, library_columns, library_icon};
use crate::nav_places::place;
use crate::top_nav::TopNav;

pub(crate) type Click = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

pub(crate) fn go(nav: &WeakEntity<TopNav>, address: String) -> Click {
    let nav = nav.clone();
    Box::new(move |_, _, cx| {
        nav.update(cx, |nav, cx| nav.close_menu(cx)).ok();
        route::navigate(address.as_str(), cx);
    })
}

fn toggle_pin(nav: &WeakEntity<TopNav>, key: &str, pinned: bool) -> Click {
    let (nav, key) = (nav.clone(), key.to_owned());
    Box::new(move |_, _, cx| {
        nav.update(cx, |nav, cx| nav.pin(key.clone(), !pinned, cx)).ok();
    })
}

/// `SectionTitle` : l'intertitre d'une section (`ui-eyebrow mb-2 px-1`).
pub(crate) fn section_title(key: &str) -> Div {
    eyebrow(i18n::tr(key)).mb(px(8.0)).px(px(4.0))
}

/// `LibraryTile` : la tuile d'une bibliothèque et son épingle.
fn library_tile(library: &NavBarLibrary, compact: bool, nav: &WeakEntity<TopNav>, cx: &App) -> Div {
    let p = theme::palette();
    let id = SharedString::from(format!("nav-more-{}", library.key));
    let path = format!("/library/{}", library.id);
    let active = route::current(cx).path == path;
    let white = hex(0xFFFFFF);
    // Verre allumé (`lgMenu.css`, `.lg-menu.lg-more .lg-tile`) : rayon concentrique au panneau, 22 - 12.
    let radius = if glass::enabled() { px(10.0) } else { theme::RADIUS_LG };
    // Le voile qui porte le libellé : de 0,05 en haut à 0,88 en bas, 0,45 au milieu (GPUI n'a que
    // des dégradés à deux arrêts : deux moitiés).
    let ink = |alpha: f32| hex_alpha(0x0B0B0C, alpha);
    let half = |from: f32, to: f32| {
        div().flex_1().bg(linear_gradient(
            180.0,
            linear_color_stop(ink(from), 0.0),
            linear_color_stop(ink(to), 1.0),
        ))
    };
    let veil = div()
        .absolute()
        .inset_0()
        .flex()
        .flex_col()
        .child(half(0.05, 0.45))
        .child(half(0.45, 0.88))
        .group_hover(id.clone(), |style| style.opacity(0.8));
    let art = library.artwork_url.clone().map(|url| {
        div().absolute().inset_0().opacity(0.8).child(
            ImageBox::new(image_id(format!("nav-more-art-{}", library.key)), Some(url))
                .placeholder(Placeholder::None)
                .rounded(radius),
        )
    });
    let count = (library.count > 0).then(|| {
        div()
            .flex_none()
            .text_size(px(11.0))
            .line_height(px(16.5))
            .text_color(hex_alpha(0xFFFFFF, 0.8))
            .child(i18n::tr_with(
                "nav:libraryTitles",
                &[("count", library.count.to_string())],
            ))
    });
    let link = div()
        .id(id.clone())
        .relative()
        .child(place(id.clone()))
        .h(px(if compact { 56.0 } else { 76.0 }))
        .flex()
        .items_end()
        .gap(px(8.0))
        .overflow_hidden()
        .rounded(radius)
        .bg(p.surface_3)
        .p(px(12.0))
        .cursor_pointer()
        .when(active, |tile| tile.border_2().border_color(p.accent))
        .children(art)
        .child(veil)
        .child(icon(library_icon(library.collection_type.as_deref()), px(16.0), white))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(px(14.0))
                .line_height(px(20.0))
                .font_weight(theme::WEIGHT_SEMIBOLD)
                .text_color(white)
                .child(library.name.clone()),
        )
        .children(count)
        .on_click(go(nav, path));
    let pin = library.watchable.then(|| {
        let pin_id = SharedString::from(format!("{id}-pin"));
        let (glyph, tint) = if library.pinned {
            (Icon::PushPinFill, hex(0xE58CF0))
        } else {
            (Icon::PushPin, white)
        };
        div()
            .id(pin_id.clone())
            .absolute()
            .top(px(6.0))
            .right(px(6.0))
            .size(px(28.0))
            .child(place(pin_id))
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_PILL)
            .bg(ink(0.72))
            .cursor_pointer()
            .when(!library.pinned, |pin| {
                pin.opacity(0.0).group_hover(id.clone(), |style| style.opacity(1.0))
            })
            .child(icon(glyph, px(14.0), tint))
            .on_click(toggle_pin(nav, &library.key, library.pinned))
    });
    div().group(id.clone()).relative().child(link).children(pin)
}

/// `.ui-menu-item` en lien : une ligne de 36 (icône de 16, libellé).
pub(crate) fn menu_link(id: SharedString, glyph: Icon, label: String, active: bool) -> Stateful<Div> {
    let p = theme::palette();
    // Verre allumé (`lgMenu.css`, `.lg-menu.lg-more`) : pastille neutre au survol, page courante en
    // remplissage neutre (`--lgm-current`), rayon concentrique au panneau (22 - 12 = 10).
    let on_glass = glass::enabled();
    let (current_bg, hover_bg) = if on_glass {
        (glass::ink::row_current(), glass::ink::row_highlight())
    } else {
        (p.fill_soft, p.fill_soft)
    };
    let radius = if on_glass { px(10.0) } else { theme::RADIUS_MD };
    div()
        .id(id.clone())
        .relative()
        .child(place(id))
        .min_h(px(36.0))
        .flex()
        .items_center()
        .gap(px(10.0))
        .px(px(10.0))
        .py(px(6.0))
        .rounded(radius)
        .text_size(px(14.0))
        .line_height(px(21.0))
        .text_color(if active || on_glass {
            p.text_primary
        } else {
            p.text_secondary
        })
        .cursor_pointer()
        .when(active, |row| row.bg(current_bg).font_weight(theme::WEIGHT_SEMIBOLD))
        .hover(move |style| style.bg(hover_bg).text_color(p.text_primary))
        .child(icon(glyph, px(16.0), if active { p.accent } else { p.text_tertiary }))
        .child(div().truncate().child(label))
}

/// `PinnableRow` : une liste (Ma liste, Mes favoris) et son épingle.
fn list_row(key: &str, pinned: bool, nav: &WeakEntity<TopNav>, cx: &App) -> Option<Div> {
    let (label, path, regular, filled) = match key {
        "watchlist" => (
            "common:myList",
            "/watchlist",
            Icon::BookmarkSimple,
            Icon::BookmarkSimpleFill,
        ),
        "favorites" => ("nav:myFavorites", "/favorites", Icon::Heart, Icon::HeartFill),
        _ => return None,
    };
    let active = route::current(cx).path == path;
    let id = SharedString::from(format!("nav-more-{key}"));
    let link = menu_link(
        id.clone(),
        if active { filled } else { regular },
        i18n::tr(label),
        active,
    )
    .flex_1()
    .min_w_0()
    .on_click(go(nav, path.to_owned()));
    let pin = IconButton::new(
        SharedString::from(format!("{id}-pin")),
        if pinned { Icon::PushPinFill } else { Icon::PushPin },
    )
    .size(ButtonSize::Small)
    .on_click(toggle_pin(nav, key, pinned));
    Some(div().flex().items_center().gap(px(4.0)).child(link).child(pin))
}

/// Le panneau ouvert.
pub fn more_panel(view: &NavBarView, nav: &WeakEntity<TopNav>, cx: &App) -> GlassSurface {
    let p = theme::palette();
    let compact = view.libraries.len() > COMPACT_ABOVE;
    let libraries = (!view.libraries.is_empty()).then(|| {
        let tiles = view
            .libraries
            .iter()
            .map(|library| library_tile(library, compact, nav, cx));
        div().child(section_title("nav:libraries")).child(
            div()
                .grid()
                .grid_cols(library_columns(view.libraries.len()))
                .gap(px(8.0))
                .children(tiles),
        )
    });
    let rows: Vec<Div> = view
        .lists
        .iter()
        .filter_map(|list| list_row(&list.key, list.pinned, nav, cx))
        .collect();
    let lists = div()
        .when(libraries.is_some(), |section| {
            section
                .mt(px(16.0))
                .pt(px(16.0))
                .border_t_1()
                .border_color(p.border_subtle)
        })
        .child(section_title("nav:lists"))
        .children(rows);

    // Le pied : « Jumeler la TV » à gauche, « Personnaliser la barre » à droite.
    let pair = route::knows("/pair-device", cx).then(|| {
        let label = i18n::tr("nav:pairDevice");
        menu_link("nav-more-pair".into(), Icon::Devices, label, false).on_click(go(nav, "/pair-device".to_owned()))
    });
    // « Personnaliser la barre » : l'éditeur de la coquille, à la place de « Plus ».
    let customize = {
        let nav = nav.clone();
        Some(
            div().ml_auto().child(
                Button::new("nav-more-customize", i18n::tr("nav:customizeBar"))
                    .icon(Icon::SlidersHorizontal)
                    .variant(ButtonVariant::Soft)
                    .size(ButtonSize::Small)
                    .on_click(move |_, _, cx| {
                        nav.update(cx, |nav, cx| nav.toggle(crate::nav_menu::NavMenu::Editor, cx))
                            .ok();
                    }),
            ),
        )
    };
    let footer = (pair.is_some() || customize.is_some()).then(|| {
        div()
            .mt(px(12.0))
            .pt(px(12.0))
            .border_t_1()
            .border_color(p.border_subtle)
            .flex()
            .items_center()
            .gap(px(8.0))
            .children(pair)
            .children(customize)
    });

    // Une surface de VERRE du kit (CEF : `.lg-menu.lg-more`, rayon du verre 22 — `--lg-radius-lg`).
    glass::surface("nav.more-panel", GlassSpec::surface().radius(22.0))
        .w(px(620.0))
        .p(px(16.0))
        .rounded(theme::RADIUS_XL)
        .bg(p.surface_dropdown)
        .shadow(theme::shadow_dropdown())
        .text_color(p.text_primary)
        .children(libraries)
        .child(lists)
        .children(crate::more_pages::section(nav, cx))
        .children(footer)
}
