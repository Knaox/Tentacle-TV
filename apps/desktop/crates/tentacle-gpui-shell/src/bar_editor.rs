//! « Personnaliser la colonne » (`NavBarEditorPanel.tsx`, `NavBarEditorRow.tsx`) : deux listes — ce qui
//! est DANS la colonne, dans son ordre (glisser par la poignée, ou ↑ ↓ ; retirer), et ce qui n'y est
//! pas, rangé sous « Autres » (l'ajouter), pages des extensions comprises. Aucun « Enregistrer » :
//! chaque geste passe au MOTEUR (`NavBarOrder`, `NavBarPin`, `NavBarReset` ; une page, à la zone qui
//! la fournit) et la vraie colonne, juste à côté, change aussitôt.
//!
//! Mesures : 460 de large, `rounded-tile` (16), en-tête `px-5 pt-4 pb-3` (titre `heading-2`, phrase
//! 13 / 1,625 tertiaire), lignes de 44 (`rounded-card` 12), pied `px-4 py-3` (« Réinitialiser »
//! fantôme, « Terminé » plein, petits). Écart : la ligne qu'on glisse ne grandit pas (`scale(1.02)`).
use gpui::{App, Div, Stateful, WeakEntity, div, prelude::*, px};
use tentacle_client::{NavBarIntent, NavBarView};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, eyebrow};
use tentacle_gpui_kit::glass::{self, GlassSpec, GlassSurface};
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::paint::frost::Grade;
use tentacle_gpui_kit::theme::{self, TextScaleExt};
use tentacle_gpui_kit::{bar, i18n};

use crate::bar_editor_rows::{page_row, pinned_row, shelf_row};
use crate::column::Column;
use crate::column::entries_of;

/// Ce que le panneau montre autour de sa liste, et sa marge dans la fenêtre.
const CHROME: f32 = 176.0;

/// Une destination, telle que l'éditeur la montre.
pub(crate) struct Entry {
    pub(crate) key: String,
    pub(crate) label: String,
    pub(crate) glyph: Icon,
    /// `kindLibrary`, `kindList`, `kindExtension` ; rien pour l'accueil et « Pour vous ».
    pub(crate) kind: Option<&'static str>,
}

fn entries(view: &NavBarView) -> Vec<Entry> {
    let empty = |key: &str| {
        view.libraries
            .iter()
            .any(|library| library.key == key && !library.watchable)
    };
    entries_of(view)
        .into_iter()
        // Une bibliothèque sans titre à lire ne s'épingle pas.
        .filter(|(key, _)| !empty(key))
        .map(|(key, entry)| Entry {
            kind: match key.as_str() {
                "home" | "recommendations" => None,
                "watchlist" | "favorites" => Some("nav:kindList"),
                _ => Some("nav:kindLibrary"),
            },
            key,
            label: entry.label.to_string(),
            glyph: entry.icon,
        })
        .collect()
}

/// Les pages des extensions que l'appareil peut ajouter ou retirer.
fn pages(in_bar: bool, cx: &App) -> Vec<Stateful<Div>> {
    let pages = bar::pages(cx).into_iter();
    pages
        .filter(|page| page.pinnable && page.in_bar == in_bar)
        .map(|page| page_row(&page))
        .collect()
}

/// Le panneau ouvert.
pub fn panel(view: &NavBarView, nav: &WeakEntity<Column>, window: &gpui::Window, cx: &App) -> GlassSurface {
    let p = theme::palette();
    let all = entries(view);
    let pinned: Vec<String> = view.bar.clone();
    let rows: Vec<Stateful<Div>> = pinned
        .iter()
        .filter_map(|key| all.iter().find(|entry| entry.key == *key))
        .map(|entry| pinned_row(entry, &pinned, nav))
        .chain(pages(true, cx))
        .collect();
    let shelf: Vec<Stateful<Div>> = all
        .iter()
        .filter(|entry| !pinned.contains(&entry.key))
        .map(|entry| shelf_row(entry, nav))
        .chain(pages(false, cx))
        .collect();
    let in_bar = if rows.is_empty() {
        div()
            .rounded(theme::RADIUS_LG)
            .bg(p.fill_subtle)
            .p(px(12.0))
            .text_size(px(13.0))
            .text_color(p.text_tertiary)
            .child(i18n::tr("mue:column.empty"))
    } else {
        div().flex().flex_col().gap(px(6.0)).children(rows)
    };
    // L'en-tête, le pied et 12 de part et d'autre : à la taille minimale de la fenêtre, tout tient.
    let body = (window.viewport_size().height - px(CHROME)).clamp(px(200.0), px(520.0));
    let (reset_nav, done_nav) = (nav.clone(), nav.clone());
    // Verre allumé : le verre des menus larges (`lg-menu lg-menu-wide`, rayon 22) ; coupé, l'habit.
    glass::surface("nav-editor-glass", GlassSpec::surface().radius(24.0))
        .w(px(460.0))
        .flex()
        .flex_col()
        .overflow_hidden()
        .plate(px(24.0), Grade::Deep)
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
                        .child(i18n::tr("mue:column.customize")),
                )
                .child(
                    div()
                        .mt(px(2.0))
                        .text_size(px(13.0))
                        .line_height(px(21.0))
                        .text_color(p.text_tertiary)
                        .child(i18n::tr("mue:column.customizeHint")),
                ),
        )
        .child(
            div()
                .id("nav-editor-body")
                .max_h(body)
                .overflow_y_scroll()
                .px(px(16.0))
                .py(px(12.0))
                .child(eyebrow(i18n::tr("mue:column.inColumn")).mb(px(8.0)).px(px(4.0)))
                .child(in_bar)
                .when(!shelf.is_empty(), |body| {
                    body.child(
                        div()
                            .mt(px(16.0))
                            .child(eyebrow(i18n::tr("mue:column.inOthers")).mb(px(8.0)).px(px(4.0)))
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
impl Column {
    /// Épingle ou retire une destination.
    pub fn pin(&mut self, key: String, pin: bool, cx: &mut gpui::Context<Self>) {
        self.ask_bar(move |core| NavBarIntent::NavBarPin { core, key, pin }, cx);
    }

    /// Range les épinglées dans cet ordre (« Personnaliser la barre »).
    pub fn reorder(&mut self, pinned: Vec<String>, cx: &mut gpui::Context<Self>) {
        self.ask_bar(move |core| NavBarIntent::NavBarOrder { core, pinned }, cx);
    }

    /// Rend la barre d'origine, Ma liste et Mes favoris compris.
    pub fn reset(&mut self, cx: &mut gpui::Context<Self>) {
        crate::column::restore_lists(cx);
        self.ask_bar(|core| NavBarIntent::NavBarReset { core }, cx);
    }
}
