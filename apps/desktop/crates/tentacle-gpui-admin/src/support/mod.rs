//! « Un souci ? » (`/support`) : le ticket s'écrit à gauche (sa catégorie, son sujet, son message), « Vos
//! tickets » se lisent à droite, les plus récents d'abord — recherche, statut, âge ; en toucher un ouvre
//! sa fiche (`tickets/detail`). Dessous, l'aide aux bandes-annonces. Serveur seulement
//! (`community.tickets`). Le tableau à colonnes reste à l'administration (`tickets/`).
use gpui::{
    AnyView, App, AppContext, Context, Entity, IntoElement, ParentElement, Render, ScrollHandle, SharedString, Styled,
    Subscription, Window, div, prelude::*, px,
};
use tentacle_client::TicketBoard;
use tentacle_gpui_kit::components::{
    Button, ButtonSize, ButtonVariant, Chip, Field, InputEvent, InputState, TextArea, TextAreaState, TitleSize, title,
    toast,
};
use tentacle_gpui_kit::engine::{self, Resource};
use tentacle_gpui_kit::{Icon, bench, comeback, i18n, page, t, theme};

use crate::tickets::{self, compose, detail, live};

mod list;

/// `.narrow` de la maquette, et la place sous laquelle les deux colonnes se posent l'une sous l'autre.
const ROOM: f32 = 1100.0;
const STACKED: f32 = 760.0;

pub struct SupportPage {
    subject: Entity<InputState>,
    message: Entity<TextAreaState>,
    category: &'static str,
    sending: bool,
    search: Entity<InputState>,
    board: Resource<TicketBoard>,
    scroll: ScrollHandle,
    _search: Subscription,
    _live: Vec<Subscription>,
}

pub fn page(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| SupportPage::new(window, cx)).into()
}

impl SupportPage {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(t!("tickets:searchPlaceholder")));
        Self {
            subject: cx.new(|cx| InputState::new(window, cx).placeholder(t!("mueSettings:support.subject"))),
            message: cx.new(|cx| {
                TextAreaState::new(window, cx)
                    .placeholder(t!("mueSettings:support.message"))
                    .auto_grow(4, 12)
            }),
            category: "bug",
            sending: false,
            _search: cx.subscribe(&search, |view, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    view.reload(cx);
                }
            }),
            search,
            board: Resource::load(
                cx,
                |view| &mut view.board,
                |client| tickets::load(client, false, String::new()),
            ),
            scroll: page::scroll(cx),
            _live: live::observe(cx, Self::reload),
        }
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        let text = self.search.read(cx).value().to_string();
        self.board.reload(
            cx,
            |view| &mut view.board,
            move |client| tickets::load(client, false, text),
        );
    }

    /// « Envoyer » : le ticket part, le formulaire se vide, sa fiche s'ouvre.
    fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let subject = self.subject.read(cx).value().trim().to_owned();
        let body = self.message.read(cx).value().trim().to_owned();
        if subject.is_empty() || body.is_empty() || self.sending {
            return;
        }
        self.sending = true;
        cx.notify();
        let (client, category) = (engine::client(cx), self.category);
        cx.spawn_in(window, async move |view, cx| {
            let created = compose::send(client, subject, body, category).await;
            let _ = view.update_in(cx, |view, window, cx| {
                view.sending = false;
                if let Some(id) = created {
                    view.subject.update(cx, |state, cx| state.set_value("", window, cx));
                    view.message.update(cx, |state, cx| state.set_value("", window, cx));
                    toast::show(cx, t!("mueSettings:support.sent"));
                    view.reload(cx);
                    detail::open(id, false, window, cx);
                } else {
                    // Rien n'est perdu : ce qu'on a écrit reste là.
                    toast::failed(cx, t!("watchTogether:errorGeneric"));
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn form(&self, cx: &mut Context<Self>) -> gpui::Div {
        let empty = self.subject.read(cx).value().trim().is_empty() || self.message.read(cx).value().trim().is_empty();
        // Dans l'ordre de la maquette : ce qui casse d'abord, le reste en dernier.
        let order = ["bug", "feature", "account", "general"];
        let chips = order.iter().filter_map(|key| {
            let (key, name) = compose::CATEGORIES.iter().find(|(known, _)| known == key)?;
            Some(
                Chip::new(SharedString::from(format!("support-{key}")), i18n::tr(name))
                    .on(self.category == *key)
                    .on_click(cx.listener(move |view, _, _, cx| {
                        view.category = key;
                        cx.notify();
                    })),
            )
        });
        div()
            .flex()
            .flex_col()
            .gap(px(18.0))
            .child(div().flex().flex_wrap().gap(px(8.0)).children(chips))
            .child(Field::new(&self.subject).label(t!("tickets:subject")))
            .child(TextArea::new(&self.message).label(t!("tickets:message")))
            .child(
                div().mt(px(4.0)).flex().child(
                    Button::new("support-send", t!("mueSettings:support.send"))
                        .variant(ButtonVariant::Solid)
                        .size(ButtonSize::Large)
                        .icon(Icon::PaperPlaneRightFill)
                        .disabled(self.sending || empty)
                        .on_click(cx.listener(|view, _, window, cx| view.send(window, cx))),
                ),
            )
    }
}

impl Render for SupportPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        comeback::name(t!("nav:help"), cx);
        let p = theme::palette();
        let width = (page::width(window) - page::PAD_LEFT - page::PAD_RIGHT).min(px(ROOM));
        let stacked = width < px(STACKED);
        let aside = div().child(self.list(cx)).child(Self::guide());
        let gap = px(44.0);
        let form_width = if stacked { width } else { (width - gap) * (1.6 / 2.6) };
        let body = div()
            .mt(px(34.0))
            .w(width)
            .flex()
            .gap(gap)
            .when(stacked, Styled::flex_col)
            .child(self.form(cx).w(form_width).flex_none())
            .child(aside.min_w_0().when(!stacked, Styled::flex_1));
        div()
            .id("support-page")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .children(bench::probe("support.page"))
            .child(
                div()
                    .pt(page::TOP)
                    .pb(px(110.0))
                    .pl(page::PAD_LEFT)
                    .pr(page::PAD_RIGHT)
                    .child(
                        title(t!("mueSettings:support.title"), TitleSize::D1)
                            .max_width(width)
                            .lines(2)
                            .color(p.text_primary),
                    )
                    .child(
                        div()
                            .mt(px(12.0))
                            .max_w(px(640.0))
                            .text_size(px(16.0))
                            .line_height(px(24.0))
                            .text_color(p.text_secondary)
                            .child(t!("mueSettings:support.lead")),
                    )
                    .child(body),
            )
    }
}
