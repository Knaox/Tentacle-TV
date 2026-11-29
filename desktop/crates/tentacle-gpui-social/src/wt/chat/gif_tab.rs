//! L'onglet « GIF » du sélecteur (`GifTab.tsx`, `useGifSearch.ts`, `chatPicker.css`) : la recherche
//! (attendue 350 ms après la dernière frappe ; vide, les tendances), puis la grille à deux colonnes
//! des petits GIF de Klipy, servis par le relais du serveur (`watchTogether.chatGifs`). Un clic
//! ENVOIE le GIF tout de suite (comme un emoji), sans fermer le sélecteur ; la vignette envoyée garde
//! un anneau 700 ms. La grille d'avant reste affichée pendant la frappe. Un serveur sans clé Klipy :
//! l'avis « non disponible ».
use std::time::Duration;

use gpui::{
    AppContext, Context, Div, Entity, InteractiveElement, ParentElement, SharedString, StatefulInteractiveElement,
    Styled, Window, div, prelude::FluentBuilder, px, size,
};
use tentacle_client::{WatchTogetherAnswer, WatchTogetherIntent, WtGifItem, WtGifRef, WtGifsPayload};
use tentacle_gpui_kit::components::{Field, FieldLook, InputEvent, InputState};
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::{engine, i18n, t, theme};

use super::{Chat, Skin};

const DEBOUNCE: Duration = Duration::from_millis(350);
const SENT_RING: Duration = Duration::from_millis(700);
const GAP: f32 = 6.0;

/// L'état de l'onglet : la requête attendue, la dernière réponse, la vignette envoyée.
#[derive(Default)]
pub(super) struct Gifs {
    input: Option<Entity<InputState>>,
    serial: usize,
    asked: bool,
    payload: Option<WtGifsPayload>,
    sent: Option<String>,
    sent_serial: usize,
}

impl Chat {
    /// Le champ de recherche, créé une fois ; la première vue de l'onglet demande les tendances.
    pub(super) fn gif_input(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Entity<InputState> {
        if let Some(input) = &self.gifs.input {
            return input.clone();
        }
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(t!("watchTogether:gifSearchPlaceholder")));
        cx.subscribe_in(&input, window, |chat, _, event: &InputEvent, _, cx| {
            if matches!(event, InputEvent::Change) {
                chat.gif_search(DEBOUNCE, cx);
            }
        })
        .detach();
        self.gifs.input = Some(input.clone());
        input
    }

    /// Cherche après `wait` (rien ne part si une frappe suit) ; la grille d'avant reste.
    fn gif_search(&mut self, wait: Duration, cx: &mut Context<Self>) {
        self.gifs.serial += 1;
        self.gifs.asked = true;
        let serial = self.gifs.serial;
        let query: String = self
            .gifs
            .input
            .as_ref()
            .map(|input| input.read(cx).value().trim().chars().take(100).collect())
            .unwrap_or_default();
        let language = i18n::current_lang().code().to_owned();
        let client = engine::client(cx);
        cx.spawn(async move |chat, cx| {
            if !wait.is_zero() {
                cx.background_executor().timer(wait).await;
            }
            if chat.read_with(cx, |chat, _| chat.gifs.serial != serial).unwrap_or(true) {
                return;
            }
            let answer = client.ask(WatchTogetherIntent::ChatGifs { query, language }).await;
            let _ = chat.update(cx, |chat, cx| {
                if chat.gifs.serial != serial {
                    return;
                }
                chat.gifs.payload = Some(match answer {
                    Ok(WatchTogetherAnswer::ChatGifs(payload)) => payload,
                    _ => WtGifsPayload::default(),
                });
                cx.notify();
            });
        })
        .detach();
    }

    /// Envoie le GIF ; refusé par le débit : « Doucement… », rien ne part.
    fn send_gif(&mut self, gif: &WtGifItem, cx: &mut Context<Self>) {
        let intent = WatchTogetherIntent::ChatGif {
            gif: WtGifRef {
                url: gif.url.clone(),
                w: (gif.w > 0.0).then_some(gif.w),
                h: (gif.h > 0.0).then_some(gif.h),
            },
        };
        let id = gif.id.clone();
        let client = engine::client(cx);
        cx.spawn(async move |chat, cx| {
            let sent = matches!(client.ask(intent).await, Ok(WatchTogetherAnswer::ChatGif(true)));
            let _ = chat.update(cx, |chat, cx| {
                if !sent {
                    chat.refuse(cx);
                    return;
                }
                chat.gifs.sent_serial += 1;
                let serial = chat.gifs.sent_serial;
                chat.gifs.sent = Some(id);
                cx.notify();
                cx.spawn(async move |chat, cx| {
                    cx.background_executor().timer(SENT_RING).await;
                    let _ = chat.update(cx, |chat, cx| {
                        if chat.gifs.sent_serial == serial {
                            chat.gifs.sent = None;
                            cx.notify();
                        }
                    });
                })
                .detach();
            });
        })
        .detach();
    }

    /// Le corps de l'onglet sous les onglets : champ, grille (ou l'avis), attribution.
    pub(super) fn gif_tab(&mut self, skin: &Skin, width: f32, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let input = self.gif_input(window, cx);
        if !self.gifs.asked {
            self.gif_search(Duration::ZERO, cx);
        }
        let note = |strong: Option<String>, text: String| {
            div()
                .pt(px(28.0))
                .px(px(16.0))
                .text_center()
                .text_size(px(12.0))
                .line_height(px(17.0))
                .text_color(skin.fg3)
                .children(strong.map(|strong| {
                    div()
                        .mb(px(4.0))
                        .font_weight(theme::WEIGHT_SEMIBOLD)
                        .text_color(skin.fg2)
                        .child(strong)
                }))
                .child(text)
        };
        let cell_w = ((width - 16.0 - GAP) / 2.0).max(40.0);
        let body = match &self.gifs.payload {
            Some(payload) if !payload.configured => {
                return div().flex_1().child(note(
                    Some(t!("watchTogether:gifNotConfigured")),
                    t!("watchTogether:gifNotConfiguredHint"),
                ));
            }
            None => self.gif_skeleton(skin, cell_w),
            Some(payload) if payload.error => note(None, t!("watchTogether:gifError")),
            Some(payload) if payload.results.is_empty() => note(None, t!("watchTogether:gifNoResults")),
            Some(payload) => self.gif_grid(&payload.results.clone(), skin, cell_w, cx),
        };
        div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex_none()
                    .px(px(8.0))
                    .pb(px(6.0))
                    .child(Field::new(&input).look(FieldLook {
                        fill: skin.fill,
                        edge: gpui::Rgba { a: 0.0, ..skin.fill },
                        accent: skin.accent,
                        ink: skin.fg,
                    })),
            )
            .child(
                div()
                    .id("wt-gif-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px(px(8.0))
                    .pb(px(8.0))
                    .child(body),
            )
            .child(
                div()
                    .flex_none()
                    .px(px(8.0))
                    .pb(px(4.0))
                    .text_right()
                    .text_size(px(10.0))
                    .text_color(skin.fg3)
                    .child(t!("watchTogether:gifAttribution")),
            )
    }

    fn gif_skeleton(&self, skin: &Skin, cell_w: f32) -> Div {
        let mut grid = div().flex().flex_wrap().gap(px(GAP));
        for _ in 0..6 {
            grid = grid.child(div().w(px(cell_w)).h(px(80.0)).rounded(theme::RADIUS_MD).bg(skin.fill));
        }
        grid
    }

    fn gif_grid(&self, gifs: &[WtGifItem], skin: &Skin, cell_w: f32, cx: &mut Context<Self>) -> Div {
        let mut grid = div().flex().flex_col().gap(px(GAP));
        for pair in gifs.chunks(2) {
            let mut line = div().flex().items_start().gap(px(GAP));
            for gif in pair {
                let height = if gif.w > 0.0 && gif.h > 0.0 {
                    cell_w * (gif.h / gif.w) as f32
                } else {
                    80.0
                };
                let sent = self.gifs.sent.as_deref() == Some(gif.id.as_str());
                let ring = if sent { skin.accent } else { skin.fg3 };
                let picked = gif.clone();
                line = line.child(
                    div()
                        .id(SharedString::from(format!("wt-gif-{}", gif.id)))
                        .w(px(cell_w))
                        .h(px(height))
                        .rounded(theme::RADIUS_MD)
                        .bg(skin.fill)
                        .cursor_pointer()
                        .when(sent, |cell| cell.border_2().border_color(ring))
                        .when(!sent, |cell| {
                            cell.hover(move |style| style.border_1().border_color(ring))
                        })
                        .child(
                            ImageBox::new(SharedString::from(gif.url.clone()), Some(gif.url.clone()))
                                .display_size(size(px(cell_w), px(height)))
                                .rounded(theme::RADIUS_MD)
                                .placeholder(Placeholder::None),
                        )
                        .on_click(cx.listener(move |chat, _, _, cx| chat.send_gif(&picked, cx))),
                );
            }
            grid = grid.child(line);
        }
        grid
    }
}
