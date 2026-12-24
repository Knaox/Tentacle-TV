//! Ce que dessine « Personnaliser la colonne » : l'en-tête, les deux listes, le pied.
//!
//! Mesures : 460 de large, coins de 24, en-tête (titre `heading-2`, phrase 13 / 21 tertiaire), lignes de 44
//! tous les 50 (`bar_editor_lift.rs`), pied (« Réinitialiser » fantôme, « Terminé » plein, petits).
use gpui::{AnyElement, Context, Div, SharedString, Window, div, prelude::*, px};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, eyebrow, scroll_thumb};
use tentacle_gpui_kit::glass::{self, GlassSpec, GlassSurface};
use tentacle_gpui_kit::i18n;
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::paint::frost::Grade;
use tentacle_gpui_kit::theme::{self, TextScaleExt};

use crate::bar_editor::{CHROME, Editor, Entry, PAD};
use crate::bar_editor_lift::{CAP, ROW, height};
use crate::bar_editor_rows::row;

impl Editor {
    /// Les deux listes ; la ligne tenue par-dessus les autres.
    fn lists(&self, entries: &[Entry], cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let column = self.shuffle.column();
        let held = self.shuffle.held();
        let nav = self.column.clone();
        let cap = |label: &str, y: f32| {
            let label = eyebrow(i18n::tr(label)).px(px(4.0));
            div().absolute().top(px(y)).left_0().right_0().child(label)
        };
        let empty = |label: &str, y: f32| {
            let said = div().absolute().top(px(y)).left_0().right_0().h(px(ROW));
            said.flex()
                .items_center()
                .px(px(4.0))
                .text_size(px(13.0))
                .text_color(p.text_tertiary)
                .child(i18n::tr(label))
        };
        let below = self.shuffle.cap();
        let mut lines: Vec<(bool, AnyElement)> = Vec::new();
        for entry in entries {
            let Some(line) = self.shuffle.line(&entry.key) else {
                continue;
            };
            let is_held = held == Some(entry.key.as_str());
            lines.push((is_held, row(entry, line, column, is_held, &nav, cx)));
        }
        // La dernière dessinée est au-dessus.
        lines.sort_by_key(|(is_held, _)| *is_held);
        let nothing_in = column.is_empty();
        let nothing_out = entries.len() == column.len();
        div()
            .relative()
            .h(px(height(column.len(), entries.len() - column.len())))
            .child(cap("mue:column.inColumn", 0.0))
            .children(nothing_in.then(|| empty("mue:column.empty", CAP)))
            // La place qui attend la ligne tenue.
            .children(self.shuffle.waiting().map(|y| {
                div()
                    .absolute()
                    .top(px(y))
                    .left_0()
                    .right_0()
                    .h(px(ROW))
                    .rounded(theme::RADIUS_LG)
                    .border(px(1.5))
                    .border_dashed()
                    .border_color(p.accent)
                    .bg(p.accent_soft)
            }))
            .child(cap("mue:column.inOthers", below))
            .children(nothing_out.then(|| empty("mue:column.othersEmpty", below + CAP - 6.0)))
            .children(lines.into_iter().map(|(_, line)| line))
    }

    pub(crate) fn panel(&self, entries: &[Entry], window: &Window, cx: &mut Context<Self>) -> GlassSurface {
        let p = theme::palette();
        let room = f32::from(window.viewport_size().height) - CHROME - 2.0 * PAD;
        let head = div()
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
            );
        let body = div()
            .id("nav-editor-body")
            .max_h(px(room.max(200.0)))
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .px(px(16.0))
            .py(px(PAD))
            .child(self.lists(entries, cx));
        // Trente lignes : le pouce dit où l'on en est.
        let body = div().relative().child(body).children(scroll_thumb(&self.scroll));
        let button = |id: &'static str, label: &str, variant| {
            Button::new(SharedString::from(id), i18n::tr(label))
                .variant(variant)
                .size(ButtonSize::Small)
        };
        let (reset, done) = (self.column.clone(), self.column.clone());
        let foot = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .px(px(16.0))
            .py(px(12.0))
            .border_t_1()
            .border_color(p.border_subtle)
            .child(
                button("nav-editor-reset", "nav:resetBar", ButtonVariant::Ghost)
                    .icon(Icon::ArrowCounterClockwise)
                    .on_click(move |_, _, cx| {
                        reset.update(cx, |column, cx| column.reset(cx)).ok();
                    }),
            )
            .child(
                button("nav-editor-done", "nav:done", ButtonVariant::Solid).on_click(move |_, _, cx| {
                    done.update(cx, |column, cx| column.close_menu(cx)).ok();
                }),
            );
        // Verre allumé : le verre des menus larges ; coupé, l'habit.
        glass::surface("nav-editor-glass", GlassSpec::surface().radius(24.0))
            .w(px(460.0))
            .flex()
            .flex_col()
            .overflow_hidden()
            .plate(px(24.0), Grade::Deep)
            .shadow(theme::shadow_dropdown())
            .text_color(p.text_primary)
            .child(self.watch(cx))
            .child(head)
            .child(body)
            .child(foot)
    }
}
