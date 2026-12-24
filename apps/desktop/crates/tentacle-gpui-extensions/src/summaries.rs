//! LES RÉSUMÉS des titres que les cases montrent : une case n'en dit pas, le contrat `titles` d'une extension si
//! (`state.overview`). Demandé au premier survol d'un titre, une fois, gardé pour la séance : la carte qui s'ouvre
//! l'a le temps de s'ouvrir. Sans extension qui le sache : rien, et la carte s'en passe.
use std::collections::HashMap;

use gpui::{App, Global};
use tentacle_client::{ExtensionsAnswer, ExtensionsIntent, RemoteAnswer, RemoteIntent};
use tentacle_gpui_kit::{engine, i18n};

/// Par titre (« movie:603 ») : son résumé ; `None` : demandé, rien à dire.
#[derive(Default)]
struct Summaries(HashMap<String, Option<String>>);

impl Global for Summaries {}

pub fn of(title: Option<&str>, cx: &App) -> Option<String> {
    cx.try_global::<Summaries>()?.0.get(title?).cloned().flatten()
}

/// Le demande s'il n'est pas connu ; la vue se redessine à son arrivée.
pub fn want(title: Option<&str>, cx: &mut App) {
    let Some(title) = title.map(str::to_owned).filter(|_| engine::is_installed(cx)) else {
        return;
    };
    if cx.default_global::<Summaries>().0.contains_key(&title) {
        return;
    }
    cx.default_global::<Summaries>().0.insert(title.clone(), None);
    let client = engine::client(cx);
    let lang = i18n::current_lang().code().to_owned();
    cx.spawn(async move |cx| {
        let intent = ExtensionsIntent::Remote(RemoteIntent::TitleStates {
            keys: vec![title.clone()],
            lang,
        });
        let Ok(ExtensionsAnswer::Remote(RemoteAnswer::TitleStates(mut states))) = client.ask(intent).await else {
            return;
        };
        let Some(text) = states.remove(&title).and_then(|state| state.overview) else {
            return;
        };
        cx.update(|cx| {
            cx.default_global::<Summaries>().0.insert(title, Some(text));
            cx.refresh_windows();
        });
    })
    .detach();
}
