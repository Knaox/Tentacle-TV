//! Les FICHES hors ligne — `OfflineMediaDetail` (`/offline/item/:itemId`) et `OfflineSeriesView`
//! (`/offline/series/:seriesKey`) : ce que le disque garde d'un titre (`meta/<id>/item.json`, ses
//! images), et la lecture du fichier gardé (`/watch/:id` : le lecteur prend la source locale).
//! « Retirer de l'appareil » confirmé, puis retour au catalogue (`OfflineStageActions`).
//! ÉCARTS : ni la bande des saisons, ni le geste « vu », ni le logo, ni « Fiche complète ».
use gpui::{App, AppContext, Context, Div, IntoElement, Render, SharedString, Window, div, prelude::*, px};
use serde_json::Value;
use tentacle_client::{Client, OfflineSeriesGroup, Refused};
use tentacle_gpui_kit::engine::{Loadable, Resource};
use tentacle_gpui_kit::{i18n, page, route, theme};

use super::data;
use super::detail_parts::{backdrop, play, remove};
use tentacle_gpui_kit::theme::TextScaleExt;

pub fn init(cx: &mut App) {
    route::register(cx, "/offline/item/:itemId", |_, params, _, cx| {
        let id = params.get("itemId").cloned().unwrap_or_default();
        cx.new(|cx| OfflineItemPage::new(id, cx)).into()
    });
    route::register(cx, "/offline/series/:seriesKey", |_, params, _, cx| {
        let key = params.get("seriesKey").cloned().unwrap_or_default();
        cx.new(|cx| OfflineSeriesPage::new(key, cx)).into()
    });
}

/// `item.json` gardé à côté du média (le `MediaItem` de Jellyfin au moment du transfert).
fn snapshot(item_id: &str) -> Option<Value> {
    let path = crate::driver::disk::media_root()?
        .join("meta")
        .join(item_id)
        .join("item.json");
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

fn frame(id: &'static str, scroll: &gpui::ScrollHandle, hero: Div, body: Div) -> impl IntoElement {
    let p = theme::palette();
    div()
        .id(id)
        .size_full()
        .overflow_y_scroll()
        .track_scroll(scroll)
        .bg(p.surface_0)
        .child(
            div().relative().w_full().child(hero).child(
                div()
                    .relative()
                    .px(theme::ROW_GUTTER_DESKTOP)
                    .pt(theme::TOPNAV_HEIGHT + px(220.0))
                    .pb(px(96.0))
                    .flex()
                    .flex_col()
                    .gap(px(20.0))
                    .child(crate::pages::parts::back_button())
                    .child(body),
            ),
        )
}

pub struct OfflineItemPage {
    id: String,
    item: Option<Value>,
    /// Le fichier gardé de ce titre (le retrait vise le fichier), lu au moteur.
    file_id: Option<i64>,
    scroll: gpui::ScrollHandle,
}

impl OfflineItemPage {
    fn new(id: String, cx: &mut Context<Self>) -> Self {
        let client = tentacle_gpui_kit::engine::client(cx);
        let wanted = id.clone();
        cx.spawn(async move |page, cx| {
            let Ok(kept) = crate::ask::kept(client).await else {
                return;
            };
            let file_id = kept
                .entries
                .iter()
                .find(|entry| entry.file.item_id == wanted)
                .map(|entry| entry.file.id);
            let _ = page.update(cx, |page, cx| {
                page.file_id = file_id;
                cx.notify();
            });
        })
        .detach();
        Self {
            item: snapshot(&id),
            id,
            file_id: None,
            scroll: page::scroll(cx),
        }
    }
}

impl Render for OfflineItemPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let text = |key: &str| {
            self.item
                .as_ref()
                .and_then(|item| item.get(key))
                .and_then(Value::as_str)
                .map(str::to_owned)
        };
        let number = |key: &str| {
            self.item
                .as_ref()
                .and_then(|item| item.get(key))
                .and_then(Value::as_f64)
        };
        let title = text("Name").unwrap_or_default();
        let title_for_removal = title.clone();
        let mut meta = Vec::new();
        if let Some(series) = text("SeriesName") {
            meta.push(series);
        }
        if let Some(year) = number("ProductionYear") {
            meta.push(format!("{year:.0}"));
        }
        if let Some(ticks) = number("RunTimeTicks") {
            let minutes = (ticks / 600_000_000.0).round() as i64;
            meta.push(if minutes >= 60 {
                format!("{} h {:02}", minutes / 60, minutes % 60)
            } else {
                format!("{minutes} min")
            });
        }
        let position = self
            .item
            .as_ref()
            .and_then(|item| item.pointer("/UserData/PlaybackPositionTicks"))
            .and_then(Value::as_f64);
        let body = div()
            .max_w(px(720.0))
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(
                div()
                    .text_scale(theme::DISPLAY_2)
                    .text_color(p.text_primary)
                    .child(title),
            )
            .child(
                div()
                    .text_size(px(14.0))
                    .text_color(p.text_secondary)
                    .child(meta.join(" · ")),
            )
            .child(
                div()
                    .flex()
                    .gap(px(12.0))
                    .mt(px(8.0))
                    .child(play(&self.id, position.is_some_and(|ticks| ticks > 0.0)))
                    .children(
                        self.file_id
                            .map(|file_id| remove(&self.id, file_id, title_for_removal.clone())),
                    ),
            )
            .children(text("Overview").map(|overview| {
                div()
                    .mt(px(8.0))
                    .text_size(px(15.0))
                    .line_height(px(24.0))
                    .text_color(p.text_secondary)
                    .child(overview)
            }));
        let art = data::art(&self.id, &["backdrop.jpg", "primary.jpg"]);
        frame("offline-item", &self.scroll, backdrop(&self.id, art), body)
    }
}

async fn series_of(client: Client, key: String) -> Result<Option<OfflineSeriesGroup>, Refused> {
    Ok(data::load(client)
        .await?
        .series
        .into_iter()
        .find(|group| group.key == key))
}

pub struct OfflineSeriesPage {
    group: Resource<Option<OfflineSeriesGroup>>,
    scroll: gpui::ScrollHandle,
}

impl OfflineSeriesPage {
    fn new(key: String, cx: &mut Context<Self>) -> Self {
        let key = percent_decode(&key);
        Self {
            group: Resource::load(cx, |page| &mut page.group, move |client| series_of(client, key)),
            scroll: page::scroll(cx),
        }
    }
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = |at: usize| bytes.get(at).and_then(|b| (*b as char).to_digit(16));
        match (bytes[i], hex(i + 1), hex(i + 2)) {
            (b'%', Some(h), Some(l)) => {
                out.push((h * 16 + l) as u8);
                i += 3;
            }
            (b, _, _) => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

impl Render for OfflineSeriesPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let Loadable::Ready(Some(group)) = self.group.state() else {
            return frame("offline-series", &self.scroll, div(), div()).into_any_element();
        };
        let mut body = div().max_w(px(820.0)).flex().flex_col().gap(px(18.0)).child(
            div()
                .text_scale(theme::DISPLAY_2)
                .text_color(p.text_primary)
                .child(group.series_name.clone()),
        );
        for season in &group.seasons {
            let label = season.season_number.map_or_else(
                || i18n::tr("requests:seasonSpecials"),
                |n| i18n::tr_with("downloads:seasonLabel", &[("num", format!("{n:.0}"))]),
            );
            body = body.child(
                div()
                    .mt(px(12.0))
                    .text_scale(theme::HEADING_3)
                    .text_color(p.text_primary)
                    .child(label),
            );
            for episode in &season.episodes {
                let target = format!("/watch/{}", episode.item_id);
                let number = episode.index_number.map(|n| format!("{n:.0}. ")).unwrap_or_default();
                body = body.child(
                    div()
                        .id(SharedString::from(format!("offline-episode-{}", episode.item_id)))
                        .flex()
                        .items_center()
                        .gap(px(12.0))
                        .px(px(14.0))
                        .py(px(10.0))
                        .rounded(theme::RADIUS_LG)
                        .cursor_pointer()
                        .hover(|style| style.bg(p.fill_subtle))
                        .on_click(move |_, _, cx| route::navigate(target.as_str(), cx))
                        .child(tentacle_gpui_kit::icons::icon(
                            tentacle_gpui_kit::Icon::PlayFill,
                            px(14.0),
                            p.text_secondary,
                        ))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_color(p.text_primary)
                                .child(format!("{number}{}", episode.title.clone().unwrap_or_default())),
                        )
                        .when(episode.played, |row| {
                            row.child(tentacle_gpui_kit::icons::icon(
                                tentacle_gpui_kit::Icon::Check,
                                px(14.0),
                                p.text_tertiary,
                            ))
                        }),
                );
            }
        }
        let art = data::art(&group.poster_item_id, &["backdrop.jpg", "primary.jpg"]);
        frame("offline-series", &self.scroll, backdrop(&group.key, art), body).into_any_element()
    }
}
