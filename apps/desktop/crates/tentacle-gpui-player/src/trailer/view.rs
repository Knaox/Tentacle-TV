//! La MODALE de la visionneuse (`TrailerModal.tsx`) : l'en-tête (`ModalHeader`), la vidéo 16:9 sur
//! fond noir (`rounded-card`), « Ouvrir sur YouTube » (`btn btn-soft btn-sm mt-3`), le choix des
//! vidéos (`btn-accent` pour la courante, `btn-soft` sinon). Une vidéo se lit par le relais du
//! serveur (`trailerStream`) dans le lecteur d'aperçu ; sans flux, le message de la référence.

use gpui::{
    App, ClickEvent, Context, Entity, IntoElement, ParentElement, Render, SharedString, Styled, Subscription, Window,
    div, prelude::FluentBuilder, px, size,
};
use tentacle_client::{
    DiscoveryAnswer, DiscoveryIntent, DiscoveryTrailersAnswer, DiscoveryTrailersIntent, FicheTrailers, TrailerPlayable,
};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, IconButton, modal};
use tentacle_gpui_kit::theme::{self, TextScaleExt};
use tentacle_gpui_kit::{Icon, engine, t};

use super::source::{self, Source};
use super::{Choice, OpenTrailer, choices};
use crate::chrome::spinner::spinner;
use crate::preview::{self, PreviewEvent, PreviewPlayer, PreviewRequest, PreviewTicket, StreamHeader};

/// `p-4` du corps de la modale.
const BODY_PAD: f32 = 16.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Shown {
    /// La liste ou le flux se préparent.
    Loading,
    /// La vidéo joue (sa première image est là).
    Playing,
    /// Pas de flux relayé : le message, et le lien.
    Unavailable,
}

pub struct TrailerViewer {
    action: OpenTrailer,
    choices: Vec<Choice>,
    index: usize,
    shown: Shown,
    ticket: Option<PreviewTicket>,
    player: Entity<PreviewPlayer>,
    _events: Subscription,
}

impl TrailerViewer {
    pub fn new(action: OpenTrailer, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let player = preview::player(cx);
        let events = cx.subscribe(&player, |this: &mut Self, _, event: &PreviewEvent, cx| {
            let (ticket, shown) = match *event {
                PreviewEvent::FirstFrame { ticket } => (ticket, Shown::Playing),
                PreviewEvent::Failed { ticket } => (ticket, Shown::Unavailable),
                _ => return,
            };
            if this.ticket == Some(ticket) {
                this.shown = shown;
                cx.notify();
            }
        });
        // La modale fermée (croix, Échap, voile) : le lecteur d'aperçu est rendu.
        cx.on_release(|this: &mut Self, cx: &mut App| this.release(cx)).detach();
        let (item_id, lang) = (action.item_id.clone(), action.lang.clone());
        cx.spawn_in(window, async move |this, cx| {
            let client = cx
                .update(|_, cx| engine::is_installed(cx).then(|| engine::client(cx)))
                .ok()
                .flatten()?;
            // Un titre absent : pas de liste à lire, sa bande-annonce se demande par sa clé (`play`).
            if item_id.is_empty() {
                return this.update_in(cx, |this, window, cx| this.play(0, window, cx)).ok();
            }
            let intent = DiscoveryIntent::Trailers(DiscoveryTrailersIntent::FicheTrailers {
                item_id,
                lang: Some(lang),
                playable: vec![TrailerPlayable::Youtube, TrailerPlayable::Dailymotion],
            });
            let trailers: Option<FicheTrailers> = match client.ask(intent).await {
                Ok(DiscoveryAnswer::Trailers(DiscoveryTrailersAnswer::FicheTrailers(trailers))) => Some(trailers),
                _ => None,
            };
            this.update_in(cx, |this, window, cx| {
                if let Some(trailers) = trailers {
                    let (list, index) = choices(&trailers, this.action.trailer_key.as_deref());
                    this.choices = list;
                    this.index = index;
                }
                this.play(this.index, window, cx);
            })
            .ok()
        })
        .detach();
        Self {
            action,
            choices: Vec::new(),
            index: 0,
            shown: Shown::Loading,
            ticket: None,
            player,
            _events: events,
        }
    }

    fn release(&mut self, cx: &mut App) {
        if let Some(ticket) = self.ticket.take() {
            self.player.update(cx, |player, cx| player.release(ticket, cx));
        }
    }

    /// Lit la vidéo `index` : son flux relayé, dans le lecteur d'aperçu, au cadre de la modale.
    fn play(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.release(cx);
        self.index = index;
        let relay = self.choices.get(index).and_then(|choice| choice.relay.clone());
        let title = self.action.title.as_deref().and_then(source::title_key);
        let source = match (relay, title) {
            (Some(relay), _) => Source::Relay(relay),
            (None, Some((tmdb_id, media_type))) => Source::Title { tmdb_id, media_type },
            (None, None) => {
                self.shown = Shown::Unavailable;
                return cx.notify();
            }
        };
        self.shown = Shown::Loading;
        cx.notify();
        let lang = self.action.lang.clone();
        cx.spawn_in(window, async move |this, cx| {
            let client = cx
                .update(|_, cx| engine::is_installed(cx).then(|| engine::client(cx)))
                .ok()
                .flatten()?;
            let ready = source::ready(&client, source, &lang, cx.background_executor()).await;
            this.update_in(cx, |this, window, cx| {
                if this.index != index {
                    return;
                }
                let Some((url, headers)) = ready else {
                    this.shown = Shown::Unavailable;
                    return cx.notify();
                };
                let request = PreviewRequest {
                    url,
                    headers: headers
                        .into_iter()
                        .map(|header| StreamHeader {
                            name: header.name,
                            value: header.value,
                        })
                        .collect(),
                    start_seconds: 0.0,
                    muted: false,
                    volume: 1.0,
                    size: frame(window),
                    corners: gpui::Corners::all(theme::RADIUS_XL),
                    crop: 1.0,
                };
                let ticket = this.player.update(cx, |player, cx| player.request(request, window, cx));
                this.ticket = Some(ticket);
            })
            .ok()
        })
        .detach();
    }

    fn header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let title = self
            .choices
            .get(self.index)
            .map(|choice| SharedString::from(choice.name.clone()))
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| t!("common:trailer").into());
        let p = theme::palette();
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.0))
            .px(px(24.0))
            .pt(px(20.0))
            .pb(px(16.0))
            .border_b_1()
            .border_color(p.border_subtle)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_scale(theme::HEADING_3)
                    .child(title),
            )
            .child(
                div().mr(px(-8.0)).child(
                    IconButton::new("player.trailer.close", Icon::X)
                        .on_click(cx.listener(|_, _: &ClickEvent, _, cx| modal::close(cx))),
                ),
            )
    }

    fn video(&self, window: &Window) -> impl IntoElement {
        let p = theme::palette();
        let frame = frame(window);
        let canvas = div()
            .relative()
            .w(frame.width)
            .h(frame.height)
            .overflow_hidden()
            .rounded(theme::RADIUS_XL);
        match self.shown {
            Shown::Unavailable => canvas
                .bg(p.surface_2)
                .flex()
                .items_center()
                .justify_center()
                .px(px(24.0))
                .text_size(px(14.0))
                .line_height(px(20.0))
                .text_color(p.text_tertiary)
                .child(div().text_center().child(t!("common:trailerUnavailable"))),
            shown => canvas
                .bg(theme::hex(0x000000))
                .child(div().absolute().inset_0().child(self.player.clone()))
                .when(shown == Shown::Loading, |canvas| canvas.child(spinner())),
        }
    }
}

/// Le cadre de la vidéo : la largeur de la modale (880 au plus, la fenêtre moins ses marges),
/// moins le corps (`p-4`), en 16:9.
fn frame(window: &Window) -> gpui::Size<gpui::Pixels> {
    let available = f32::from(window.viewport_size().width) - 32.0;
    let width = available.min(super::MODAL_WIDTH) - BODY_PAD * 2.0;
    let width = width.max(160.0);
    size(px(width), px(width * 9.0 / 16.0))
}

impl Render for TrailerViewer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let link = self
            .choices
            .get(self.index)
            .map(|choice| choice.url.clone())
            .filter(|url| !url.is_empty());
        let mut body = div().p(px(BODY_PAD)).child(self.video(window));
        if let Some(url) = link {
            body = body.child(
                div().mt(px(12.0)).flex().child(
                    Button::new("player.trailer.youtube", t!("common:openOnYoutube"))
                        .icon(Icon::ArrowSquareOut)
                        .variant(ButtonVariant::Soft)
                        .size(ButtonSize::Small)
                        .on_click(move |_, _, cx| cx.open_url(&url)),
                ),
            );
        }
        if self.choices.len() > 1 {
            let mut row = div().mt(px(16.0)).flex().flex_wrap().gap(px(8.0));
            for (rank, choice) in self.choices.iter().enumerate() {
                let label = if choice.name.is_empty() {
                    format!("{} {}", t!("common:trailer"), rank + 1)
                } else {
                    choice.name.clone()
                };
                let variant = if rank == self.index {
                    ButtonVariant::Accent
                } else {
                    ButtonVariant::Soft
                };
                row = row.child(
                    Button::new(("player.trailer.pick", rank), label)
                        .variant(variant)
                        .size(ButtonSize::Small)
                        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                            if this.index != rank {
                                this.play(rank, window, cx);
                            }
                        })),
                );
            }
            body = body.child(row);
        }
        div().flex().flex_col().child(self.header(cx)).child(body)
    }
}
