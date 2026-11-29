//! « Partager » une playlist — `playlists/SharePlaylistDialog.tsx` : sur la modale du kit (500 de large), SON lien
//! (un par playlist) — le créer (il se copie aussitôt), le copier, ou « Ne plus partager » (le lien cesse aussitôt
//! de marcher). Un lien qui n'a que l'adresse de la maison (`reach: "local"`) le dit. Le serveur le garde
//! (`playlistShare` : `get`, `create`, `revoke`).

use std::time::Duration;

use gpui::{App, AppContext, ClipboardItem, Context, IntoElement, Render, Window, div, prelude::*, px};
use serde_json::Value;
use tentacle_client::MusicCall;
use tentacle_gpui_kit::components::{Button, ButtonVariant, modal};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme::{self, FONT_DISPLAY, WEIGHT_650};
use tentacle_gpui_kit::{engine, t};

use crate::data::models::Playlist;
use crate::data::music;

const COPIED: Duration = Duration::from_millis(2_000);

pub struct SharePlaylist {
    playlist: Playlist,
    /// Le lien (`{ url, reach }`) ; `None` dans `link` : pas partagée ; `loading` : pas encore su.
    link: Option<Value>,
    loading: bool,
    busy: Option<&'static str>,
    failed: bool,
    copied: u64,
}

pub fn open(playlist: Playlist, cx: &mut App) {
    modal::open(cx, 500.0, move |_, cx| {
        cx.new(|cx| SharePlaylist::new(playlist, cx)).into()
    });
}

impl SharePlaylist {
    fn new(playlist: Playlist, cx: &mut Context<Self>) -> Self {
        let mut view = Self {
            playlist,
            link: None,
            loading: true,
            busy: None,
            failed: false,
            copied: 0,
        };
        view.call("get", cx);
        view
    }

    /// `get`, `create` ou `revoke` ; la réponse est l'état du lien. Créé : il se copie.
    fn call(&mut self, op: &'static str, cx: &mut Context<Self>) {
        if op != "get" {
            self.busy = Some(op);
            self.failed = false;
        }
        let call = MusicCall::PlaylistShare {
            id: self.playlist.jellyfin_id.clone(),
            op: op.to_owned(),
        };
        let client = engine::client(cx);
        cx.spawn(async move |view, cx| {
            let told = music::music(&client, call).await;
            view.update(cx, |view, cx| {
                view.loading = false;
                view.busy = None;
                match told {
                    Ok(state) => {
                        view.link = state.get("share").filter(|share| !share.is_null()).cloned();
                        if op == "create" {
                            view.copy(cx);
                        }
                    }
                    Err(_) => view.failed = op != "get",
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    fn copy(&mut self, cx: &mut Context<Self>) {
        let Some(url) = self.link.as_ref().and_then(|link| link["url"].as_str()) else {
            return;
        };
        cx.write_to_clipboard(ClipboardItem::new_string(url.to_owned()));
        self.copied += 1;
        let serial = self.copied;
        cx.spawn(async move |view, cx| {
            cx.background_executor().timer(COPIED).await;
            view.update(cx, |view, cx| {
                if view.copied == serial {
                    view.copied = 0;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
        cx.notify();
    }
}

impl Render for SharePlaylist {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let oc = crate::theme::palette();
        let link = self.link.clone();
        let url = link
            .as_ref()
            .and_then(|link| link["url"].as_str())
            .unwrap_or("")
            .to_owned();
        let local = link.as_ref().is_some_and(|link| link["reach"] == "local");
        let copied = self.copied > 0;
        let heading = div()
            .flex()
            .items_center()
            .gap_3()
            .child(
                div()
                    .flex()
                    .size_10()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(oc.accent_soft)
                    .child(icon(Icon::Link, px(20.0), oc.accent)),
            )
            .child(
                div()
                    .font_family(FONT_DISPLAY)
                    .font_weight(WEIGHT_650)
                    .text_size(px(18.0))
                    .text_color(p.text_primary)
                    .child(t!("musicShare:title", name = self.playlist.name.clone())),
            );
        let field = link.as_ref().map(|_| {
            let copy = Button::new(
                "octave-share-copy",
                if copied {
                    t!("musicShare:copied")
                } else {
                    t!("musicShare:copy")
                },
            )
            .variant(ButtonVariant::Solid)
            .icon(if copied { Icon::Check } else { Icon::Copy })
            .on_click(cx.listener(|view, _, _, cx| view.copy(cx)));
            div()
                .mt(px(20.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .rounded_full()
                        .bg(p.fill_subtle)
                        .p(px(6.0))
                        .pl_4()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_size(px(13.0))
                                .text_color(p.text_primary)
                                .child(url),
                        )
                        .child(copy),
                )
                .when(local, |block| {
                    block.child(
                        div()
                            .mt_3()
                            .rounded_lg()
                            .bg(p.status_warning_bg)
                            .px_3()
                            .py_2()
                            .text_size(px(13.0))
                            .text_color(p.status_warning_fg)
                            .child(t!("musicShare:localOnly")),
                    )
                })
                .child(
                    div()
                        .mt_4()
                        .text_size(px(13.0))
                        .text_color(p.text_tertiary)
                        .child(t!("musicShare:revokeHint")),
                )
        });
        let revoke = link.as_ref().map(|_| {
            Button::new(
                "octave-share-revoke",
                if self.busy == Some("revoke") {
                    t!("musicShare:revoking")
                } else {
                    t!("musicShare:revoke")
                },
            )
            .variant(ButtonVariant::Danger)
            .icon(Icon::LinkBreak)
            .disabled(self.busy.is_some())
            .on_click(cx.listener(|view, _, _, cx| view.call("revoke", cx)))
        });
        let create = link.is_none().then(|| {
            Button::new(
                "octave-share-create",
                if self.busy == Some("create") {
                    t!("musicShare:creating")
                } else {
                    t!("musicShare:create")
                },
            )
            .variant(ButtonVariant::Solid)
            .disabled(self.loading || self.busy.is_some())
            .on_click(cx.listener(|view, _, _, cx| view.call("create", cx)))
        });
        let close = Button::new("octave-share-close", t!("musicShare:close"))
            .variant(ButtonVariant::Soft)
            .on_click(|_, _, cx| modal::close(cx));
        div()
            .p(px(24.0))
            .child(heading)
            .child(
                div()
                    .mt_3()
                    .text_sm()
                    .line_height(px(22.0))
                    .text_color(p.text_secondary)
                    .child(t!("musicShare:intro")),
            )
            .children(field)
            .when(self.failed, |body| {
                body.child(
                    div()
                        .mt_4()
                        .text_size(px(13.0))
                        .text_color(p.status_error_fg)
                        .child(t!("musicShare:failed")),
                )
            })
            .child(
                div()
                    .mt(px(24.0))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.0))
                    .children(revoke)
                    .child(div().flex_1())
                    .child(close)
                    .children(create),
            )
    }
}
