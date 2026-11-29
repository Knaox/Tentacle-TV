//! La teinte d'une pochette — `motion/useArtworkTint.ts` : une vignette de 64 réduite à 24 × 24
//! (`images::pixels`, hors du fil de l'interface), puis la RÈGLE du moteur (`octave.page` ›
//! `artworkTint`, `artworkTint.ts`). Une fois par pochette, 48 au plus en mémoire ; une pochette
//! absente, illisible ou sans couleur : `None`, la tête reste sans lavis.

use std::collections::{HashMap, HashSet, VecDeque};

use gpui::{App, Global, Rgba};
use serde_json::{Value, json};
use tentacle_gpui_kit::{engine, images};

use super::door;

const SAMPLE: u32 = 24;
const MAX_ENTRIES: usize = 48;

#[derive(Default)]
struct Tints {
    known: HashMap<String, Option<Rgba>>,
    order: VecDeque<String>,
    asked: HashSet<String>,
}

impl Global for Tints {}

fn remember(url: String, tint: Option<Rgba>, cx: &mut App) {
    let tints = cx.default_global::<Tints>();
    tints.asked.remove(&url);
    if tints.order.len() >= MAX_ENTRIES
        && let Some(oldest) = tints.order.pop_front()
    {
        tints.known.remove(&oldest);
    }
    tints.order.push_back(url.clone());
    tints.known.insert(url, tint);
    crate::components::fade::poke(cx);
}

/// « r, g, b » → la couleur.
fn parse(triplet: &str) -> Option<Rgba> {
    let mut parts = triplet.split(',').map(|part| part.trim().parse::<u8>().ok());
    let (r, g, b) = (parts.next()??, parts.next()??, parts.next()??);
    Some(Rgba {
        r: f32::from(r) / 255.0,
        g: f32::from(g) / 255.0,
        b: f32::from(b) / 255.0,
        a: 1.0,
    })
}

/// La teinte de la pochette, ou `None` tant qu'elle n'est pas lue (la demande part alors), ou sans teinte.
pub fn of(artwork_url: Option<&str>, cx: &mut App) -> Option<Rgba> {
    let url = super::art::resolve(&crate::components::artwork::sized(artwork_url?, 64), cx)?;
    let tints = cx.default_global::<Tints>();
    if let Some(known) = tints.known.get(&url) {
        return *known;
    }
    if !tints.asked.insert(url.clone()) {
        return None;
    }
    let pixels = images::pixels(&url, SAMPLE, cx);
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let tint = match pixels.await {
            Some(pixels) => door::ask(
                &client,
                json!({ "type": "page", "op": "artworkTint", "pixels": pixels }),
            )
            .await
            .ok()
            .and_then(|told| told.get("tint").and_then(Value::as_str).and_then(parse)),
            None => None,
        };
        cx.update(|cx| remember(url, tint, cx));
    })
    .detach();
    None
}

#[cfg(test)]
mod tests {
    use super::parse;

    #[test]
    fn le_triplet_du_moteur_se_lit() {
        let tint = parse("240, 76, 76").expect("une teinte");
        assert!((tint.r - 240.0 / 255.0).abs() < 1e-6 && tint.a == 1.0);
        assert!(parse("240, 76").is_none());
    }
}
