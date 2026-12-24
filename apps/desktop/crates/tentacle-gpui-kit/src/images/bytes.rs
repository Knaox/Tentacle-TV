//! Les OCTETS d'une image, pour qui la dessine lui-même (`title_logo`) : ceux que le cache garde, sinon le
//! fichier de l'appareil ou le réseau. Une image déjà demandée ne se retélécharge pas.
use std::sync::Arc;

use gpui::{App, Task};

pub(crate) fn bytes(uri: &str, cx: &App) -> Task<Option<Arc<[u8]>>> {
    let loader = super::pipeline(cx).read(cx).loader.clone();
    let url = super::loader::split_decode_cap(uri).0.to_owned();
    cx.background_executor()
        .spawn(async move { loader.bytes(url).await.ok() })
}
