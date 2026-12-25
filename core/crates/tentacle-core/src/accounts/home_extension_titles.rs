//! LE TITRE des rangées que les extensions posent sur l'accueil, tel qu'ELLES le donnent : l'éditeur des rangées
//! (`home_rows.rs`) n'en connaît aucun. Aucun nom d'extension ici.

use std::collections::BTreeMap;

use crate::context::CoreContext;
use crate::extensions::pages::reading::{self, ViewAsk};
use crate::extensions::pages::registry;
use crate::extensions::pages::request::ViewClientContext;
use crate::extensions::pages::slots::{self, SlotEntry};
use crate::extensions::views::ViewSlotPlace;
use crate::library::home::extension_rows::row_key;

/// Le temps laissé à une extension pour dire son titre ; au-delà, la rangée porte son nom.
const TITLE_WAIT_MS: u64 = 1_500;

/// « Vos demandes — Recettes » : ce que la vue dit d'elle, puis l'extension qui la pose ; le nom de l'extension
/// seul quand la vue n'a rien à dire aujourd'hui, ou qu'elle tarde. PUR.
fn extension_title(view: Option<&str>, plugin: &str) -> String {
    match view
        .map(str::trim)
        .filter(|title| !title.is_empty() && *title != plugin)
    {
        Some(title) if plugin.is_empty() => title.to_owned(),
        Some(title) => format!("{title} — {plugin}"),
        None => plugin.to_owned(),
    }
}

async fn title_of(context: &CoreContext, slot: &SlotEntry, lang: &str) -> String {
    let client = ViewClientContext {
        lang: lang.to_owned(),
        client: "desktop".to_owned(),
        ..ViewClientContext::default()
    };
    // Une vue lue à l'instant (l'accueil vient de la montrer) sert encore : rien ne repart au serveur.
    let ask = ViewAsk::new(&slot.plugin_id, &slot.view, &BTreeMap::new(), &client);
    let view = context
        .timers
        .timeout(TITLE_WAIT_MS, reading::read(context, &ask, true))
        .await;
    let title = view.ok().and_then(Result::ok).map(|read| read.view.title.clone());
    extension_title(title.as_deref(), &slot.plugin_name)
}

/// Les rangées que les extensions posent sur l'accueil, et leur titre.
pub(super) async fn extension_titles(context: &CoreContext, lang: &str) -> BTreeMap<String, String> {
    if registry::known(context).is_some_and(|plugins| plugins.is_empty()) {
        return BTreeMap::new();
    }
    let slots = slots::entries(context, lang).await.unwrap_or_default();
    let mut titles = BTreeMap::new();
    for slot in slots.iter().filter(|slot| slot.place == ViewSlotPlace::Home) {
        titles.insert(row_key(&slot.plugin_id), title_of(context, slot, lang).await);
    }
    titles
}

#[cfg(test)]
mod tests {
    use super::extension_title;

    #[test]
    fn an_extension_names_its_row() {
        assert_eq!(
            extension_title(Some("Mes recettes"), "Recettes"),
            "Mes recettes — Recettes"
        );
        assert_eq!(extension_title(None, "Recettes"), "Recettes");
        assert_eq!(extension_title(Some(" "), "Recettes"), "Recettes");
        assert_eq!(extension_title(Some("Recettes"), "Recettes"), "Recettes");
        assert_eq!(extension_title(Some("Mes recettes"), ""), "Mes recettes");
    }
}
