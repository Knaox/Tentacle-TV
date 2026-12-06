//! Le CHAT du groupe (`ChatRoot`, `ChatOverlay`) : tant qu'on est dans un groupe, sur TOUTES les
//! pages, une bulle en bas à droite (le point des non-lus) qui s'ouvre en panneau — l'en-tête, le
//! fil rangé en suites, « X est en train d'écrire », les réactions d'un clic et le champ. Les aperçus
//! des messages reçus (panneau fermé) et les réactions en rafale — celles de CHACUN, les siennes
//! comprises, panneau ouvert comme fermé, commandes du lecteur affichées ou non (L-5 ; `ReactionLayer`
//! du web vit hors de `ChatOverlay`). Tout vient du moteur
//! (`watchTogether.chatView`, l'évènement `chat`) : suites, non-lus, rafales, débit.
//! Le panneau se déplace et se redimensionne (`placement.rs`) ; le sélecteur a ses emojis et ses GIF.
//! Un message de l'administration est une note sur toute la largeur du fil (`admin_note.rs`).
//! Sur `/watch/*`, il s'efface avec les commandes du lecteur (`playback::player_controls_visible`).
//! Écart : le fondu de sortie est immédiat. L'activité dans le chat retient les commandes (`hold.rs`).
mod admin_note;
mod composer;
mod demo;
mod emoji_data;
pub(in crate::wt) mod floating;
mod gif_tab;
mod hold;
mod picker;
mod placement;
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
use tentacle_gpui_kit::{engine, layers, playback, route, t, theme};

use skin::Skin;
use tentacle_gpui_kit::components::Floats as _;

/// La place du chat : `bottom-40 right-6`.
const BOTTOM: f32 = 160.0;
const RIGHT: f32 = 24.0;
/// La taille du panneau (`WT_CHAT_PANEL_DEFAULT`).
const PANEL_W: f32 = 320.0;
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
        let in_group = chat.read(cx).view.as_ref().is_some_and(|view| view.group_id.is_some());
        in_group.then(|| chat.clone().into_any_element())
    });
}

/// Échap ferme le sélecteur d'emojis (`ReactionPicker` : Échap = `onClose`).
pub(super) fn close_picker(cx: &mut App) {
    let Some(chat) = cx.try_global::<ChatHandle>().map(|handle| handle.0.clone()) else {
        return;
    };
    chat.update(cx, |chat, cx| {
        if chat.picker_open {
            chat.picker_open = false;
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
                chat.view = Some((**view).clone());
                cx.notify();
                cx.refresh_windows();
            }
        }));
        let client = engine::client(cx);
        cx.spawn(async move |chat, cx| {
            if let Ok(WatchTogetherAnswer::ChatView(view)) = client.ask(WatchTogetherIntent::ChatView).await {
                let _ = chat.update(cx, |chat, cx| {
                    chat.view = Some(*view);
                    cx.notify();
                    cx.refresh_windows();
                });
            }
        })
        .detach();
    });
}

impl Chat {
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

impl Render for Chat {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let on_video = route::current(cx).path.starts_with("/watch/");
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
        // L-5 (04/12, « je ne vois pas les emojis ou les GIF que j'envoie ») : les rafales ne se
        // dessinaient que panneau FERMÉ — or on réagit depuis le panneau ouvert. Elles se posent sous
        // lui (`bottom-24` contre `bottom-40`), sans rien saisir du pointeur.
        let layers = floating::layers(&view, &skin, self, window, cx);
        if hidden {
            return div().absolute().size_full().children(layers).into_any_element();
        }
        let draft = self.draft(window, cx);
        let body = if view.open {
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
