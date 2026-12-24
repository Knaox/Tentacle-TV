//! La RÉDACTION d'un message (`MessageComposer.tsx`) à une session — ou à tout un groupe Watch
//! Together — dans la modale du kit (560) : le destinataire sous le titre, un titre facultatif (100),
//! le message (1 000, compté), la durée d'un geste (jusqu'à fermeture par défaut, 10 s, 30 s, 1 min)
//! ou, vers le chat d'un groupe (`sessions.groupChat`), la phrase du chat ; l'APERÇU ; ⌘↵ envoie ;
//! un échec se dit ici, le texte n'est pas perdu.
use gpui::{
    App, AppContext, Context, Div, Entity, FontWeight, InteractiveElement, IntoElement, KeyDownEvent, ParentElement,
    Render, StatefulInteractiveElement, Styled, WeakEntity, Window, div, prelude::FluentBuilder, px,
};
use tentacle_gpui_kit::components::{Button, ButtonVariant, Field, InputState, TextArea, TextAreaState, modal};
use tentacle_gpui_kit::theme::{self, TextScaleExt};
use tentacle_gpui_kit::{Icon, icon, t};

use super::SessionsPage;

const TEXT_MAX: usize = 1_000;
const HEADER_MAX: usize = 100;
const DURATIONS: [(Option<u32>, &str); 4] = [
    (None, "sessions:durationUntilClosed"),
    (Some(10_000), "sessions:duration10"),
    (Some(30_000), "sessions:duration30"),
    (Some(60_000), "sessions:duration60"),
];

/// À qui l'on écrit.
#[derive(Clone)]
pub enum Recipient {
    /// Une session : son identifiant, le nom du compte, « Application · Appareil ».
    Session { id: String, name: String, where_: String },
    /// Une salle : son identifiant, ses membres, et si le message entre dans son chat.
    Group {
        id: String,
        names: Vec<String>,
        to_chat: bool,
    },
}

impl Recipient {
    pub fn id(&self) -> &str {
        match self {
            Self::Session { id, .. } | Self::Group { id, .. } => id,
        }
    }
}

pub struct Composer {
    page: WeakEntity<SessionsPage>,
    pub(super) recipient: Recipient,
    header: Entity<InputState>,
    text: Entity<TextAreaState>,
    duration: Option<u32>,
    pub(super) pending: bool,
    pub(super) failed: bool,
}

pub fn open(page: WeakEntity<SessionsPage>, recipient: Recipient, cx: &mut App) {
    modal::open(cx, 560.0, move |window, cx| {
        let view = cx.new(|cx| Composer {
            page: page.clone(),
            recipient,
            header: cx.new(|cx| InputState::new(window, cx)),
            text: cx.new(|cx| TextAreaState::new(window, cx).auto_grow(3, 10)),
            duration: None,
            pending: false,
            failed: false,
        });
        let _ = page.update(cx, |page, _| page.composer = Some(view.downgrade()));
        view.into()
    });
}

impl Composer {
    fn send(&mut self, cx: &mut Context<Self>) {
        let text: String = self.text.read(cx).value().trim().chars().take(TEXT_MAX).collect();
        if text.is_empty() || self.pending {
            return;
        }
        let header: String = self.header.read(cx).value().trim().chars().take(HEADER_MAX).collect();
        let to_chat = matches!(self.recipient, Recipient::Group { to_chat: true, .. });
        let timeout = if to_chat { None } else { self.duration };
        self.pending = true;
        self.failed = false;
        let recipient = self.recipient.clone();
        let _ = self
            .page
            .update(cx, |page, cx| page.send_message(recipient, header, text, timeout, cx));
        cx.notify();
    }

    fn title(&self) -> String {
        match &self.recipient {
            Recipient::Session { name, .. } => t!("sessions:composerTitle", name = name.clone()),
            Recipient::Group { .. } => t!("sessions:composerGroupTitle"),
        }
    }

    fn subtitle(&self) -> String {
        match &self.recipient {
            Recipient::Session { where_, .. } => where_.clone(),
            Recipient::Group { names, .. } => {
                format!("{} · {}", t!("sessions:groupOf", count = names.len()), names.join(", "))
            }
        }
    }
}

fn label(text: String) -> Div {
    div()
        .mb(px(6.0))
        .text_size(px(12.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme::palette().text_tertiary)
        .child(text)
}

impl Render for Composer {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let header = self.header.read(cx).value().trim().to_owned();
        let text = self.text.read(cx).value().to_string();
        let empty = text.trim().is_empty();
        let to_chat = matches!(self.recipient, Recipient::Group { to_chat: true, .. });
        let preview_for = match &self.recipient {
            Recipient::Session { name, .. } => t!("sessions:composerPreviewFor", name = name.clone()),
            Recipient::Group { .. } => t!("sessions:composerPreview"),
        };
        let mut durations = div().flex().flex_wrap().gap(px(8.0));
        for (index, (value, key)) in DURATIONS.into_iter().enumerate() {
            let on = self.duration == value;
            durations = durations.child(
                div()
                    .id(("composer-duration", index))
                    .h(px(36.0))
                    .px(px(14.0))
                    .flex()
                    .items_center()
                    .rounded(theme::RADIUS_PILL)
                    .text_size(px(13.0))
                    .font_weight(FontWeight::MEDIUM)
                    .cursor_pointer()
                    .when(on, |pill| {
                        pill.bg(p.accent_soft)
                            .text_color(p.text_primary)
                            .border(px(1.5))
                            .border_color(p.accent)
                    })
                    .when(!on, |pill| {
                        pill.bg(p.fill_subtle)
                            .text_color(p.text_secondary)
                            .hover(|style| style.bg(theme::palette().fill_soft))
                    })
                    .child(t!(key))
                    .on_click(cx.listener(move |composer, _, _, cx| {
                        composer.duration = value;
                        cx.notify();
                    })),
            );
        }
        // L'aperçu : le bandeau tel que la personne le verra (ou la note du chat).
        let preview = super::preview::preview(&header, &text, to_chat, self.duration, &DURATIONS);
        let close = div()
            .id("composer-close")
            .size(px(32.0))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_PILL)
            .cursor_pointer()
            .hover(|style| style.bg(theme::palette().fill_subtle))
            .child(icon(Icon::X, px(16.0), p.text_secondary))
            .on_click(|_, _, cx: &mut App| modal::close(cx));
        let send = Button::new(
            "composer-send",
            if self.pending {
                t!("sessions:sending")
            } else {
                t!("sessions:send")
            },
        )
        .icon(if self.pending {
            Icon::CircleNotchBold
        } else {
            Icon::PaperPlaneTilt
        })
        .variant(ButtonVariant::Solid)
        .disabled(empty)
        .on_click(cx.listener(|composer, _, _, cx| composer.send(cx)));
        div()
            .on_key_down(cx.listener(|composer, event: &KeyDownEvent, _, cx| {
                let keys = &event.keystroke;
                if keys.key == "enter" && (keys.modifiers.platform || keys.modifiers.control) {
                    cx.stop_propagation();
                    composer.send(cx);
                }
            }))
            .child(
                div()
                    .flex()
                    .items_start()
                    .justify_between()
                    .gap(px(12.0))
                    .border_b_1()
                    .border_color(p.border_subtle)
                    .px(px(24.0))
                    .py(px(16.0))
                    .child(
                        div()
                            .min_w_0()
                            .child(
                                div()
                                    .text_scale(theme::title_at(theme::TitleSize::D3, px(1440.0)))
                                    .text_color(p.text_primary)
                                    .child(self.title()),
                            )
                            .child(
                                div()
                                    .mt(px(4.0))
                                    .truncate()
                                    .text_size(px(13.0))
                                    .text_color(p.text_tertiary)
                                    .child(self.subtitle()),
                            ),
                    )
                    .child(close),
            )
            .child(
                div()
                    .px(px(24.0))
                    .pt(px(20.0))
                    .pb(px(24.0))
                    .flex()
                    .flex_col()
                    .gap(px(16.0))
                    .child(
                        div()
                            .child(label(t!("sessions:composerHeader")))
                            .child(Field::new(&self.header)),
                    )
                    .child(
                        div()
                            .child(label(t!("sessions:composerText")))
                            .child(TextArea::new(&self.text))
                            .child(
                                div()
                                    .mt(px(4.0))
                                    .flex()
                                    .justify_end()
                                    .text_size(px(12.0))
                                    .text_color(p.text_tertiary)
                                    .child(format!("{} / {TEXT_MAX}", text.chars().count())),
                            ),
                    )
                    .child(if to_chat {
                        div()
                            .text_size(px(14.0))
                            .text_color(p.text_tertiary)
                            .child(t!("sessions:composerChatHint"))
                    } else {
                        div().child(label(t!("sessions:composerDuration"))).child(durations)
                    })
                    .child(div().child(label(preview_for)).child(preview))
                    .when(self.failed, |form| {
                        form.child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .rounded(theme::RADIUS_LG)
                                .bg(p.status_error_bg)
                                .px(px(12.0))
                                .py(px(8.0))
                                .text_size(px(14.0))
                                .text_color(p.status_error_fg)
                                .child(icon(Icon::WarningCircleBold, px(16.0), p.status_error_fg))
                                .child(t!("sessions:composerFailed")),
                        )
                    })
                    .child(
                        div()
                            .pt(px(4.0))
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .mr_auto()
                                    .text_size(px(12.0))
                                    .text_color(p.text_tertiary)
                                    .child(t!("sessions:composerShortcut", keys = "⌘ ↵")),
                            )
                            .child(
                                Button::new("composer-cancel", t!("sessions:cancel"))
                                    .variant(ButtonVariant::Soft)
                                    .on_click(|_, _, cx| modal::close(cx)),
                            )
                            .child(send),
                    ),
            )
    }
}
