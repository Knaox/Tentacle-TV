//! L'AFFICHE des titres de la bibliothèque dont parlent les lignes.
use gpui::Context;
use tentacle_gpui_kit::engine;

use super::{Bell, visual};

impl Bell {
    /// Les affiches qui manquent, panneau ouvert seulement : leur adresse se forme sans rien demander.
    pub(super) fn read_posters(&mut self, cx: &mut Context<Self>) {
        let Some(center) = self.center.get() else { return };
        let rows = center.groups.iter().flat_map(|group| &group.rows);
        let ids = rows.filter_map(visual::library_item);
        let ids: Vec<String> = ids
            .filter(|id| !self.posters.contains_key(*id))
            .map(str::to_owned)
            .collect();
        if ids.is_empty() {
            return;
        }
        // Retenue dès la demande : une réponse par titre.
        self.posters.extend(ids.iter().map(|id| (id.clone(), String::new())));
        let client = engine::client(cx);
        cx.spawn(async move |bell, cx| {
            let found = crate::art::posters(client, ids, crate::art::THUMB).await;
            let _ = bell.update(cx, |bell, cx| {
                bell.posters.extend(found);
                cx.notify();
            });
        })
        .detach();
    }
}
