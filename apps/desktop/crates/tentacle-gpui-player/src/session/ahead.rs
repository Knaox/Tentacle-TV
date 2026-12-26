//! D'AVANCE : le pointeur se POSE sur « Lire » (`route::aimed`), ou le clic s'y appuie — le moteur demande déjà au
//! serveur ce que l'ouverture demanderait (`playback.aimSession`), et le garde pour elle. Ici, ce qui n'est qu'à cette
//! machine : la bibliothèque de mpv chargée du disque, et l'image de l'attente.

use std::cell::RefCell;
use std::rc::Rc;

use futures_util::FutureExt;
use futures_util::future::Shared;
use gpui::{App, Task};
use tentacle_client::{
    Client, PlaybackAnswer, PlaybackIntent, PlaybackSessionAnswer, PlaybackSessionIntent, PlaybackWatchItem,
};
use tentacle_gpui_kit::{arrival, engine, images, route};

use super::setup::{setup, target_of};
use crate::stage::WatchTarget;

type Aimed = Shared<Task<Option<Rc<PlaybackWatchItem>>>>;

thread_local! {
    /// Le dernier titre visé, et sa réponse (en route, ou là).
    static AIMED: RefCell<Option<(String, Aimed)>> = const { RefCell::new(None) };
}

pub(crate) fn install(cx: &mut App) {
    route::on_prepare(cx, "/watch/:itemId", |route, params, cx| {
        prepare(&WatchTarget::of(route, params), cx);
    });
}

fn prepare(target: &WatchTarget, cx: &mut App) {
    if !engine::is_installed(cx) {
        return;
    }
    // La bibliothèque de mpv se charge du disque à la première lecture du lancement (60 à 80 ms) : pas pendant le clic.
    cx.background_executor()
        .spawn(async { crate::video::warm::warm() })
        .detach();
    let client = engine::client(cx);
    let intent = PlaybackSessionIntent::AimSession {
        target: target_of(target),
        setup: setup(),
    };
    let asked = cx.spawn(async move |cx| {
        let watch = Rc::new(aim(&client, intent).await?);
        // L'image de son attente, avec : d'un épisode au suivant, aucune page ne l'a encore montrée (sa fiche, si).
        if let Some(url) = watch
            .poster_url
            .clone()
            .filter(|_| arrival::address_of(&watch.item_id).is_none())
        {
            cx.update(|cx| images::fetch_ahead(url, cx));
        }
        Some(watch)
    });
    AIMED.set(Some((target.item_id.clone(), asked.shared())));
}

async fn aim(client: &Client, intent: PlaybackSessionIntent) -> Option<PlaybackWatchItem> {
    match client.ask(PlaybackIntent::Session(Box::new(intent))).await.ok()? {
        PlaybackAnswer::Session(answer) => match *answer {
            PlaybackSessionAnswer::AimSession(item) => item.map(|item| *item),
            _ => None,
        },
        _ => None,
    }
}

/// Le titre visé, si sa préparation est en route ou faite : qui veut en lire un mot n'en redemande rien.
pub(crate) fn underway(item_id: &str) -> Option<impl Future<Output = Option<Rc<PlaybackWatchItem>>> + use<>> {
    AIMED.with_borrow(|aimed| {
        let (known, asked) = aimed.as_ref()?;
        (known == item_id).then(|| asked.clone())
    })
}
