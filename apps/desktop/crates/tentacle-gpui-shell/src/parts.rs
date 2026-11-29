//! Les pièces de la barre du haut (`components/nav/`), aux mesures relevées
//! dans le web (1440 × 900) et lues dans le code :
//! - groupe (`NavGroup`, `theme/chrome.css`) : pilule de 46, verre
//!   `rgba(19,19,21,.72)`, reflet haut de 1 px à 8 %, ombre
//!   `0 12px 30px -16px rgba(0,0,0,.9)`, assise `--surface-1` dont l'opacité
//!   suit le défilement ;
//! - onglet (`NavTab`) : 38 de haut, 14 de marge, 14/600, `--text-secondary`,
//!   survol `--fill-subtle` et texte primaire (160 ms). Verre natif allumé : le vrai verre.

use gpui::{AnimationExt, BoxShadow, Div, Hsla, Pixels, SharedString, Stateful, div, point, prelude::*, px};

use tentacle_gpui_kit::glass::{self, GlassSpec, GlassSurface};
use tentacle_gpui_kit::icons::{Icon, icon, logo};
use tentacle_gpui_kit::theme::{self, ThemeMode, hex_alpha};

pub const GROUP_HEIGHT: Pixels = px(46.0);
const TAB_HEIGHT: Pixels = px(38.0);

/// `--nav-capsule-bg` (`chrome.css`) : l'encre du panneau à 0,72 ; en clair, le papier du panneau.
fn capsule_bg() -> gpui::Rgba {
    match theme::mode() {
        ThemeMode::Dark => hex_alpha(0x131315, 0.72),
        ThemeMode::Light => gpui::Rgba {
            a: 0.72,
            ..theme::palette().surface_1
        },
    }
}

/// Un groupe de verre : `scrim` est l'opacité de l'assise (0 en haut de page). Une surface de
/// verre du kit : verre natif allumé, sa plaque, son reflet et son assise (l'HABIT) cèdent la
/// place au vrai verre ; sinon, le groupe d'avant au pixel près.
pub fn nav_group(id: &'static str, scrim: f32, content: Div) -> GlassSurface {
    let shadow = BoxShadow {
        color: Hsla::from(hex_alpha(0, 0.9)),
        offset: point(px(0.0), px(12.0)),
        blur_radius: px(30.0),
        spread_radius: px(-16.0),
        inset: false,
    };
    glass::surface(id, GlassSpec::bar())
        .relative()
        // Une capsule arrête le pointeur : cliquer entre deux onglets n'atteint pas la page dessous.
        .occlude()
        .h(GROUP_HEIGHT)
        .rounded(theme::RADIUS_PILL)
        .habit_child(
            div()
                .absolute()
                .inset_0()
                .rounded(theme::RADIUS_PILL)
                .bg(capsule_bg())
                .border_t_1()
                .border_color(hex_alpha(0xFFFFFF, 0.08))
                .shadow(vec![shadow]),
        )
        .when(scrim > 0.0, |d| {
            d.habit_child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(theme::RADIUS_PILL)
                    .bg(theme::palette().surface_1)
                    .opacity(scrim),
            )
        })
        .child(content.relative().h_full().flex().items_center())
}

/// La marque : logo de 32 et « Tentacle TV » (Bricolage 15, 700 / 600 tertiaire).
pub fn brand() -> Stateful<Div> {
    div()
        .id("nav-brand")
        .relative()
        .h(TAB_HEIGHT)
        .flex()
        .flex_none()
        .items_center()
        .gap_2()
        .pl_1()
        .pr_2()
        .rounded(theme::RADIUS_PILL)
        .cursor_pointer()
        .hover(|s| s.opacity(0.85))
        .child(logo(px(32.0)))
        .child(
            div()
                .flex()
                .font_family(theme::FONT_DISPLAY)
                .text_size(px(15.0))
                .line_height(px(22.5))
                .font_weight(theme::WEIGHT_BOLD)
                .text_color(theme::palette().text_primary)
                .child("Tentacle")
                .child(
                    div()
                        .font_weight(theme::WEIGHT_SEMIBOLD)
                        .text_color(glass::ink::on_bar(theme::palette().text_tertiary))
                        .child("\u{a0}TV"),
                ),
        )
}

/// Le trait entre la marque et les onglets (`mx-1 h-6 w-px bg-line-subtle`).
pub fn separator() -> Div {
    div()
        .mx_1()
        .h(px(24.0))
        .w(px(1.0))
        .flex_none()
        .bg(theme::palette().border_subtle)
}

/// Un onglet. `active` : texte primaire (la pastille glisse à part, `mod.rs`).
pub fn tab(id: SharedString, label: SharedString, active: bool) -> Stateful<Div> {
    tab_base(id, active).child(label)
}

pub(crate) fn tab_base(id: SharedString, active: bool) -> Stateful<Div> {
    div()
        .id(id)
        // Tab l'atteint, Entrée / Espace l'ouvrent ; l'anneau au focus clavier.
        .tab_index(0)
        .focus_visible(|style| style.shadow(tentacle_gpui_kit::focus::ring_shadow()))
        .relative()
        .h(TAB_HEIGHT)
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.0))
        .px(px(14.0))
        .rounded(theme::RADIUS_PILL)
        .text_size(px(14.0))
        .line_height(px(20.0))
        .font_weight(theme::WEIGHT_SEMIBOLD)
        .cursor_pointer()
        .text_color(if active {
            theme::palette().text_primary
        } else {
            glass::ink::on_bar(theme::palette().text_secondary)
        })
        .when(!active, |d| {
            d.hover(|s| {
                s.bg(theme::palette().fill_subtle)
                    .text_color(theme::palette().text_primary)
            })
        })
}

/// « Plus » : grille 17 (tertiaire), libellé, chevron 14 (`NavTabs.tsx`). `sheltered` : l'onglet actif
/// qu'il abrite (`overflowActive`) — il prend son icône, pleine et à l'accent (`TabIcon`), et son nom.
pub fn more_tab(open: bool, sheltered: Option<(Icon, SharedString)>) -> Stateful<Div> {
    let active = sheltered.is_some();
    let (glyph, ink, label) = match sheltered {
        Some((glyph, label)) => (glyph, theme::palette().accent, label),
        None => (
            Icon::SquaresFour,
            glass::ink::on_bar(theme::palette().text_tertiary),
            tentacle_gpui_kit::i18n::tr("nav:more").into(),
        ),
    };
    tab_base("nav-more".into(), active)
        .when(active && !glass::enabled(), |tab| tab.bg(theme::palette().fill_medium))
        .when(active && glass::enabled(), |tab| {
            tab.bg(glass::ink::selected_fill())
                .shadow(vec![glass::ink::selected_shadow()])
        })
        // Ouvert (`aria-expanded`) : l'habit du survol tient.
        .when(open, |tab| {
            tab.bg(theme::palette().fill_subtle)
                .text_color(theme::palette().text_primary)
        })
        .child(icon(glyph, px(17.0), ink))
        .child(label)
        .child(more_caret(open))
}

thread_local! {
    /// (le menu était ouvert au dernier dessin, nombre de fermetures) : le retour du chevron se joue
    /// une fois par fermeture, jamais au premier dessin de l'app.
    static CARET: std::cell::Cell<(bool, u32)> = const { std::cell::Cell::new((false, 0)) };
}

/// Le chevron de « Plus » se RETOURNE à l'ouverture et REVIENT à la fermeture (`rotate-180`,
/// `transition-transform duration-menu-in ease-out` : dans les deux sens).
fn more_caret(open: bool) -> gpui::AnyElement {
    let caret = icon(
        Icon::CaretDown,
        px(14.0),
        glass::ink::on_bar(theme::palette().text_secondary),
    );
    let (was_open, closes) = CARET.get();
    let closes = if was_open && !open { closes + 1 } else { closes };
    CARET.set((open, closes));
    let turn = |from: f32, to: f32| {
        move |caret: gpui::Svg, t: f32| {
            caret.with_transformation(gpui::Transformation::rotate(gpui::radians(
                std::f32::consts::PI * (from + (to - from) * t),
            )))
        }
    };
    let animation = gpui::Animation::new(theme::DURATION_MENU_IN).with_easing(theme::ease_out_css());
    match (open, closes) {
        (true, _) => caret
            .with_animation("nav-more-caret", animation, turn(0.0, 1.0))
            .into_any_element(),
        (false, 0) => caret.into_any_element(),
        (false, n) => caret
            .with_animation(
                gpui::ElementId::NamedInteger("nav-more-caret-back".into(), n as u64),
                animation,
                turn(1.0, 0.0),
            )
            .into_any_element(),
    }
}

/// Le contenu du champ de recherche (`SearchLauncher variant="field"`, une capsule de 280 de large).
pub fn search_content() -> Div {
    let kbd = div()
        .flex_none()
        .px(px(6.0))
        .h(px(19.0))
        .flex()
        .items_center()
        .rounded(px(5.0))
        .bg(theme::palette().fill_soft)
        .text_size(px(11.0))
        .font_weight(theme::WEIGHT_SEMIBOLD)
        .text_color(glass::ink::on_bar(theme::palette().text_secondary))
        .child(tentacle_gpui_kit::keys::search_shortcut());
    div()
        .w_full()
        .pl(px(14.0))
        .pr(px(8.0))
        .gap(px(10.0))
        .rounded(theme::RADIUS_PILL)
        .cursor_pointer()
        .text_size(px(14.0))
        .line_height(px(20.0))
        .text_color(glass::ink::on_bar(theme::palette().text_secondary))
        .child(icon(
            Icon::MagnifyingGlass,
            px(16.0),
            glass::ink::on_bar(theme::palette().text_secondary),
        ))
        .child(
            div()
                .flex_1()
                .truncate()
                .child(tentacle_gpui_kit::i18n::tr("search:launcher")),
        )
        .child(kbd)
}

/// Un bouton d'icône de 40 (Watch Together, notifications).
pub fn icon_button(id: &'static str, which: Icon, color: gpui::Rgba) -> Stateful<Div> {
    icon_button_sized(id, which, color, 20.0)
}

/// Le même, avec un glyphe d'une autre taille (le bouton des transferts : 16 pendant un lot).
pub fn icon_button_sized(id: &'static str, which: Icon, color: gpui::Rgba, glyph: f32) -> Stateful<Div> {
    div()
        .id(id)
        .tab_index(0)
        .focus_visible(|style| style.shadow(tentacle_gpui_kit::focus::ring_shadow()))
        .relative()
        .size(px(40.0))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .cursor_pointer()
        .hover(|s| s.bg(theme::palette().fill_subtle))
        .child(icon(which, px(glyph), color))
}

/// La pastille de compte sur la cloche (`NotificationBell.tsx`) : 18 de haut au moins, en haut à
/// droite, `--accent` plein, 10/700, « 9+ » au-delà de neuf.
pub fn badge(count: usize) -> Div {
    let label = if count > 9 { "9+".to_owned() } else { count.to_string() };
    div()
        .absolute()
        .top_0()
        .right_0()
        .h(px(18.0))
        .min_w(px(18.0))
        .px(px(4.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .bg(theme::palette().accent)
        .text_size(px(10.0))
        .line_height(px(10.0))
        .font_weight(theme::WEIGHT_BOLD)
        .text_color(theme::palette().on_accent)
        .child(label)
}
