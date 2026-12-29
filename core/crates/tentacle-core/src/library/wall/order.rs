//! L'ORDRE d'un mur rangé par couleur, d'après les tons qu'on connaît. Le moteur retient les affiches des derniers murs
//! montrés : quand des tons s'apprennent, l'ordre se redemande seul, sans rien relire chez Jellyfin.
use std::collections::VecDeque;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::ribbon::{WallRibbon, ribbon_of};
use super::tile::TitleTile;
use super::{arrange, sort};
use crate::appearance::picture::{Seen, Tone, memory};
use crate::context::CoreContext;
use crate::library::catalog::browse::BrowseState;

/// Les murs retenus : ceux d'un aller-retour entre bibliothèques.
const KEPT: usize = 4;

/// L'ordre d'un mur rangé par couleur, d'après ce qu'on sait maintenant.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WallOrder {
    /// Les clés des tuiles, dans l'ordre de l'écran.
    pub keys: Vec<String>,
    /// `null` : trop peu de titres pour un arc-en-ciel.
    pub ribbon: Option<WallRibbon>,
    /// Les petites images à lire (`appearance.learn`), celles qu'on regarde d'abord. Vide : l'ordre est le bon.
    pub wants: Vec<String>,
    /// De quels titres c'est l'ordre : deux ordres du même mur ont le même, et le plus récent (`at`) sait le plus de couleurs.
    pub of: u32,
    /// Quand il a été rangé (millisecondes).
    #[ts(type = "number")]
    pub at: i64,
}

/// L'empreinte d'un ensemble de titres, quel que soit leur ordre. PUR.
fn print_of(posters: &[(String, Option<String>)]) -> u32 {
    let one = |key: &str| {
        (key.bytes()).fold(0x811c_9dc5_u32, |hash, byte| {
            (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)
        })
    };
    posters.iter().fold(0, |all, (key, _)| one(key).wrapping_add(all))
}

/// Ce qu'on retient d'un mur montré : assez pour le ranger de nouveau.
pub(super) struct ShownWall {
    account: String,
    library: String,
    /// L'état tel que Jellyfin l'a lu : le sens de la couleur n'y compte pas.
    state: BrowseState,
    posters: Vec<(String, Option<String>)>,
    total: usize,
    whole: bool,
}

impl ShownWall {
    /// `more` : le total que Jellyfin annonce, quand il reste des titres à lire ; `None` : le mur est entier.
    pub fn of(tiles: &[TitleTile], account: String, library: &str, wired: BrowseState, more: Option<i64>) -> Self {
        let total = more.and_then(|total| usize::try_from(total).ok()).unwrap_or(0);
        Self {
            account,
            library: library.to_owned(),
            state: wired,
            posters: (tiles.iter())
                .map(|tile| (tile.key.clone(), tile.poster.clone()))
                .collect(),
            total: total.max(tiles.len()),
            whole: more.is_none(),
        }
    }
}

#[derive(Default)]
struct Walls(VecDeque<ShownWall>);

/// Range des affiches. `missing` : les titres que la bibliothèque a encore à lire. PUR.
fn order_of(posters: &[(String, Option<String>)], tones: &[Option<Tone>], reversed: bool, total: usize) -> WallOrder {
    let ranks = arrange::ranks(tones, reversed);
    let known: Vec<Tone> = ranks.iter().filter_map(|rank| tones[*rank]).collect();
    WallOrder {
        keys: ranks.iter().map(|rank| posters[*rank].0.clone()).collect(),
        ribbon: ribbon_of(&known, total),
        wants: Vec::new(),
        of: print_of(posters),
        at: 0,
    }
}

pub(super) fn arranged(context: &CoreContext, wall: &ShownWall, reversed: bool) -> WallOrder {
    let urls: Vec<String> = wall.posters.iter().filter_map(|(_, url)| url.clone()).collect();
    let known = memory::known(context, &urls);
    let mut seen = known.iter();
    // Une affiche illisible, un titre sans affiche : ni ton, ni rien à lire.
    let (mut tones, mut wanted) = (Vec::with_capacity(wall.posters.len()), Vec::new());
    for (_, url) in &wall.posters {
        let picture = url.as_ref().and_then(|_| seen.next());
        tones.push(picture.and_then(|picture| picture.tone));
        wanted.push(picture.is_some_and(|picture| picture.seen == Seen::Unread));
    }
    let toned = tones.iter().flatten().count();
    let missing = wanted.iter().any(|wanted| *wanted);
    // Tout est lu, ou il ne manque que des titres sans couleur : le spectre est plein.
    let total = if wall.whole && !missing { toned } else { wall.total };
    let mut order = order_of(&wall.posters, &tones, reversed, total);
    let small = |(at, wanted): (usize, &bool)| wanted.then(|| wall.posters[at].1.as_deref().map(arrange::small));
    order.at = context.now_ms();
    order.wants = wanted.iter().enumerate().filter_map(small).flatten().collect();
    order
}

pub(super) fn keep(context: &CoreContext, wall: ShownWall) {
    context.with_state(|walls: &mut Walls| {
        let same = |other: &ShownWall| {
            other.account == wall.account && other.library == wall.library && other.state == wall.state
        };
        walls.0.retain(|other| !same(other));
        walls.0.push_front(wall);
        walls.0.truncate(KEPT);
    });
}

pub(super) fn reversed(state: &BrowseState) -> bool {
    state.sort_order == "Descending"
}

/// L'ordre d'un mur déjà montré ; `None` : on ne le connaît plus, la page se redemande.
pub fn order(context: &CoreContext, library: &str, state: &BrowseState) -> Option<WallOrder> {
    if !sort::by_color(state) {
        return None;
    }
    let account = context.session.user_id()?;
    let wired = sort::wire(state);
    context.read_state(|walls: &Walls| {
        let wall = (walls.0.iter()).find(|w| w.account == account && w.library == library && w.state == wired)?;
        Some(arranged(context, wall, reversed(state)))
    })
}

/// L'app se ferme : ce que la mémoire tenait s'en va.
#[cfg(test)]
pub fn forget_shown(context: &CoreContext) {
    context.with_state(|walls: &mut Walls| walls.0.clear());
}
