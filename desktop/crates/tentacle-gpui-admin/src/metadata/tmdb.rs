//! La carte TMDB (`TmdbKeyCard`, `TmdbSavedKey`, `TmdbKeyForm`) : la pastille d'état, la clé en
//! place (ses quatre derniers caractères, sa provenance), « Tester », « Remplacer », « Retirer » ;
//! sinon la saisie (masquée, l'œil pour la montrer), « Tester », « Enregistrer », l'indice de forme,
//! l'avis, et le lien vers themoviedb.org.
use gpui::{
    Context, Div, FontWeight, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, px,
};
use tentacle_client::AdminMetadataPage;
use tentacle_gpui_kit::components::{Button, ButtonVariant, Field};
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::{MetadataPage, notice_of};
use crate::kit::{self, Tone};

const TMDB_API_SETTINGS: &str = "https://www.themoviedb.org/settings/api";

impl MetadataPage {
    pub(super) fn tmdb_card(&self, data: &AdminMetadataPage, cx: &mut Context<Self>) -> Div {
        let tmdb = &data.tmdb;
        let from_env = tmdb.source.as_deref() == Some("env");
        // La pastille dit ce qu'on sait de plus récent : un test raté l'emporte sur « configurée ».
        let (tone, key) = if !tmdb.configured {
            (Tone::Warning, "statusMissing")
        } else if self.saved_notice.as_ref().is_some_and(|n| n.key == "testInvalidSaved") {
            (Tone::Error, "statusRejected")
        } else {
            (Tone::Success, "statusConfigured")
        };
        let mut body = div().flex().flex_col().gap(px(16.0));
        if tmdb.configured && !self.editing {
            body = body.child(self.saved_key(tmdb.last4.clone(), from_env, cx));
        }
        if let Some(notice) = &self.saved_notice {
            body = body.child(notice_of(notice));
        }
        if from_env {
            body = body.child(kit::notice(Tone::Info, None, t!("adminMetadata:keyEnvNote")));
        } else if !tmdb.configured || self.editing {
            body = body.child(self.key_form(tmdb.configured, cx));
        }
        if let Some(fanout) = &data.fanout {
            body = body.child(self.fanout_block(fanout));
        }
        kit::scoped_section(
            t!("adminMetadata:tmdbTitle"),
            Some(t!("adminMetadata:tmdbDescription")),
            vec![kit::pill(tone, t!(&format!("adminMetadata:{key}")), false).into_any_element()],
            body,
        )
    }

    fn saved_key(&self, last4: Option<String>, from_env: bool, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let source = if from_env { "keySourceEnv" } else { "keySourceDb" };
        let busy = self.busy == Some("remove");
        let mut buttons = div().flex().flex_wrap().gap(px(8.0)).child(
            Button::new("tmdb-test-saved", t!("adminMetadata:testSaved"))
                .variant(ButtonVariant::Soft)
                .disabled(self.busy == Some("testSaved") || busy)
                .on_click(cx.listener(|page, _, _, cx| page.test_saved(cx))),
        );
        if !from_env {
            buttons = buttons
                .child(
                    Button::new("tmdb-replace", t!("adminMetadata:replace"))
                        .variant(ButtonVariant::Soft)
                        .disabled(busy)
                        .on_click(cx.listener(|page, _, _, cx| page.start_replace(cx))),
                )
                .child(
                    Button::new("tmdb-remove", t!("adminMetadata:remove"))
                        .variant(ButtonVariant::Danger)
                        .disabled(busy)
                        .on_click(cx.listener(|page, _, _, cx| page.confirm_remove(cx))),
                );
        }
        // `rounded-tile bg-surface-2 p-4` : la clé à gauche, les boutons qui passent dessous s'il le faut.
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(px(16.0))
            .gap_y(px(12.0))
            .rounded(theme::RADIUS_XL)
            .bg(p.surface_2)
            .p(px(16.0))
            .child(
                div()
                    .min_w(px(224.0))
                    .flex_1()
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .child(icon(Icon::Key, px(18.0), p.text_tertiary))
                    .child(
                        div()
                            .min_w_0()
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .line_height(px(16.0))
                                    .text_color(p.text_tertiary)
                                    .child(format!(
                                        "{} · {}",
                                        t!("adminMetadata:keySaved"),
                                        t!(&format!("adminMetadata:{source}"))
                                    )),
                            )
                            .child(
                                div()
                                    .whitespace_nowrap()
                                    .font_family(tentacle_gpui_kit::theme::FONT_MONO)
                                    .text_size(px(14.0))
                                    .text_color(p.text_primary)
                                    .child(format!("•••• •••• {}", last4.unwrap_or_else(|| "••••".to_owned()))),
                            ),
                    ),
            )
            .child(buttons)
    }

    fn key_form(&self, replacing: bool, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let typed = !self.key.read(cx).value().trim().is_empty();
        let busy = matches!(self.busy, Some("test") | Some("save"));
        let eye = div()
            .id("tmdb-reveal")
            .size(px(32.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_PILL)
            .cursor_pointer()
            .hover(|style| style.bg(theme::palette().fill_subtle))
            .child(icon(
                if self.reveal { Icon::EyeSlash } else { Icon::Eye },
                px(17.0),
                p.text_secondary,
            ))
            .on_click(cx.listener(|page, _, window, cx| {
                page.reveal = !page.reveal;
                let masked = !page.reveal;
                page.key.update(cx, |state, cx| state.set_masked(masked, window, cx));
                cx.notify();
            }));
        let mut buttons = div()
            .flex()
            .flex_wrap()
            .gap(px(8.0))
            .child(
                Button::new("tmdb-test", t!("adminMetadata:test"))
                    .variant(ButtonVariant::Soft)
                    .disabled(!typed || busy)
                    .on_click(cx.listener(|page, _, _, cx| page.test_key(cx))),
            )
            .child(
                Button::new("tmdb-save", t!("adminMetadata:save"))
                    .variant(ButtonVariant::Solid)
                    .disabled(!typed || busy)
                    .on_click(cx.listener(|page, _, window, cx| page.save_key(window, cx))),
            );
        if replacing {
            buttons = buttons.child(
                Button::new("tmdb-cancel", t!("adminMetadata:cancel"))
                    .variant(ButtonVariant::Soft)
                    .disabled(self.busy == Some("save"))
                    .on_click(cx.listener(|page, _, _, cx| page.cancel_replace(cx))),
            );
        }
        let hint = self.hint.as_deref().map(|hint| {
            let v4 = hint == "v4-token";
            div()
                .text_size(px(12.0))
                .line_height(px(16.0))
                .text_color(if v4 { p.status_warning_fg } else { p.text_tertiary })
                .child(t!(if v4 {
                    "adminMetadata:keyHintV4"
                } else {
                    "adminMetadata:keyHintFormat"
                }))
        });
        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                div()
                    .child(kit::field_label(t!(if replacing {
                        "adminMetadata:keyNewLabel"
                    } else {
                        "adminMetadata:keyLabel"
                    })))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .relative()
                                    .min_w(px(256.0))
                                    .flex_1()
                                    .child(Field::new(&self.key).suffix(eye)),
                            )
                            .child(buttons),
                    ),
            )
            .children(hint)
            .when_some(self.form_notice.as_ref(), |form, notice| form.child(notice_of(notice)))
            .child(
                div().flex().child(
                    div()
                        .id("tmdb-get-key")
                        .flex()
                        .items_center()
                        .gap(px(4.0))
                        .text_size(px(14.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.accent)
                        .cursor_pointer()
                        .hover(|style| style.underline())
                        .child(t!("adminMetadata:tmdbGetKey"))
                        .child(icon(Icon::ArrowSquareOut, px(14.0), p.accent))
                        .on_click(|_, _, cx| cx.open_url(TMDB_API_SETTINGS)),
                ),
            )
    }
}
