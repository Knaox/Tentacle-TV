//! Le guide « Bandes-annonces » (`/help/trailers`, `TrailerGuide.tsx`, `components/help/`) : une
//! colonne de lecture (768, 32 de marge), l'en-tête (surtitre, titre, chapeau, sommaire), « Pour
//! tous » (blocs, sources en deux panneaux, notes), puis « Pour l'administrateur » (étapes
//! numérotées, exemple, liens). La STRUCTURE vient du moteur (`discovery/trailerGuide`, liens
//! résolus pour ce compte), les mots de l'espace `trailerHelp`.
use gpui::{
    AnyElement, Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, prelude::*, px,
};
use serde_json::Value;
use tentacle_client::{DiscoveryAnswer, DiscoveryIntent, DiscoveryRecoAnswer, DiscoveryRecoIntent, GuideContext};
use tentacle_gpui_kit::components::{Button, ButtonVariant, back_button, eyebrow, panel};
use tentacle_gpui_kit::engine::{Loadable, Refused, Resource};
use tentacle_gpui_kit::{Icon, i18n, icon, route, session, theme};

use super::frame;
use crate::text::{tracked_line, tracked_title};

fn tr(key: &str) -> String {
    i18n::tr(&format!("trailerHelp:{key}"))
}

fn key_of(value: &Value, field: &str) -> String {
    value[field].as_str().map(tr).unwrap_or_default()
}

/// `GUIDE_PARAGRAPH` : 15 / 1,625, secondaire, 8 au-dessus.
fn paragraph(text: String) -> gpui::Div {
    div()
        .mt(px(8.0))
        .text_size(px(15.0))
        .line_height(px(24.375))
        .text_color(theme::palette().text_secondary)
        .child(text)
}

fn glyph(name: &str) -> Icon {
    match name {
        "file" => Icon::FileVideo,
        "globe" => Icon::Globe,
        "film" => Icon::FilmStrip,
        "smartphone" => Icon::DeviceMobile,
        _ => Icon::Television,
    }
}

pub struct GuidePage {
    guide: Resource<Value>,
    /// « Sur ce serveur » (`/api/trailers/readiness`, décrit par le moteur).
    readiness: Resource<Option<tentacle_client::TrailerReadinessSummary>>,
}

impl GuidePage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let is_admin = session::view(cx).is_some_and(|view| view.is_admin);
        let guide = Resource::load(
            cx,
            |page: &mut Self| &mut page.guide,
            move |client| async move {
                let context = GuideContext {
                    is_admin,
                    jellyfin_url: None,
                    admin_origin: Some("app".to_owned()),
                };
                let intent = DiscoveryIntent::Reco(DiscoveryRecoIntent::TrailerGuide { context });
                match client.ask(intent).await? {
                    DiscoveryAnswer::Reco(DiscoveryRecoAnswer::TrailerGuide(guide)) => Ok(guide),
                    _ => Err(Refused::internal()),
                }
            },
        );
        let readiness = Resource::load(cx, |page: &mut Self| &mut page.readiness, super::guide_status::read);
        Self { guide, readiness }
    }

    fn header(&self, guide: &Value, window: &mut Window) -> gpui::Div {
        let p = theme::palette();
        let parts = guide["parts"].as_array().cloned().unwrap_or_default();
        let back = back_button("guide.back", false).on_click(|_, _, cx| {
            if !route::back(cx) {
                route::replace("/", cx);
            }
        });
        div()
            .flex()
            .items_start()
            .gap(px(12.0))
            .child(div().ml(px(-4.0)).child(back))
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .child(eyebrow(tr("helpGuidesTitle")))
                    .child(div().mt(px(8.0)).child(tracked_title(
                        tr("title"),
                        theme::DISPLAY_2,
                        p.text_primary,
                        px(680.0),
                        window,
                    )))
                    .child(
                        div()
                            .mt(px(12.0))
                            .max_w(px(624.0))
                            .text_size(px(16.0))
                            .line_height(px(26.0))
                            .text_color(p.text_secondary)
                            .child(tr("lead")),
                    )
                    .child(
                        div()
                            .mt(px(24.0))
                            .flex()
                            .flex_wrap()
                            .gap(px(8.0))
                            .children(parts.iter().map(|part| {
                                let name = part["part"].as_str().unwrap_or("everyone").to_owned();
                                let label = if name == "admin" {
                                    tr("partAdmin")
                                } else {
                                    tr("partEveryone")
                                };
                                Button::new(SharedString::from(format!("guide-part-{name}")), label)
                                    .variant(ButtonVariant::Soft)
                            })),
                    ),
            )
    }

    fn everyone(&self, guide: &Value, window: &mut Window) -> gpui::Div {
        let p = theme::palette();
        let block = |title: String, body: AnyElement, window: &mut Window| {
            div()
                .child(tracked_line(title, theme::HEADING_3, p.text_primary, window))
                .child(body)
        };
        let sources = div().mt(px(12.0)).grid().grid_cols(2).gap(px(12.0)).children(
            guide["sources"]
                .as_array()
                .cloned()
                .unwrap_or_default()
                .iter()
                .map(|source| {
                    panel()
                        .p(px(16.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(12.0))
                                .child(
                                    div()
                                        .size(px(36.0))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .rounded(theme::RADIUS_LG)
                                        .bg(p.surface_2)
                                        .child(icon(
                                            glyph(source["icon"].as_str().unwrap_or("")),
                                            px(18.0),
                                            p.text_secondary,
                                        )),
                                )
                                .child(
                                    div()
                                        .text_size(px(15.0))
                                        .font_weight(theme::WEIGHT_SEMIBOLD)
                                        .text_color(p.text_primary)
                                        .child(key_of(source, "titleKey")),
                                ),
                        )
                        .child(
                            div()
                                .mt(px(10.0))
                                .text_size(px(14.0))
                                .line_height(px(22.75))
                                .text_color(p.text_secondary)
                                .child(key_of(source, "bodyKey")),
                        )
                }),
        );
        let notes = div().mt(px(12.0)).flex().flex_col().gap(px(12.0)).children(
            guide["notes"]
                .as_array()
                .cloned()
                .unwrap_or_default()
                .iter()
                .map(|note| {
                    div()
                        .flex()
                        .gap(px(12.0))
                        .text_size(px(15.0))
                        .line_height(px(24.375))
                        .text_color(p.text_secondary)
                        .child(div().mt(px(3.0)).child(icon(
                            glyph(note["icon"].as_str().unwrap_or("")),
                            px(18.0),
                            p.text_tertiary,
                        )))
                        .child(key_of(note, "key"))
                }),
        );
        div()
            .child(tracked_line(
                tr("partEveryone"),
                theme::HEADING_1,
                p.text_primary,
                window,
            ))
            .child(
                div()
                    .mt(px(24.0))
                    .flex()
                    .flex_col()
                    .gap(px(36.0))
                    .child(block(
                        tr("notYouTitle"),
                        paragraph(tr("notYouBody")).into_any_element(),
                        window,
                    ))
                    .child(block(tr("sourcesTitle"), sources.into_any_element(), window))
                    .child(block(
                        tr("whatToDoTitle"),
                        paragraph(tr("whatToDoBody")).into_any_element(),
                        window,
                    ))
                    .child(block(tr("notesTitle"), notes.into_any_element(), window)),
            )
    }
}

impl Render for GuidePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let guide = match self.guide.state() {
            Loadable::Ready(guide) => guide.clone(),
            _ => Value::Null,
        };
        let body = div()
            .w_full()
            .max_w(px(768.0))
            .mx_auto()
            .px(px(32.0))
            .pt(theme::TOPNAV_HEIGHT + px(24.0))
            .pb(px(96.0))
            .when(!guide.is_null(), |body| {
                let status = match self.readiness.state() {
                    Loadable::Ready(Some(summary)) => Some(super::guide_status::status(summary)),
                    _ => None,
                };
                body.child(self.header(&guide, window)).children(status).child(
                    div()
                        .mt(px(40.0))
                        .flex()
                        .flex_col()
                        .gap(px(64.0))
                        .child(self.everyone(&guide, window))
                        .child(super::guide_steps::admin(&guide, window)),
                )
            });
        frame("guide-page", body, cx)
    }
}
