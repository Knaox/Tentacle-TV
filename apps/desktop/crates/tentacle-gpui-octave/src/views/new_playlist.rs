//! « Nouvelle playlist » — `NewPlaylist` de `views/PlaylistsView.tsx` : le bouton `.octave-solid`
//! (40 px, pilule, `--cta-primary-*`), puis le champ (« Nom de la playlist », 120 caractères au
//! plus), « Créer » et « Annuler ». Créée, la playlist s'ouvre ; un refus le dit.

use gpui::{AnyElement, App, Context, Entity, Window, div, prelude::*, px};
use gpui_base::input::{InputEvent, InputState};
use tentacle_client::MusicCall;
use tentacle_gpui_kit::components::Field;
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{components, engine, route, t};

use crate::data::music;
use crate::paths;

/// L'état du formulaire, tenu par la vue des playlists.
pub struct NewPlaylist {
    pub open: bool,
    /// Ouvert à l'instant : le champ prend le focus au rendu suivant (`autoFocus`).
    pub focus_pending: bool,
    pub input: Entity<InputState>,
    pub busy: bool,
}

impl NewPlaylist {
    pub fn new<V: 'static>(window: &mut Window, cx: &mut Context<V>) -> (Self, gpui::Subscription) {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(t!("music:playlist.namePlaceholder")));
        let watch = cx.subscribe_in(&input, window, |_, state, event: &InputEvent, _, cx| {
            if let InputEvent::PressEnter { .. } = event {
                create(state.read(cx).value().to_string(), cx);
            }
        });
        (
            Self {
                open: false,
                focus_pending: false,
                input,
                busy: false,
            },
            watch,
        )
    }
}

/// Crée la playlist, puis l'ouvre.
pub fn create(name: String, cx: &mut App) {
    let name: String = name.trim().chars().take(120).collect();
    if name.is_empty() {
        return;
    }
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let created = music::music(
            &client,
            MusicCall::CreatePlaylist {
                name,
                item_ids: Vec::new(),
            },
        )
        .await;
        cx.update(|cx| {
            match created
                .ok()
                .and_then(|value| value.get("jellyfinId")?.as_str().map(str::to_owned))
            {
                Some(id) => {
                    engine::invalidate(cx, &engine::QueryKey::new("octave.playlists", &()));
                    route::navigate(paths::playlist(&id), cx);
                }
                None => components::toast::failed(cx, t!("music:refusal.failed")),
            }
        });
    })
    .detach();
}

/// `.octave-solid` : une pilule de 40 px à l'encre d'action principale.
fn solid(id: &'static str, enabled: bool) -> gpui::Stateful<gpui::Div> {
    let p = theme::palette();
    let button = div()
        .id(id)
        .flex()
        .h_10()
        .items_center()
        .gap_2()
        .rounded_full()
        .px_5()
        .text_sm()
        .font_weight(WEIGHT_SEMIBOLD)
        .bg(p.cta_primary_bg)
        .text_color(p.cta_primary_fg);
    if enabled {
        button
            .cursor_pointer()
            .hover(move |style| style.bg(p.cta_primary_bg_hover))
    } else {
        button.opacity(0.5)
    }
}

/// Le bouton, ou le formulaire ouvert ; `toggle` ouvre / ferme.
pub fn render(form: &NewPlaylist, toggle: impl Fn(bool, &mut App) + 'static, cx: &App) -> AnyElement {
    let p = theme::palette();
    if !form.open {
        return solid("octave-new-playlist", true)
            .child(icon(Icon::Plus, px(16.0), p.cta_primary_fg))
            .child(t!("music:playlist.new"))
            .on_click(move |_, _, cx| toggle(true, cx))
            .into_any_element();
    }
    let value = form.input.read(cx).value().to_string();
    let ready = !value.trim().is_empty() && !form.busy;
    let toggle = std::rc::Rc::new(toggle);
    let cancel = toggle.clone();
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_2()
        .child(div().w_64().child(Field::new(&form.input)))
        .child(
            solid("octave-new-playlist-create", ready)
                .child(t!("music:playlist.create"))
                .when(ready, |button| {
                    button.on_click(move |_, _, cx| create(value.clone(), cx))
                }),
        )
        .child(
            div()
                .id("octave-new-playlist-cancel")
                .flex()
                .h_10()
                .items_center()
                .rounded_full()
                .px_3()
                .text_sm()
                .font_weight(WEIGHT_SEMIBOLD)
                .text_color(p.text_tertiary)
                .cursor_pointer()
                .hover(move |style| style.text_color(p.text_primary))
                .child(t!("music:playlist.cancel"))
                .on_click(move |_, _, cx| cancel(false, cx)),
        )
        .into_any_element()
}
