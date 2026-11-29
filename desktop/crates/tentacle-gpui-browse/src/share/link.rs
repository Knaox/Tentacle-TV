//! « PARTAGER MA LISTE » / « PARTAGER MES TITRES LIKÉS » — `ShareMyListButton.tsx`,
//! `ShareLinkModal.tsx`, `ShareLinkField.tsx` du web : la feuille du propriétaire. Pas de lien :
//! « Générer le lien » (un refus se dit sous le bouton). Un lien : le champ et son « Copier »
//! (coche et « Copié ! » deux secondes), puis « Révoquer le lien », qui referme la feuille. Le
//! bureau n'a pas de feuille de partage du système (`canShareNatively` faux) : « Copier » suffit.
//! Le lien vise l'adresse du serveur (`shareListUrl`), jamais celle de l'app.
use gpui::{App, AppContext, ClipboardItem, Context, IntoElement, Render, Window, div, prelude::*, px};
use serde_json::Value;
use tentacle_client::{Client, CommunityAnswer, CommunityIntent, Refused};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, IconButton, modal, skeleton};
use tentacle_gpui_kit::engine::{self, Resource};
use tentacle_gpui_kit::theme::{self, TextScaleExt};
use tentacle_gpui_kit::{Icon, bench, session, t};

pub struct ShareLink {
    likes: bool,
    mine: Resource<Value>,
    creating: bool,
    failed: bool,
    revoking: bool,
    copied: bool,
}

pub fn open(likes: bool, cx: &mut App) {
    modal::open(cx, 448.0, move |_, cx| cx.new(|cx| ShareLink::new(likes, cx)).into());
}

async fn mine(client: Client, likes: bool) -> Result<Value, Refused> {
    match client.ask(CommunityIntent::ShareMine { likes }).await? {
        CommunityAnswer::ShareMine(value) => Ok(value),
        _ => Err(Refused::internal()),
    }
}

/// Le lien public d'une liste : l'adresse du serveur + `/share/<jeton>`.
pub fn share_url(server: &str, token: &str) -> String {
    format!("{}/share/{token}", server.trim_end_matches('/'))
}

fn token_of(value: &Value) -> Option<String> {
    value.get("token").and_then(Value::as_str).map(str::to_owned)
}

impl ShareLink {
    fn new(likes: bool, cx: &mut Context<Self>) -> Self {
        Self {
            likes,
            mine: Resource::load(cx, |link| &mut link.mine, move |client| mine(client, likes)),
            creating: false,
            failed: false,
            revoking: false,
            copied: false,
        }
    }

    fn create(&mut self, cx: &mut Context<Self>) {
        self.creating = true;
        self.failed = false;
        cx.notify();
        let (client, likes) = (engine::client(cx), self.likes);
        cx.spawn(async move |link, cx| {
            let answer = client.ask(CommunityIntent::ShareCreate { likes }).await;
            let _ = link.update(cx, |link, cx| {
                link.creating = false;
                match answer {
                    Ok(CommunityAnswer::ShareCreate(value)) if token_of(&value).is_some() => link.mine.set(value),
                    _ => link.failed = true,
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn revoke(&mut self, cx: &mut Context<Self>) {
        self.revoking = true;
        cx.notify();
        let (client, likes) = (engine::client(cx), self.likes);
        cx.spawn(async move |link, cx| {
            let answer = client.ask(CommunityIntent::ShareRevoke { likes }).await;
            let _ = link.update(cx, |link, cx| {
                link.revoking = false;
                cx.notify();
            });
            if answer.is_ok() {
                cx.update(modal::close);
            }
        })
        .detach();
    }

    fn copy(&mut self, url: &str, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(url.to_owned()));
        self.copied = true;
        cx.notify();
        cx.spawn(async move |link, cx| {
            cx.background_executor().timer(std::time::Duration::from_secs(2)).await;
            let _ = link.update(cx, |link, cx| {
                link.copied = false;
                cx.notify();
            });
        })
        .detach();
    }

    /// « Révoquer le lien » : un lien rouge calé à gauche (`-ml-2 px-2`), un voile de danger au
    /// survol — jamais un bouton plein.
    fn revoke_link(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let revoking = self.revoking;
        div()
            .id("list-share-revoke")
            .children(bench::probe("list-share-revoke"))
            .relative()
            .ml(px(-8.0))
            .min_h(px(36.0))
            .px(px(8.0))
            .flex()
            .items_center()
            .rounded(theme::RADIUS_MD)
            .text_size(px(14.0))
            .font_weight(theme::WEIGHT_MEDIUM)
            .text_color(p.status_error_fg)
            .when(revoking, |link| link.opacity(0.5))
            .when(!revoking, |link| {
                link.cursor_pointer()
                    .hover(|link| link.bg(p.danger_surface))
                    .on_click(cx.listener(|link, _, _, cx| link.revoke(cx)))
            })
            .child(t!("common:revokeLink"))
    }

    fn field(&self, url: String, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let copy_url = url.clone();
        div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .py(px(6.0))
            .pl(px(12.0))
            .pr(px(6.0))
            .rounded(theme::RADIUS_LG)
            .border_1()
            .border_color(p.border_subtle)
            .bg(p.fill_subtle)
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .truncate()
                    .text_size(px(14.0))
                    .text_color(p.text_secondary)
                    .child(url),
            )
            .child(
                Button::new(
                    "list-share-copy",
                    if self.copied {
                        t!("common:linkCopied")
                    } else {
                        t!("common:copyLink")
                    },
                )
                .variant(if self.copied {
                    ButtonVariant::Accent
                } else {
                    ButtonVariant::Soft
                })
                .size(ButtonSize::Small)
                .icon(if self.copied { Icon::Check } else { Icon::Copy })
                .on_click(cx.listener(move |link, _, _, cx| link.copy(&copy_url, cx))),
            )
    }
}

impl Render for ShareLink {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let token = self.mine.get().and_then(token_of);
        let area = if self.mine.is_loading() {
            skeleton("list-share-wait", px(400.0), px(48.0), theme::RADIUS_LG).into_any_element()
        } else if let Some(token) = token {
            let server = session::view(cx).map(|view| view.server_url).unwrap_or_default();
            div()
                .child(self.field(share_url(&server, &token), cx))
                .child(div().mt(px(20.0)).flex().child(self.revoke_link(cx)))
                .into_any_element()
        } else {
            div()
                .child(
                    Button::new(
                        "list-share-create",
                        if self.creating {
                            t!("common:loading")
                        } else {
                            t!("common:generateLink")
                        },
                    )
                    .variant(ButtonVariant::Accent)
                    .full_width()
                    .disabled(self.creating)
                    .on_click(cx.listener(|link, _, _, cx| link.create(cx))),
                )
                .when(self.failed, |area| {
                    area.child(
                        div()
                            .mt(px(12.0))
                            .text_center()
                            .text_size(px(14.0))
                            .text_color(p.status_error_fg)
                            .child(t!("common:shareLinkError")),
                    )
                })
                .into_any_element()
        };
        let (title, lead) = if self.likes {
            (
                t!("common:shareMyFavorites"),
                t!("common:shareFavoritesLinkDescription"),
            )
        } else {
            (t!("common:shareMyList"), t!("common:shareLinkDescription"))
        };
        div()
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap(px(12.0))
                    .px(px(24.0))
                    .pt(px(24.0))
                    .child(
                        // `min_w_0` : sans lui la colonne prend la largeur de la phrase, qui ne
                        // passe plus à la ligne et pousse la croix hors de la feuille.
                        div()
                            .min_w_0()
                            .flex_1()
                            .child(
                                div()
                                    .text_scale(theme::HEADING_3)
                                    .text_color(p.text_primary)
                                    .child(title),
                            )
                            .child(
                                div()
                                    .mt(px(4.0))
                                    .text_size(px(13.0))
                                    .line_height(px(20.0))
                                    .text_color(p.text_tertiary)
                                    .child(lead),
                            ),
                    )
                    .child(
                        IconButton::new("list-share-close", Icon::X)
                            .size(ButtonSize::Small)
                            .on_click(|_, _, cx: &mut App| modal::close(cx)),
                    ),
            )
            .child(div().px(px(24.0)).pt(px(20.0)).pb(px(24.0)).child(area))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_link_points_at_the_server_never_at_the_app() {
        assert_eq!(
            super::share_url("https://serveur.test/", "abc"),
            "https://serveur.test/share/abc"
        );
    }
}
