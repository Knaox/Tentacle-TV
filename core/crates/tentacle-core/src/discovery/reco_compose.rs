//! La COMPOSITION de la page « Pour vous » en direct : le mélange, puis
//! « Parce que vous avez aimé … », « Avec {acteur} » pour les personnes aimées,
//! puis les mieux notés jamais vus. Un titre
//! paraît UNE fois, dans la première rangée qui le porte ; une rangée restée
//! trop courte disparaît. Pur : il reçoit les réponses déjà lues.

use std::collections::HashMap;

use super::reco_direct::{
    DirectInputs, PersonTitles, SEED_MAX, SIMILAR_LIMIT, Seed, WEIGHT_LOVED, blend, blend_item, cited, is_played,
    row_item, seed_reason, seeds, signal_count,
};
use super::reco_match::{MATCH_FULL_RELEVANCE, assign_matches};
use super::reco_page::{
    ROW_BECAUSE_PREFIX, ROW_BEST_OF_LIBRARY, ROW_FOR_YOU, ROW_WITH_ACTOR_PREFIX, RecoFeatured, RecoPage, RecoPageRow,
    RecoRowItem, RecoSignal, RecoState, RecoWhy,
};

const FOR_YOU_MAX: usize = 20;
const BECAUSE_ROWS_MAX: usize = 3;
const BEST_MAX: usize = 20;
/// Au plus autant de rangées « Avec {acteur} », et de titres dans chacune.
pub const PEOPLE_ROWS_MAX: usize = 3;
const PEOPLE_ROW_MAX: usize = 16;
/// Une rangée plus courte ne se montre pas.
const ROW_MIN: usize = 3;
/// « Les mieux notés » : en dessous, un titre n'en est pas.
const BEST_MIN_RATING: f64 = 7.0;

/// Les rangées en cours d'écriture, et les titres déjà posés sur la page.
#[derive(Default)]
struct Rows {
    rows: Vec<RecoPageRow>,
    on_page: Vec<String>,
}

impl Rows {
    /// Pose une rangée : sans les titres déjà sur la page, et seulement s'il en reste assez.
    fn keep(&mut self, key: String, seed_title: Option<String>, items: Vec<RecoRowItem>, min: usize) {
        let fresh: Vec<RecoRowItem> = items
            .into_iter()
            .filter(|item| !self.on_page.contains(&item.key))
            .collect();
        if fresh.len() >= min {
            self.on_page.extend(fresh.iter().map(|item| item.key.clone()));
            self.rows.push(RecoPageRow {
                key,
                seed_title,
                items: fresh,
            });
        }
    }
}

/// « Parce que vous avez aimé … » : les proches d'un titre AIMÉ, le plus proche d'abord.
fn because_items(inputs: &DirectInputs, seed: &Seed, asked: &[Seed]) -> Vec<RecoRowItem> {
    let Some((_, list)) = inputs.similar.iter().find(|(seed_id, _)| *seed_id == seed.item_id) else {
        return Vec::new();
    };
    let total = list.len().max(1) as f64;
    list.iter()
        .enumerate()
        .filter(|(_, item)| !is_played(item))
        .filter_map(|(position, item)| {
            let why = RecoWhy::SimilarTo {
                titles: vec![cited(seed)],
                signal: RecoSignal::Loved,
            };
            row_item(
                item,
                WEIGHT_LOVED * (1.0 - position as f64 / total),
                vec![seed_reason(seed)],
                vec![why],
            )
        })
        .filter(|item| !asked.iter().any(|seed| seed.key == item.key))
        .filter(|item| !inputs.dismissed.contains(&item.key))
        .take(SIMILAR_LIMIT)
        .collect()
}

/// « Avec {acteur} » : les titres où joue une personne aimée, les mieux notés d'abord.
fn person_items(inputs: &DirectInputs, person: &PersonTitles) -> Vec<RecoRowItem> {
    person
        .titles
        .iter()
        .filter(|item| !is_played(item))
        .filter_map(|item| {
            row_item(
                item,
                item.community_rating.unwrap_or(0.0) / 10.0,
                Vec::new(),
                Vec::new(),
            )
        })
        .filter(|item| !inputs.dismissed.contains(&item.key))
        .take(PEOPLE_ROW_MAX)
        .collect()
}

/// Les mieux notés que le compte n'a pas vus — la seule rangée d'un compte sans goût.
fn best_items(inputs: &DirectInputs, all_seeds: &[Seed]) -> Vec<RecoRowItem> {
    inputs
        .best
        .iter()
        .filter(|item| !is_played(item))
        .filter_map(|item| {
            let rating = item.community_rating.filter(|rating| *rating >= BEST_MIN_RATING)?;
            let why = RecoWhy::Acclaimed {
                rating: (rating * 10.0).round() / 10.0,
            };
            row_item(item, rating / 10.0, Vec::new(), vec![why])
        })
        .filter(|item| !all_seeds.iter().any(|seed| seed.key == item.key))
        .filter(|item| !inputs.dismissed.contains(&item.key))
        .take(BEST_MAX)
        .collect()
}

/// Compose la page. `generated_at` : l'heure du calcul (ISO, UTC).
pub fn compose_page(inputs: &DirectInputs, generated_at: String) -> RecoPage {
    let all_seeds = seeds(&inputs.loved, &inputs.watched);
    let asked: Vec<Seed> = all_seeds.iter().take(SEED_MAX).cloned().collect();
    let mut page = Rows::default();

    // 1. Le mélange — « Pour vous ».
    let blended = blend(inputs, &asked);
    let ranked: Vec<RecoRowItem> = blended
        .iter()
        .filter_map(|candidate| blend_item(candidate, &asked))
        .filter(|item| !inputs.dismissed.contains(&item.key))
        .collect();
    // « % pour vous » (F-22) : la correspondance de chaque titre que le goût a classé, dans l'ordre
    // du mélange — la règle du serveur (`reco_match`), comprimée par la confiance du profil.
    let signals = signal_count(&inputs.loved, &inputs.watched);
    let matches = assign_matches(&vec![MATCH_FULL_RELEVANCE; ranked.len()], Some(signals as f64));
    let match_of: HashMap<String, f64> = ranked
        .iter()
        .zip(matches)
        .map(|(item, value)| (item.key.clone(), value))
        .collect();
    let for_you: Vec<RecoRowItem> = ranked.into_iter().take(FOR_YOU_MAX).collect();
    page.keep(ROW_FOR_YOU.to_owned(), None, for_you, 1);

    // 2. « Parce que vous avez aimé … » — pour les titres AIMÉS seulement (le mot est « aimé »).
    for seed in asked
        .iter()
        .filter(|seed| seed.signal == RecoSignal::Loved)
        .take(BECAUSE_ROWS_MAX)
    {
        let items = because_items(inputs, seed, &asked);
        page.keep(
            format!("{ROW_BECAUSE_PREFIX}{}", seed.key),
            Some(seed.title.clone()),
            items,
            ROW_MIN,
        );
    }

    // 3. « Avec {acteur} » — une rangée par personne aimée.
    for person in inputs.people.iter().take(PEOPLE_ROWS_MAX) {
        page.keep(
            format!("{ROW_WITH_ACTOR_PREFIX}{}", person.key),
            Some(person.name.clone()),
            person_items(inputs, person),
            ROW_MIN,
        );
    }

    // 4. Les mieux notés jamais vus.
    page.keep(
        ROW_BEST_OF_LIBRARY.to_owned(),
        None,
        best_items(inputs, &all_seeds),
        ROW_MIN,
    );

    for item in page.rows.iter_mut().flat_map(|row| row.items.iter_mut()) {
        item.r#match = match_of.get(&item.key).copied();
    }
    let for_you_row = page.rows.iter().find(|row| row.key == ROW_FOR_YOU);
    let featured = for_you_row.and_then(|row| row.items.first()).map(|item| RecoFeatured {
        item: item.clone(),
        row_key: ROW_FOR_YOU,
    });
    let personalized = for_you_row.is_some();
    RecoPage {
        state: if signals == 0 {
            RecoState::Cold
        } else {
            RecoState::Ready
        },
        signal_count: signals,
        generating: false,
        refining: false,
        exploring: false,
        generated_at: Some(generated_at),
        pool_generated_at: None,
        tmdb_configured: true,
        personalized,
        filter: None,
        rows: page.rows,
        featured,
    }
}
