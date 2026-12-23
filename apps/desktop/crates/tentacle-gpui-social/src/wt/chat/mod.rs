//! LA DISCUSSION du groupe : tant qu'on est dans un groupe, sur TOUTES les pages. Dans la salle, elle est posée
//! dans la page (`inline.rs`) ; dans le lecteur, son bouton ouvre un panneau de graphite ; ailleurs, une bulle
//! en bas à droite s'ouvre en panneau. Le fil, la saisie et les règles sont les mêmes partout.
//!
//! Au-dessus, la pile des bulles (`wt/bubbles/`, posée par `floating.rs`) : messages — les siens compris —, GIF
//! animés et rafales d'emojis de CHACUN, panneau ouvert ou non, commandes du lecteur affichées ou non.
//! Tout vient du moteur (`watchTogether.chatView`, l'évènement `chat`) : suites, non-lus, rafales, débit.
//! Sur `/watch/*`, le panneau s'efface avec les commandes du lecteur ; l'activité dedans les retient (`hold.rs`).
mod admin_note;
mod composer;
mod demo;
mod emoji_data;
pub(in crate::wt) mod floating;
mod gif_tab;
mod hold;
pub(in crate::wt) mod inline;
mod panel;
mod picker;
mod placement;
mod player_button;
mod row;
mod skin;
mod thread;
mod words;

use std::time::Duration;

use gpui::{
    Animation, AnimationExt, App, AppContext, Context, Entity, Global, IntoElement, ParentElement, Render,
    ScrollHandle, Styled, Subscription, Window, div, px,
};
use tentacle_client::{ChatView, Event, WatchTogetherAnswer, WatchTogetherEvent, WatchTogetherIntent};
use tentacle_gpui_kit::components::{InputEvent, InputState};
use tentacle_gpui_kit::{comeback, engine, layers, playback, route, t, theme};

use skin::Skin;
use tentacle_gpui_kit::components::Floats as _;

/// La place du panneau et de la bulle (`.side`) : au-dessus du pied du lecteur.
const BOTTOM: f32 = 128.0;
const RIGHT: f32 = 28.0;
/// La taille du panneau.
const PANEL_W: f32 = 340.0;
const PANEL_H: f32 = 420.0;
/// « Doucement » reste affiché 1,8 s (`REFUSED_HINT_MS`).
const REFUSED_HINT: Duration = Duration::from_millis(1800);

pub struct Chat {
    view: Option<ChatView>,
    draft: Option<Entity<InputState>>,
    refused: bool,
    refused_serial: usize,
    scroll: ScrollHandle,
    /// Combien de lignes le fil montrait : une de plus, il descend au dernier message.
    seen_rows: usize,
    /// Sa place : déplacée, redimensionnée (`placement.rs`).
    place: placement::Placement,
    /// La largeur du fil là où il est posé (le sélecteur de GIF s'y range).
    room: f32,
    /// Le sélecteur ouvert, son onglet (« GIF » ou les emojis) et sa poignée de défilement.
    picker_open: bool,
    picker_gifs: bool,
    picker_scroll: ScrollHandle,
    gifs: gif_tab::Gifs,
    /// Effacé avec les commandes du lecteur ; chaque retour rejoue le fondu d'entrée.
    hidden: bool,
    shown: usize,
    _events: Option<Subscription>,
    _route: Subscription,
}

struct ChatHandle(Entity<Chat>);

impl Global for ChatHandle {}

pub fn init(cx: &mut App) {
    let chat = cx.new(|cx| Chat {
        view: None,
        draft: None,
        refused: false,
        refused_serial: 0,
        scroll: ScrollHandle::new(),
        seen_rows: 0,
        place: placement::Placement::default(),
        room: PANEL_W,
        picker_open: false,
        picker_gifs: false,
        picker_scroll: picker::new_scroll(),
        gifs: gif_tab::Gifs::default(),
        hidden: false,
        shown: 0,
        _events: None,
        // La peau suit la page (lecture ou non).
        _route: route::observe(cx, |_: &mut Chat, cx| cx.notify()),
    });
    cx.set_global(ChatHandle(chat.clone()));
    demo::install(cx);
    layers::register(cx, layers::OVERLAY, move |_, cx| {
        player_button::in_group(cx).then(|| chat.clone().into_any_element())
    });
    player_button::provide(cx);
}

/// Échap ferme le sélecteur d'emojis (`ReactionPicker` : Échap = `onClose`).
pub(super) fn close_picker(cx: &mut App) {
    let Some(chat) = cx.try_global::<ChatHandle>().map(|handle| handle.0.clone()) else {
        return;
    };
    chat.update(cx, |chat, cx| {
        if chat.picker_open {
            chat.picker_open = false;
            // La même frappe ne ramène pas aussi à la page d'avant.
            comeback::escape_spent();
            cx.notify();
        }
    });
}

/// Branché par la séance quand le moteur est là : la vue du chat, puis ses évènements.
pub(super) fn attach(cx: &mut App) {
    let Some(chat) = cx.try_global::<ChatHandle>().map(|handle| handle.0.clone()) else {
        return;
    };
    chat.update(cx, |chat, cx| {
        if chat._events.is_some() || !engine::is_installed(cx) {
            return;
        }
        chat._events = Some(engine::on_event(cx, |chat: &mut Chat, event, cx| {
            if let Event::WatchTogether(WatchTogetherEvent::Chat { view }) = event {
                chat.take(Some((**view).clone()), cx);
            }
        }));
        let client = engine::client(cx);
        cx.spawn(async move |chat, cx| {
            if let Ok(WatchTogetherAnswer::ChatView(view)) = client.ask(WatchTogetherIntent::ChatView).await {
                let _ = chat.update(cx, |chat, cx| {
                    chat.take(Some(*view), cx);
                });
            }
        })
        .detach();
    });
}

impl Chat {
    /// La vue du moteur : le bouton du lecteur en tient ses non-lus et son état.
    fn take(&mut self, view: Option<ChatView>, cx: &mut Context<Self>) {
        self.view = view;
        self.tell_bar(cx);
        cx.notify();
        cx.refresh_windows();
    }

    /// Un geste sans réponse à lire (ouvrir, écrire, réagir) : la vue revient par l'évènement.
    fn tell(&self, intent: WatchTogetherIntent, cx: &mut Context<Self>) {
        let client = engine::client(cx);
        cx.spawn(async move |_, _| {
            let _ = client.ask(intent).await;
        })
        .detach();
    }

    fn set_open(&mut self, open: bool, cx: &mut Context<Self>) {
        if let Some(view) = self.view.as_mut() {
            view.open = open;
        }
        self.seen_rows = 0;
        // Le sélecteur se ferme avec le panneau.
        if !open {
            self.picker_open = false;
        }
        self.tell(WatchTogetherIntent::ChatSetOpen { open }, cx);
        self.tell_bar(cx);
        cx.notify();
    }

    /// Un envoi refusé par le débit : « Doucement… » 1,8 s à la place de la ligne de frappe.
    fn refuse(&mut self, cx: &mut Context<Self>) {
        self.refused = true;
        self.refused_serial += 1;
        let serial = self.refused_serial;
        cx.spawn(async move |chat, cx| {
            cx.background_executor().timer(REFUSED_HINT).await;
            let _ = chat.update(cx, |chat, cx| {
                if chat.refused_serial == serial {
                    chat.refused = false;
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    /// Un envoi (texte ou réaction) : le moteur dit `false` quand le débit le refuse.
    fn send(&mut self, intent: WatchTogetherIntent, cx: &mut Context<Self>) {
        let client = engine::client(cx);
        cx.spawn(async move |chat, cx| {
            let sent = matches!(
                client.ask(intent).await,
                Ok(WatchTogetherAnswer::ChatSend(true) | WatchTogetherAnswer::ChatReaction(true))
            );
            if !sent {
                let _ = chat.update(cx, |chat, cx| chat.refuse(cx));
            }
        })
        .detach();
    }

    fn draft(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Entity<InputState> {
        if let Some(draft) = &self.draft {
            return draft.clone();
        }
        let draft = cx.new(|cx| InputState::new(window, cx).placeholder(t!("watchTogether:chatPlaceholder")));
        cx.subscribe_in(
            &draft,
            window,
            |chat, state, event: &InputEvent, window, cx| match event {
                InputEvent::Change => {
                    hold::typed();
                    if !state.read(cx).value().trim().is_empty() {
                        chat.tell(WatchTogetherIntent::ChatTyping, cx);
                    }
                    cx.notify();
                }
                InputEvent::PressEnter { .. } => chat.submit(window, cx),
                _ => {}
            },
        )
        .detach();
        self.draft = Some(draft.clone());
        draft
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(draft) = self.draft.clone() else {
            return;
        };
        let text = draft.read(cx).value().trim().to_owned();
        if text.is_empty() {
            return;
        }
        draft.update(cx, |state, cx| state.set_value("", window, cx));
        self.send(WatchTogetherIntent::ChatSend { text }, cx);
    }
}

/// Une page où la discussion se pose sur une image qui joue (le banc du lecteur compris).
fn on_video(path: &str) -> bool {
    path.starts_with("/watch/") || path == "/dev/lecture"
}

impl Render for Chat {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let on_video = on_video(&route::current(cx).path);
        let skin = Skin::new(on_video);
        let Some(view) = self.view.clone() else {
            return div().into_any_element();
        };
        // Sur `/watch/*`, le chat s'efface avec les commandes du lecteur et revient avec elles
        // (`ChatOverlay.tsx` : opacité 0, clics coupés) ; effacé, il n'est pas dessiné du tout.
        let hidden = on_video && !playback::player_controls_visible();
        if hidden != self.hidden {
            self.hidden = hidden;
            self.shown += usize::from(!hidden);
        }
        hold::report(self, hidden, window, cx);
        // La pile des bulles (`wt/bubbles/`) : ce qu'on envoie s'y voit aussi, panneau ouvert (L-5 du
        // 04/12, retours du 05/12), posée d'après la place réelle du chat, sans rien saisir du pointeur.
        let layers = floating::layers(&view, &skin, self, window, cx);
        // Dans la salle, la discussion est dans la page ; fermée sur la vidéo, c'est le bouton du lecteur qui
        // l'ouvre.
        let inline = super::page::shown(cx);
        if hidden || inline || (on_video && !view.open) {
            return div().absolute().size_full().children(layers).into_any_element();
        }
        let body = if view.open {
            self.room = f32::from(self.place.size.width) - 36.0;
            let draft = self.draft(window, cx);
            let picker = self.picker(&skin, window, cx);
            self.panel(&view, &skin, &draft, picker, cx).into_any_element()
        } else {
            floating::bubble(view.unread, &skin, cx).into_any_element()
        };
        div()
            .absolute()
            .size_full()
            .children(layers)
            .child(
                // La bulle ou le panneau flotte sur la page : il arrête le clic et le survol (H-29).
                hold::watched(div().floats())
                    .absolute()
                    .bottom(px(BOTTOM) - self.place.offset.y)
                    .right(px(RIGHT) - self.place.offset.x)
                    .flex()
                    .flex_col()
                    .items_end()
                    .child(body),
            )
            .children(self.capture(cx))
            .with_animation(
                ("wt-chat-shown", self.shown),
                Animation::new(Duration::from_millis(200)).with_easing(theme::ease_out()),
                |layer, t| layer.opacity(t),
            )
            .into_any_element()
    }
}
