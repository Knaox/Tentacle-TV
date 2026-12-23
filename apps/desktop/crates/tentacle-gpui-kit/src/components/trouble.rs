//! LES GRANDS INCIDENTS (« Le large ne répond plus. », « Perdu en mer. ») : à gauche ce qui se passe, en
//! très grand, et quoi faire ; à droite la mascotte, éteinte quand c'est le serveur. Le même cadre pour
//! une page qui ne se charge pas (`error_state`), une fiche (`page_problem`), une adresse qui n'existe
//! pas (`not_found_body`). Seule une PAGE a ce grand écran ; une rangée, un panneau gardent leur phrase.
use std::cell::Cell;

use gpui::{AnyElement, App, Div, IntoElement, ParentElement, Pixels, SharedString, Styled, Window, canvas, div, px};
use tentacle_client::{
    OfflineAnswer, OfflineEngineAnswer, OfflineEngineIntent, OfflineIntent, OfflineStatus, RetryPhase,
};

use super::{Button, ButtonSize, ButtonVariant, TitleSize, great_mascot, spinner, title};
use crate::icons::Icon;
use crate::theme::{self, Skin};
use crate::{connectivity, engine, i18n, page, route, session};

/// Le large : le bleu-gris de « Serveur injoignable » (`pages-compte.js`, `hors-ligne`).
pub const SEA: Skin = Skin::new(240.0, 0.035, 220.0, 0.09, 0.84);
/// `grid-template-columns: 1.1fr .9fr` à côté de la colonne ; `1fr 1.05fr` seul dans la fenêtre.
pub(super) const BESIDE: f32 = 0.55;
pub(super) const ALONE: f32 = 0.488;
/// En deçà, ce n'est pas une page.
const PAGE: (f32, f32) = (520.0, 420.0);

/// La place d'un incident.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Room {
    /// Ce que le texte laisse à gauche : la colonne, si la page passe dessous.
    pub left: Pixels,
    pub width: Pixels,
    /// Jusqu'au bas de la fenêtre.
    pub height: Pixels,
    /// Ce que la mascotte prend de plus à droite, jusqu'au bord de la fenêtre.
    pub gap: Pixels,
    /// La part du texte.
    pub share: f32,
}

impl Room {
    pub fn is_page(&self) -> bool {
        self.width >= px(PAGE.0) && self.height >= px(PAGE.1)
    }
}

/// Mesure la boîte où l'on est posé, puis y dessine : un grand incident ne peut pas savoir d'avance s'il
/// remplit une page ou une rangée. Le temps de se mesurer (une image) : rien, plutôt qu'un saut.
pub(super) fn measured(
    id: &'static str,
    window: &mut Window,
    cx: &mut App,
    draw: impl FnOnce(Room, &mut Window, &mut App) -> AnyElement,
) -> Div {
    let state = window.use_keyed_state(id, cx, |_, _| None::<Room>);
    let known = *state.read(cx);
    let probe = canvas(
        move |bounds, window, cx| {
            let viewport = window.viewport_size();
            let left = (page::place().left - bounds.left()).max(px(0.0));
            let now = Room {
                left,
                width: (bounds.size.width - left).round(),
                height: (viewport.height - bounds.top()).round(),
                gap: (viewport.width - bounds.right()).max(px(0.0)).round(),
                share: BESIDE,
            };
            // Une page qui défile ne change pas de taille : seule sa largeur compte, une fois mesurée.
            if known.is_none_or(|known| known.width != now.width) {
                state.update(cx, |state, cx| {
                    *state = Some(now);
                    cx.notify();
                });
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .w_full()
    .h(px(1.0));
    let body = known.map(|room| draw(room, window, cx));
    div().relative().size_full().child(probe).children(body)
}
/// Les titres gardés sur cet appareil, lisibles sans serveur.
const ON_DEVICE: &str = "/on-device";

/// Ce que l'écran dit.
pub(super) struct Trouble {
    pub title: SharedString,
    /// Pourquoi, et que faire : une phrase par ligne.
    pub lines: Vec<String>,
    pub actions: Vec<AnyElement>,
    /// Sous les gestes (les détails d'une fiche en panne).
    pub below: Option<AnyElement>,
    /// Le serveur : la mascotte s'éteint.
    pub dimmed: bool,
}

thread_local! {
    /// La navigation où une panne se dit déjà sur toute la page.
    static TOLD: Cell<Option<u64>> = const { Cell::new(None) };
}

/// La page affichée dit-elle déjà, en très grand, que le serveur se tait ? Le message de passage hors ligne
/// ne le répète pas par-dessus.
pub fn silence_told(cx: &App) -> bool {
    TOLD.get() == Some(route::generation(cx))
}

/// Le corps d'un titre : `clamp(66px, 9.4vw, 156px)` à côté de la colonne, celui d'un film sinon.
fn title_points(share: f32, window: &Window) -> Pixels {
    if share == BESIDE {
        (window.viewport_size().width * 0.094).clamp(px(66.0), px(156.0))
    } else {
        theme::title(TitleSize::D0, window).size
    }
}

/// L'écran, dans cette place.
pub(super) fn scene(trouble: Trouble, room: Room, window: &Window, cx: &App) -> Div {
    if trouble.dimmed && page::speaks() {
        TOLD.set(Some(route::generation(cx)));
    }
    let p = theme::palette();
    let Room { width, height, gap, .. } = room;
    let left = width * room.share;
    let words = div()
        .w(left)
        .h_full()
        .pr(px(24.0))
        .flex()
        .flex_col()
        .justify_center()
        .gap(px(20.0))
        .child(
            title(trouble.title, TitleSize::D0)
                .points(title_points(room.share, window))
                .max_width(left - px(24.0))
                .lines(3),
        )
        .child(
            div()
                .max_w(px(480.0))
                .flex()
                .flex_col()
                .gap(px(2.0))
                .text_size(px(17.0))
                .line_height(px(26.0))
                .text_color(p.text_secondary)
                .children(trouble.lines),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(10.0))
                .children(trouble.actions),
        )
        .children(trouble.below);
    div()
        .relative()
        .ml(room.left)
        .w(width)
        .h(height)
        .text_color(p.text_primary)
        .child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .left(left)
                .right(-gap)
                .child(great_mascot().dimmed(trouble.dimmed)),
        )
        .child(words)
}

/// Le serveur (ou Jellyfin derrière lui) est-il muet, d'après la cause que la règle commune a trouvée ?
pub(super) fn is_silence(reason_key: &str) -> bool {
    matches!(
        reason_key,
        "errors:reasonServerUnreachable"
            | "errors:reasonServerTimeout"
            | "errors:reasonJellyfinUnreachable"
            | "errors:reasonDeviceOffline"
    )
}

/// À côté de « Réessayer » : l'attente de l'essai que mène le moteur, puis « toujours pas ».
pub fn retry_note(phase: Option<RetryPhase>) -> Option<Div> {
    let p = theme::palette();
    let line = div()
        .flex()
        .items_center()
        .gap(px(10.0))
        .text_size(px(15.0))
        .line_height(px(22.0))
        .text_color(p.text_secondary);
    Some(match phase? {
        RetryPhase::Checking => line
            .child(spinner("trouble-checking", px(18.0), p.accent))
            .child(i18n::tr("mue:trouble.checking")),
        RetryPhase::StillOffline => line.child(i18n::tr("mue:trouble.stillOffline")),
    })
}

/// « Réessayer » d'une page : l'essai du moteur, et la page demandée de nouveau.
pub(super) fn retry_button(id: &'static str, cx: &App) -> AnyElement {
    Button::new(id, i18n::tr("mue:trouble.retry"))
        .variant(ButtonVariant::Soft)
        .size(ButtonSize::Large)
        .icon(Icon::ArrowClockwiseBold)
        .disabled(connectivity::retrying(cx))
        .on_click(|_, _, cx| {
            connectivity::retry(cx);
            let here = route::current(cx).address();
            route::replace(here, cx);
        })
        .into_any_element()
}

/// « Le large ne répond plus. » pour une page qui n'a RIEN d'autre à montrer pendant une panne (le
/// catalogue de l'appareil, vide) : les mêmes mots et le même « Réessayer » qu'une page en échec.
pub fn server_silent(window: &mut Window, cx: &mut App) -> Div {
    measured("server-silent-room", window, cx, |room, window, cx| {
        theme::film::show_skin(SEA, cx);
        let mut actions = vec![retry_button("trouble.retry", cx)];
        actions.extend(retry_note(connectivity::retry_phase(cx)).map(IntoElement::into_any_element));
        let mut lines = vec![i18n::tr("mue:trouble.unreachable")];
        if connectivity::auto_episode(cx).is_some() {
            lines.push(i18n::tr("mue:trouble.retrying"));
        }
        let trouble = Trouble {
            title: i18n::tr("mue:trouble.seaSilent").into(),
            lines,
            actions,
            below: None,
            dimmed: true,
        };
        scene(trouble, room, window, cx).into_any_element()
    })
}

/// Combien de titres l'appareil garde ENTIERS, lus une fois quand l'écran paraît.
pub(super) struct Kept(pub Option<usize>);

impl Kept {
    pub fn read(cx: &mut gpui::Context<Self>) -> Self {
        // Le hors ligne appartient au compte de l'appareil : une séance de profil n'en voit rien.
        let allowed = engine::is_installed(cx)
            && session::view(cx).is_some()
            && session::profile_session(cx).is_none()
            && route::knows(ON_DEVICE, cx);
        if allowed {
            let client = engine::client(cx);
            cx.spawn(async move |kept, cx| {
                let intent = OfflineIntent::Engine(Box::new(OfflineEngineIntent::List));
                let Ok(OfflineAnswer::Engine(answer)) = client.ask(intent).await else {
                    return;
                };
                if let OfflineEngineAnswer::List(entries) = *answer {
                    let whole = entries
                        .iter()
                        .filter(|entry| entry.file.status == OfflineStatus::Complete);
                    let count = whole.count();
                    let _ = kept.update(cx, |kept, cx| {
                        kept.0 = Some(count);
                        cx.notify();
                    });
                }
            })
            .detach();
        }
        Self(None)
    }

    /// Ce que la page en dit, et le geste qui y mène ; rien s'il n'y a rien.
    pub fn offer(&self) -> Option<(String, AnyElement)> {
        let count = self.0.filter(|count| *count > 0)?;
        let button = Button::new("trouble.see-here", i18n::tr("mue:trouble.seeHere"))
            .variant(ButtonVariant::Solid)
            .size(ButtonSize::Large)
            .icon(Icon::DownloadSimpleFill)
            .on_click(|_, _, cx| route::navigate(ON_DEVICE, cx));
        Some((
            i18n::tr_with("mue:trouble.here", &[("count", count.to_string())]),
            button.into_any_element(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_is_not_a_page() {
        let room = |width: f32, height: f32| Room {
            left: px(0.0),
            width: px(width),
            height: px(height),
            gap: px(0.0),
            share: BESIDE,
        };
        assert!(room(1180.0, 900.0).is_page() && room(816.0, 540.0).is_page());
        assert!(!room(1180.0, 260.0).is_page() && !room(320.0, 900.0).is_page());
    }

    #[test]
    fn only_a_silent_server_is_the_open_sea() {
        assert!(is_silence("errors:reasonServerUnreachable") && is_silence("errors:reasonJellyfinUnreachable"));
        assert!(!is_silence("errors:reasonItemNotFound") && !is_silence("errors:reasonSessionExpired"));
    }
}
