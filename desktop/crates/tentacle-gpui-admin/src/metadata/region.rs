//! La carte des plateformes (`RegionCard`, `CountryPicker`) : le pays choisi dans une liste (case du
//! drapeau, nom, code), la recherche, ce que TMDB y référence ; « Enregistrer », et « Rétablir » tant
//! que le choix diffère de l'enregistré.
use gpui::{
    Context, Div, Focusable, FontWeight, InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, px,
};
use tentacle_client::{AdminMetadataPage, admin_filter_countries};
use tentacle_gpui_kit::components::{Button, ButtonVariant, SearchField, dropdown};
use tentacle_gpui_kit::glass::{self, GlassSpec};
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::MetadataPage;
use crate::kit::{self, Tone};

/// La largeur de la liste : celle du déclencheur (`inset-x-0`), la carte faisant ~500 à 1 440.
const LIST_WIDTH: f32 = 500.0;

/// La case du drapeau (`CountryFlag` pendant le chargement : 24 × 16, rayon 3, `--fill-soft`).
fn flag_box() -> Div {
    div()
        .w(px(24.0))
        .h(px(16.0))
        .flex_none()
        .rounded(px(3.0))
        .bg(theme::palette().fill_soft)
}

impl MetadataPage {
    pub(super) fn region_card(&self, data: &AdminMetadataPage, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let saved = data.watch_region.clone();
        let draft = self.draft.clone().unwrap_or_else(|| saved.clone());
        let dirty = draft != saved;
        let option = data.countries.iter().find(|option| option.code == draft);
        let providers = option.and_then(|option| option.providers);
        let busy = self.busy == Some("region");
        let mut picker = div()
            .child(kit::field_label(t!("adminMetadata:regionLabel")))
            .child(self.picker(data, &draft, option.map(|option| option.name.clone()), cx));
        let small = |text: String| {
            div()
                .mt(px(8.0))
                .text_size(px(12.0))
                .line_height(px(16.0))
                .text_color(p.text_tertiary)
                .child(text)
        };
        if data.covered && providers.is_some_and(|count| count > 0) {
            let count = providers.unwrap_or(0);
            picker = picker.child(small(t!("adminMetadata:regionProviders", count = count)));
        }
        if !data.covered && !data.tmdb.configured {
            picker = picker.child(small(t!("adminMetadata:regionCoverageUnknown")));
        }
        let body = div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(picker)
            .when(data.covered && providers == Some(0), |body| {
                body.child(kit::notice(Tone::Warning, None, t!("adminMetadata:regionNotCovered")))
            })
            .children(self.preview_block(self.wanted_region(data).as_deref()))
            .when(self.region_failed, |body| {
                body.child(kit::notice(Tone::Error, None, t!("adminMetadata:saveFailed")))
            })
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        Button::new("region-save", t!("adminMetadata:save"))
                            .variant(ButtonVariant::Solid)
                            .disabled(!dirty || busy)
                            .on_click(cx.listener(|page, _, _, cx| page.save_region(cx))),
                    )
                    .when(dirty, |row| {
                        row.child(
                            Button::new("region-revert", t!("adminMetadata:regionRevert"))
                                .variant(ButtonVariant::Soft)
                                .disabled(busy)
                                .on_click(cx.listener(|page, _, _, cx| {
                                    page.draft = None;
                                    page.region_failed = false;
                                    cx.notify();
                                })),
                        )
                    }),
            );
        kit::scoped_section(
            t!("adminMetadata:regionTitle"),
            Some(t!("adminMetadata:regionDescription")),
            Vec::new(),
            body,
        )
    }

    fn picker(&self, data: &AdminMetadataPage, draft: &str, name: Option<String>, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let open = self.picker_open;
        let trigger = div()
            .id("region-picker")
            .h(px(40.0))
            .px(px(14.0))
            .flex()
            .items_center()
            .gap(px(12.0))
            .rounded(theme::RADIUS_MD)
            .bg(p.fill_subtle)
            .border_1()
            .border_color(p.border_subtle)
            .cursor_pointer()
            .hover(|style| style.bg(theme::palette().fill_soft))
            .child(flag_box())
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .truncate()
                    .text_size(px(14.0))
                    .text_color(p.text_primary)
                    .child(name.unwrap_or_else(|| draft.to_owned())),
            )
            .child(
                div()
                    .font_family(tentacle_gpui_kit::theme::FONT_MONO)
                    .text_size(px(12.0))
                    .text_color(p.text_tertiary)
                    .child(draft.to_owned()),
            )
            .child(icon(
                if open { Icon::CaretUp } else { Icon::CaretDown },
                px(16.0),
                p.text_tertiary,
            ))
            .on_click(cx.listener(|page, _, window, cx| {
                page.picker_open = !page.picker_open;
                if page.picker_open {
                    let handle = page.query.read(cx).focus_handle(cx);
                    window.focus(&handle, cx);
                }
                cx.notify();
            }));
        let query = self.query.read(cx).value().to_string();
        let filtered = admin_filter_countries(&data.countries, &query);
        let mut rows = div()
            .id("region-options")
            .max_h(px(288.0))
            .overflow_y_scroll()
            .py(px(4.0));
        for (index, option) in filtered.iter().enumerate() {
            let selected = option.code == draft;
            let code = option.code.clone();
            rows = rows.child(
                div()
                    .id(("region-option", index))
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .px(px(12.0))
                    .py(px(8.0))
                    .text_size(px(14.0))
                    .cursor_pointer()
                    .hover(|style| style.bg(theme::palette().fill_soft))
                    .when(selected, |row| {
                        row.font_weight(FontWeight::MEDIUM).text_color(p.text_primary)
                    })
                    .when(!selected, |row| row.text_color(p.text_secondary))
                    .child(flag_box())
                    .child(div().min_w_0().flex_1().truncate().child(option.name.clone()))
                    .children(option.providers.map(|count| {
                        div()
                            .text_size(px(12.0))
                            .text_color(p.text_quaternary)
                            .child(count.to_string())
                    }))
                    .child(
                        div()
                            .w(px(16.0))
                            .flex_none()
                            .flex()
                            .justify_center()
                            .when(selected, |mark| mark.child(icon(Icon::CheckBold, px(16.0), p.accent))),
                    )
                    .on_click(cx.listener(move |page, _, _, cx| {
                        page.draft = Some(code.clone());
                        page.picker_open = false;
                        page.region_failed = false;
                        cx.notify();
                    })),
            );
        }
        // Verre allumé : le verre des menus (`lg-menu lg-menu-list`, rayon 16) ; coupé, l'habit.
        let list = glass::surface("region-picker-glass", GlassSpec::surface().radius(16.0))
            .w(px(LIST_WIDTH))
            .overflow_hidden()
            .rounded(theme::RADIUS_XL)
            .bg(p.surface_dropdown)
            .shadow(theme::shadow_dropdown())
            .child(
                div()
                    .p(px(8.0))
                    .border_b_1()
                    .border_color(p.border_subtle)
                    .child(SearchField::new(&self.query)),
            )
            .child(rows)
            .when(filtered.is_empty(), |list| {
                list.child(
                    div()
                        .px(px(12.0))
                        .pt(px(16.0))
                        .pb(px(20.0))
                        .text_center()
                        .text_size(px(14.0))
                        .text_color(p.text_tertiary)
                        .child(t!("adminMetadata:regionNoMatch")),
                )
            })
            .when(data.covered, |list| {
                list.child(
                    div()
                        .border_t_1()
                        .border_color(p.border_subtle)
                        .px(px(12.0))
                        .py(px(8.0))
                        .text_size(px(12.0))
                        .text_color(p.text_tertiary)
                        .child(t!("adminMetadata:regionCoveredOnly")),
                )
            });
        dropdown(
            "region-picker-list",
            open,
            trigger,
            list,
            cx.listener(|page, _, _, cx| {
                page.picker_open = false;
                cx.notify();
            }),
        )
    }
}
