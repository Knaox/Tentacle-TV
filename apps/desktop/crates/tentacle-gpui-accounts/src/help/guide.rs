//! L'aide aux bandes-annonces (`/help/trailers`) : trois vérifications tout de suite (`guide_checks`),
//! puis le guide entier — « Pour tous » (d'où elles viennent, que faire), « Pour l'administrateur »
//! (étapes numérotées, `guide_steps`). La STRUCTURE vient du moteur (`discovery/trailerGuide`, liens
//! résolus pour ce compte), les mots de l'espace `trailerHelp`.
use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, Context, IntoElement, ParentElement, Pixels, Render, ScrollHandle, Styled, Window, canvas, div, point,
    prelude::*, px,
};
use serde_json::Value;
use tentacle_client::{
    DiscoveryAnswer, DiscoveryIntent, DiscoveryRecoAnswer, DiscoveryRecoIntent, GuideContext, TrailerReadinessSummary,
    WhatsNewScenePoster,
};
use tentacle_gpui_kit::components::{TitleSize, Tone, panel, title};
use tentacle_gpui_kit::engine::{Refused, Resource};
use tentacle_gpui_kit::{Icon, comeback, i18n, icon, page, route, session, t, theme};

use super::guide_checks::{Check, body_of, checks, go, state_of};
use super::guide_status::{self, few};
use super::{heading, prose, room};

fn tr(key: &str) -> String {
    i18n::tr(&format!("trailerHelp:{key}"))
}

fn key_of(value: &Value, field: &str) -> String {
    value[field].as_str().map(tr).unwrap_or_default()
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

/// Un intertitre du guide (« D'où elles viennent »), et ce qu'il range.
fn block(words: String, body: impl IntoElement) -> gpui::Div {
    let p = theme::palette();
    div()
        .mt(px(28.0))
        .child(
            div()
                .mb(px(8.0))
                .text_size(px(16.0))
                .line_height(px(22.0))
                .font_weight(theme::WEIGHT_650)
                .text_color(p.text_primary)
                .child(words),
        )
        .child(body)
}

pub struct GuidePage {
    guide: Resource<Value>,
    readiness: Resource<Option<TrailerReadinessSummary>>,
    /// De vrais titres : « Voir une fiche » en ouvre un.
    titles: Resource<Vec<WhatsNewScenePoster>>,
    scroll: ScrollHandle,
    /// Le haut de la partie « Pour l'administrateur », relevé à sa peinture.
    steps_top: Rc<Cell<Pixels>>,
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
        let titles = Resource::load(cx, |page: &mut Self| &mut page.titles, crate::settings::read_showcase);
        Self {
            guide,
            readiness,
            titles,
            scroll: page::scroll(cx),
            steps_top: Rc::default(),
        }
    }

    fn three(&self, width: Pixels, cx: &mut Context<Self>) -> gpui::Div {
        let summary = self.readiness.get().and_then(Option::as_ref);
        let on = crate::settings::previews_on(cx);
        let hover = Check {
            id: "hover",
            title: t!("mueSettings:trailers.hoverTitle"),
            body: t!("mueSettings:trailers.hoverBody"),
            state: if on {
                (Tone::Success, t!("mueSettings:trailers.hoverOn"))
            } else {
                (Tone::Warning, t!("mueSettings:trailers.hoverOff"))
            },
            button: Some(go("guide.hover", t!("mueSettings:trailers.hoverGo"), |_, cx| {
                route::navigate("/settings/personalization", cx)
            })),
        };
        let verdict = guide_status::titles(summary);
        let percent = summary.and_then(few).unwrap_or_default();
        let sample = self
            .titles
            .get()
            .and_then(|titles| titles.first())
            .map(|title| title.id.clone());
        let title = Check {
            id: "title",
            title: t!("mueSettings:trailers.titleTitle"),
            body: body_of(&verdict, t!("mueSettings:trailers.titleBody")),
            state: state_of(
                &verdict,
                t!("mueSettings:trailers.titleOk"),
                t!("mueSettings:trailers.titleFew", percent = percent),
            ),
            button: sample.map(|id| {
                go("guide.title", t!("mueSettings:trailers.titleGo"), move |_, cx| {
                    route::navigate(format!("/media/{id}"), cx)
                })
            }),
        };
        let verdict = guide_status::server(summary);
        let (scroll, top) = (self.scroll.clone(), self.steps_top.clone());
        let server = Check {
            id: "server",
            title: t!("mueSettings:trailers.serverTitle"),
            body: body_of(&verdict, t!("mueSettings:trailers.serverBody")),
            state: state_of(
                &verdict,
                t!("mueSettings:trailers.serverOk"),
                t!("mueSettings:trailers.serverBad"),
            ),
            // Les étapes de l'administrateur sont plus bas dans la page.
            button: Some(go(
                "guide.server",
                t!("mueSettings:trailers.serverGo"),
                move |window, _| {
                    let offset = scroll.offset();
                    scroll.set_offset(point(offset.x, offset.y - top.get() + page::TOP));
                    window.refresh();
                },
            )),
        };
        checks([hover, title, server], width)
    }

    fn everyone(guide: &Value, width: Pixels) -> gpui::Div {
        let p = theme::palette();
        let list = |field: &str| guide[field].as_array().cloned().unwrap_or_default();
        let sources = div()
            .grid()
            .grid_cols(2)
            .gap(px(14.0))
            .children(list("sources").iter().map(|source| {
                panel()
                    .min_w_0()
                    .px(px(22.0))
                    .py(px(20.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(12.0))
                            .text_size(px(15.0))
                            .line_height(px(22.0))
                            .font_weight(theme::WEIGHT_SEMIBOLD)
                            .text_color(p.text_primary)
                            .child(icon(glyph(source["icon"].as_str().unwrap_or("")), px(20.0), p.accent))
                            .child(key_of(source, "titleKey")),
                    )
                    .child(prose(key_of(source, "bodyKey")).mt(px(8.0)))
            }));
        let notes = div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .children(list("notes").iter().map(|note| {
                let sign = icon(glyph(note["icon"].as_str().unwrap_or("")), px(18.0), p.text_tertiary);
                div()
                    .flex()
                    .gap(px(12.0))
                    .child(div().mt(px(3.0)).flex_none().child(sign))
                    .child(prose(key_of(note, "key")).min_w_0())
            }));
        div()
            .child(heading(tr("partEveryone"), width))
            .child(prose(tr("lead")))
            .child(block(tr("notYouTitle"), prose(tr("notYouBody"))))
            .child(block(tr("sourcesTitle"), sources))
            .child(block(tr("whatToDoTitle"), prose(tr("whatToDoBody"))))
            .child(block(tr("notesTitle"), notes))
    }
}

impl Render for GuidePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        comeback::name(t!("trailerHelp:title"), cx);
        let width = room(1100.0, window);
        let reading = room(820.0, window);
        let top = self.steps_top.clone();
        let mark = canvas(move |bounds, _, _| top.set(bounds.origin.y), |_, (), _, _| {});
        let guide: Option<AnyElement> = self.guide.get().map(|guide| {
            div()
                .w(reading)
                .max_w_full()
                .child(Self::everyone(guide, reading))
                .child(mark.w_full().h(px(0.0)))
                .child(super::guide_steps::admin(guide, reading))
                .into_any_element()
        });
        let head = title(t!("mueSettings:trailers.title"), TitleSize::D1)
            .max_width(width)
            .lines(2)
            .color(p.text_primary);
        let body = div()
            .child(head)
            .child(prose(t!("mueSettings:trailers.lead")).mt(px(12.0)).text_size(px(16.0)))
            .child(self.three(width, cx).w(width).max_w_full())
            .children(guide);
        div()
            .id("guide-page")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(
                div()
                    .pt(page::TOP)
                    .pb(px(110.0))
                    .pl(page::PAD_LEFT)
                    .pr(page::PAD_RIGHT)
                    .child(body),
            )
    }
}
