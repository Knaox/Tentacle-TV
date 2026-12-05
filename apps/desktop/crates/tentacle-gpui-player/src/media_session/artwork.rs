//! La POCHETTE (ou l'affiche) de ce qui joue, pour le système (M-9) : téléchargée une fois par adresse,
//! sur l'environnement tokio du moteur, bornée (10 s, 4 Mio), puis remise au système par le moyeu.
//! L'adresse n'est jamais donnée au système (elle peut porter un jeton) : seulement l'image.

use std::time::Duration;

use gpui::App;

use super::MediaSession;

const TIMEOUT: Duration = Duration::from_secs(10);
const MAX_BYTES: usize = 4 * 1024 * 1024;

async fn fetch(url: String) -> Option<Vec<u8>> {
    let client = reqwest::Client::builder().timeout(TIMEOUT).build().ok()?;
    let response = client.get(&url).send().await.ok()?.error_for_status().ok()?;
    if response
        .content_length()
        .is_some_and(|length| length as usize > MAX_BYTES)
    {
        return None;
    }
    let bytes = response.bytes().await.ok()?;
    (bytes.len() <= MAX_BYTES).then(|| bytes.to_vec())
}

/// Demande la pochette `url` si elle n'est pas déjà demandée ; elle part au système à l'arrivée.
pub(super) fn want(url: Option<&str>, cx: &mut App) {
    let Some(url) = url.filter(|url| url.starts_with("http")) else {
        return;
    };
    let session = cx.global_mut::<MediaSession>();
    if session.artwork_asked.as_deref() == Some(url) {
        return;
    }
    session.artwork_asked = Some(url.to_owned());
    let Some(handle) = tentacle_gpui_kit::runtime::handle() else {
        return;
    };
    let url = url.to_owned();
    let job = handle.spawn(fetch(url.clone()));
    cx.spawn(async move |cx| {
        let Ok(Some(bytes)) = job.await else { return };
        cx.update(|cx| {
            if let Some(session) = cx.try_global::<MediaSession>()
                && session.artwork_asked.as_deref() == Some(url.as_str())
            {
                cx.global_mut::<MediaSession>().hub.set_artwork(&url, &bytes);
            }
        });
    })
    .detach();
}
