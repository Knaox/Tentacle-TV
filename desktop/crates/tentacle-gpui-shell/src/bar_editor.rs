//! « Personnaliser la barre » (`NavBarEditorPanel.tsx`, `NavBarEditorRow.tsx`) : deux listes — ce qui
//! est DANS la barre, dans son ordre (glisser par la poignée, ou ↑ ↓ ; retirer), et ce qui n'y est
//! pas, qui reste dans « Plus » (l'épingler). Aucun « Enregistrer » : chaque geste passe au MOTEUR
//! (`NavBarOrder`, `NavBarPin`, `NavBarReset`) et la vraie barre, juste au-dessus, change aussitôt.
//!
//! Mesures : 460 de large, `rounded-tile` (16), en-tête `px-5 pt-4 pb-3` (titre `heading-2`, phrase
//! 13 / 1,625 tertiaire), lignes de 44 (`rounded-card` 12), pied `px-4 py-3` (« Réinitialiser »
//! fantôme, « Terminé » plein, petits). Écart : la ligne qu'on glisse ne grandit pas (`scale(1.02)`).
use gpui::{App, Div, Stateful, WeakEntity, div, prelude::*, px};
use tentacle_client::{NavBarIntent, NavBarView};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, eyebrow};
use tentacle_gpui_kit::glass::{self, GlassSpec, GlassSurface};
use tentacle_gpui_kit::i18n;
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::theme::{self, TextScaleExt};

use crate::bar_editor_rows::{pinned_row, shelf_row};
use crate::more_rules::library_icon;
use crate::top_nav::TopNav;

/// Une destination de la barre, telle que l'éditeur la montre.
pub(crate) struct Entry {
    pub(crate) key: String,
    pub(crate) label: String,
    pub(crate) glyph: Icon,
    /// `kindLibrary`, `kindList` ; rien pour l'accueil et « Pour vous ».
    pub(crate) kind: Option<&'static str>,
}

fn entries(view: &NavBarView) -> Vec<Entry> {
    let core = [
        ("home", "nav:home", Icon::House),
        ("recommendations", "nav:forYou", Icon::Sparkle),
    ];
    let lists = [
        ("watchlist", "common:myList", Icon::BookmarkSimple),
        ("favorites", "nav:myFavorites", Icon::Heart),
    ];
    let named = |(key, label, glyph): (&str, &str, Icon), kind| Entry {
        key: key.to_owned(),
        label: i18n::tr(label),
        glyph,
        kind,
    };
    core.into_iter()
        .map(|entry| named(entry, None))
        .chain(lists.into_iter().map(|entry| named(entry, Some("nav:kindList"))))
        .chain(
            view.libraries
                .iter()
                .filter(|library| library.watchable)
                .map(|library| Entry {
                    key: library.key.clone(),
                    label: library.name.clone(),
                    glyph: library_icon(library.collection_type.as_deref()),
                    kind: Some("nav:kindLibrary"),
                }),
        )
        .collect()
}

/// Le panneau ouvert (sous « Plus »).
pub fn panel(view: &NavBarView, nav: &WeakEntity<TopNav>, _cx: &App) -> GlassSurface {
    let p = theme::palette();
    let all = entries(view);
    let pinned: Vec<String> = view.bar.clone();
    let rows: Vec<Stateful<Div>> = pinned
        .iter()
        .filter_map(|key| all.iter().find(|entry| entry.key == *key))
        .map(|entry| pinned_row(entry, &pinned, nav))
        .collect();
    let shelf: Vec<Stateful<Div>> = all
        .iter()
        .filter(|entry| !pinned.contains(&entry.key))
        .map(|entry| shelf_row(entry, nav))
        .collect();
    let in_bar = if rows.is_empty() {
        div()
            .rounded(theme::RADIUS_LG)
            .bg(p.fill_subtle)
            .p(px(12.0))
            .text_size(px(13.0))
            .text_color(p.text_tertiary)
            .child(i18n::tr("nav:barEmpty"))
    } else {
        div().flex().flex_col().gap(px(6.0)).children(rows)
    };
    let (reset_nav, done_nav) = (nav.clone(), nav.clone());
    // Verre allumé : le verre des menus larges (`lg-menu lg-menu-wide`, rayon 22) ; coupé, l'habit.
    glass::surface("nav-editor-glass", GlassSpec::surface().radius(22.0))
        .w(px(460.0))
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded(theme::RADIUS_XL)
        .bg(p.surface_dropdown)
        .shadow(theme::shadow_dropdown())
        .text_color(p.text_primary)
        .child(
            div()
                .px(px(20.0))
                .pt(px(16.0))
                .pb(px(12.0))
                .border_b_1()
                .border_color(p.border_subtle)
                .child(
                    div()
                        .text_scale(theme::HEADING_2)
                        .text_color(p.text_primary)
                        .child(i18n::tr("nav:customizeBar")),
                )
                .child(
                    div()
                        .mt(px(2.0))
                        .text_size(px(13.0))
                        .line_height(px(21.0))
                        .text_color(p.text_tertiary)
                        .child(i18n::tr("nav:customizeBarHint")),
                ),
        )
        .child(
            div()
                .id("nav-editor-body")
                .max_h(px(520.0))
                .overflow_y_scroll()
                .px(px(16.0))
                .py(px(12.0))
                .child(eyebrow(i18n::tr("nav:inTheBar")).mb(px(8.0)).px(px(4.0)))
                .child(in_bar)
                .when(!shelf.is_empty(), |body| {
                    body.child(
                        div()
                            .mt(px(16.0))
                            .child(eyebrow(i18n::tr("nav:inMore")).mb(px(8.0)).px(px(4.0)))
                            .child(div().flex().flex_col().gap(px(2.0)).children(shelf)),
                    )
                }),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .px(px(16.0))
                .py(px(12.0))
                .border_t_1()
                .border_color(p.border_subtle)
                .child(
                    Button::new("nav-editor-reset", i18n::tr("nav:resetBar"))
                        .icon(Icon::ArrowCounterClockwise)
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Small)
                        .on_click(move |_, _, cx| {
                            reset_nav.update(cx, |nav, cx| nav.reset(cx)).ok();
                        }),
                )
                .child(
                    Button::new("nav-editor-done", i18n::tr("nav:done"))
                        .variant(ButtonVariant::Solid)
                        .size(ButtonSize::Small)
                        .on_click(move |_, _, cx| {
                            done_nav
                                .update(cx, |nav, cx| {
                                    nav.close_menu(cx);
                                })
                                .ok();
                        }),
                ),
        )
}

/// Les gestes de l'éditeur : chacun passe au MOTEUR, qui rend la barre telle qu'elle devient.
impl TopNav {
    /// Épingle ou retire une destination.
    pub fn pin(&mut self, key: String, pin: bool, cx: &mut gpui::Context<Self>) {
        self.ask_bar(move |core| NavBarIntent::NavBarPin { core, key, pin }, cx);
    }

    /// Range les épinglées dans cet ordre (« Personnaliser la barre »).
    pub fn reorder(&mut self, pinned: Vec<String>, cx: &mut gpui::Context<Self>) {
        self.ask_bar(move |core| NavBarIntent::NavBarOrder { core, pinned }, cx);
    }

    /// Rend la barre d'origine.
    pub fn reset(&mut self, cx: &mut gpui::Context<Self>) {
        self.ask_bar(|core| NavBarIntent::NavBarReset { core }, cx);
    }
}
