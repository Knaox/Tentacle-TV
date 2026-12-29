//! LES RUBRIQUES DE LA BIBLIOTHÈQUE telles que l'appareil les voit : ce que dit le serveur, et par-dessus, l'ordre changé
//! ici qui attend encore de partir (`outbox_driver`). Le geste de rangement (`octave.shelfMove`) part de là.

use serde_json::{Value, json};

use super::library::{Section, listing_of};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::octave::lists::order_outbox::pending_shelf_order;
use crate::octave::lists::outbox_driver;
use crate::octave::lists::shelves::{order_by_shelf, parse_shelf_section, shelf_order_after_move};
use crate::octave::net::MusicCall;
use crate::octave::rows;

/// Les favoris de chaque rubrique et leur ordre personnel. `None` : ce serveur ne les tient pas, ou n'a pas répondu ; la
/// bibliothèque se montre alors telle qu'elle vient, sans « Vos favoris ».
pub(super) async fn shelves_now(context: &CoreContext) -> Option<Value> {
    // Hors ligne, les capacités manquent : une réponse gardée prouve que ce serveur les tient.
    let offline = crate::connectivity::offline_now(context);
    if !offline && context.capabilities.known() && !context.capabilities.server_has("music.libraryFavorites") {
        return None;
    }
    let mut shelves = rows::music_rows(context, MusicCall::Shelves).await.ok()?;
    let waiting = outbox_driver::pending(context).await;
    for section in ["albums", "artists", "playlists"] {
        if let Some(keys) = pending_shelf_order(&waiting, section) {
            shelves["order"][section] = keys.clone();
        }
    }
    Some(shelves)
}

/// L'ordre personnel d'une rubrique.
pub(super) fn order_of(shelves: &Value, section: &str) -> Vec<String> {
    let keys = shelves["order"][section].as_array().into_iter().flatten();
    keys.filter_map(Value::as_str).map(str::to_owned).collect()
}

/// Les éléments d'une liste rangés par l'ordre personnel, `max` au plus. PUR.
pub(super) fn first_by_order(items: &[Value], keys: &[String], order: &[String], max: usize) -> Vec<(String, Value)> {
    let names: Vec<&str> = keys.iter().map(String::as_str).collect();
    let ranked = order_by_shelf(&names, order).into_iter().take(max);
    ranked
        .map(|index| (keys[index].clone(), items[index].clone()))
        .collect()
}

/// Un glisser dans une section montrée (`to: 0` : « Mettre en haut »). Gardé sur l'appareil, puis envoyé ; sans réseau, il
/// attend (`octave.orderSent` le dit parti). Refusé : cette section ne se range pas, ou l'élément n'y est plus.
pub async fn shelf_move(context: &CoreContext, section: &str, key: &str, to: i64) -> Result<(), Refusal> {
    let section = parse_shelf_section(&json!(section)).ok_or(Refusal("octave_invalid_input"))?;
    let shelves = shelves_now(context).await.ok_or(Refusal("octave_not_available"))?;
    // Les albums et les artistes ne se rangent que parmi leurs favoris : leur liste, paginée, n'a pas à être lue.
    let listing = if section == "playlists" {
        listing_of(&rows::music_rows(context, MusicCall::Playlists).await?)
    } else {
        Vec::new()
    };
    let arranged = Section::of(section).arrange(&listing, Some(&shelves));
    let keys = |items: &[(String, Value)]| items.iter().map(|(key, _)| key.clone()).collect::<Vec<_>>();
    let (favorites, rest) = (keys(&arranged.favorites), keys(&arranged.rest));
    let (shown, keep) = if favorites.iter().any(|known| known == key) {
        (favorites, rest)
    } else if section == "playlists" && rest.iter().any(|known| known == key) {
        (rest, favorites)
    } else {
        return Err(Refusal("octave_invalid_input"));
    };
    // Hors des playlists, le reste n'a pas de rang à garder.
    let keep = if section == "playlists" { keep } else { Vec::new() };
    let order = order_of(&shelves, section);
    let next = shelf_order_after_move(&order, &shown, key, to, &keep);
    let write = json!({ "kind": "shelfOrder", "section": section, "keys": next, "base": order });
    outbox_driver::send(context, &write).await?;
    crate::freshness::pages::outdated(context, "libraryView");
    Ok(())
}
