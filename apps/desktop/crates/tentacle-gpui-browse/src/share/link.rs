//! « PARTAGER MA LISTE » / « PARTAGER MES TITRES LIKÉS » — `ShareMyListButton.tsx`,
//! `ShareLinkModal.tsx`, `ShareLinkField.tsx` du web : la feuille du propriétaire. Pas de lien :
//! « Générer le lien » (un refus se dit sous le bouton). Un lien : le champ et son « Copier »
//! (coche et « Copié ! » deux secondes), puis « Révoquer le lien », qui referme la feuille. Le
//! bureau n'a pas de feuille de partage du système (`canShareNatively` faux) : « Copier » suffit.
//! Le lien vise l'adresse du serveur (`shareListUrl`), jamais celle de l'app.
use gpui::{App, AppContext, ClipboardItem, Context, IntoElement, Render, Window, div, prelude::*, px};
use serde_json::Value;
use tentacle_client::{Client, CommunityAnswer, CommunityIntent, Refused};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, dialog, link_field, modal, skeleton};
use tentacle_gpui_kit::engine::{self, Resource};
use tentacle_gpui_kit::{session, t, theme};

/// La fenêtre.
const WIDTH: f32 = 480.0;

pub struct ShareLink {
    likes: bool,
    mine: Resource<Value>,
    creating: bool,
    failed: bool,
    revoking: bool,
    copied: bool,
}

pub fn open(likes: bool, cx: &mut App) {
    modal::open(cx, WIDTH, move |_, cx| cx.new(|cx| ShareLink::new(likes, cx)).into());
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
}

impl Render for ShareLink {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let token = self.mine.get().and_then(token_of);
        let area = if self.mine.is_loading() {
            skeleton("list-share-wait", px(400.0), px(48.0), theme::RADIUS_LG).into_any_element()
        } else if let Some(token) = token {
            let server = session::view(cx).map(|view| view.server_url).unwrap_or_default();
            let url = share_url(&server, &token);
            let copied = url.clone();
            let copy = cx.listener(move |link, _: &gpui::ClickEvent, _, cx| link.copy(&copied, cx));
            div()
                .child(link_field("list-share", url.clone(), self.copied, copy))
                .child(
                    dialog::foot().child(
                        Button::new("list-share-revoke", t!("common:revokeLink"))
                            .variant(ButtonVariant::Danger)
                            .size(ButtonSize::Small)
                            .disabled(self.revoking)
                            .on_click(cx.listener(|link, _, _, cx| link.revoke(cx))),
                    ),
                )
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
                    .variant(ButtonVariant::Solid)
                    .full_width()
                    .disabled(self.creating)
                    .on_click(cx.listener(|link, _, _, cx| link.create(cx))),
                )
                .when(self.failed, |area| {
                    area.child(dialog::error(t!("common:shareLinkError")))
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
            .p(dialog::PAD)
            .child(dialog::head(title, Some(lead.into()), WIDTH))
            .child(div().mt(px(20.0)).child(area))
    }
}
