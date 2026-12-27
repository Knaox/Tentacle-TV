//! « QUI REGARDE ? » — la machine entière, au moteur (pilote n° 3) : quand la question se pose, ce que
//! l'écran montre, ce que devient un choix, ce qui s'offre hors de l'ouverture. Avec un serveur (les
//! profils de la Famille) comme en direct (les comptes de l'appareil) : l'écran ne sait pas la différence.
//!
//! - `memory` : une fois par lancement et par session posée ;
//! - `opening` : la question, d'après l'appareil d'abord, le serveur ensuite ;
//! - `board` : les profils prêts à dessiner ; `listing` : où ils se lisent ;
//! - `pick` : choisir, et l'effet de chaque refus ;
//! - `offer` : « Changer de profil », le réglage, le visage ; `exits` : le serveur injoignable.

mod board;
mod exits;
mod listing;
mod memory;
mod offer;
mod opening;
mod pick;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::pin_entry::PinEntry;
use crate::context::CoreContext;
use crate::door::Refusal;

pub use board::{WhoBoard, WhoCaption, WhoTile};
pub use exits::WhoExits;
pub use listing::LAUNCH_REFUSED_KEY;
pub(crate) use memory::{profile_ended, session_seen};
pub(super) use offer::offer as offer_here;
pub(crate) use offer::offer;
pub use offer::{WhoFace, WhoOffer};
pub use opening::{WhoFresh, WhoOpening};
pub use pick::{WhoMessage, WhoPicked};

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum FamilyWhoIntent {
    /// À l'ouverture : « Qui regarde ? » se montre-t-il ? `wait` : attendre le serveur s'il le faut ;
    /// `quiet` : l'app rouvre sur l'identité gardée, sans l'écran d'office (Octave).
    WhoOpening {
        #[serde(default)]
        wait: bool,
        #[serde(default)]
        quiet: bool,
    },
    /// Après `follow` : la réponse fraîche du serveur, qui remplace la liste ou impose la question.
    WhoFresh,
    /// La question a sa réponse sans choix (« Continuer hors ligne ») : elle ne revient pas.
    WhoSettle,
    /// Les profils vus de la session en cours (« Changer de profil »).
    WhoBoard,
    /// Les mêmes, vus de l'ouverture (relire l'écran déjà montré).
    WhoBoardAtLaunch,
    /// Ouvrir un profil ; `entry` : le pavé tel qu'il était quand le code est parti.
    WhoPick {
        id: String,
        #[serde(default)]
        pin: Option<String>,
        #[serde(default)]
        entry: Option<PinEntry>,
        #[serde(default)]
        stay: Option<bool>,
        #[serde(default)]
        device_name: Option<String>,
    },
    /// « Changer de profil », le réglage de l'appareil, le visage du sujet en cours.
    WhoOffer,
    /// Le visage du sujet en cours, seul ; `null` : personne n'est connecté.
    WhoFace,
    /// « Demander qui regarde à l'ouverture » : l'offre relue.
    WhoSetAsks { on: bool },
    /// Mettre fin à la séance d'un PROFIL (désactivé, hors de ses heures) : le compte reprend en coulisse,
    /// et « Qui regarde ? » s'impose — jamais le compte sans son code. Faux : hors d'une telle séance.
    WhoEndProfile,
    /// Le serveur injoignable : ce qu'on peut faire quand même.
    WhoExits {
        #[serde(default)]
        has_content: Option<bool>,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum FamilyWhoAnswer {
    WhoOpening(Box<WhoOpening>),
    WhoFresh(Box<WhoFresh>),
    WhoSettle(()),
    WhoBoard(Box<WhoBoard>),
    WhoBoardAtLaunch(Box<WhoBoard>),
    WhoPick(Box<WhoPicked>),
    WhoOffer(Box<WhoOffer>),
    WhoFace(Option<Box<WhoFace>>),
    WhoSetAsks(Box<WhoOffer>),
    WhoEndProfile(bool),
    WhoExits(WhoExits),
}

pub async fn handle_who(context: &CoreContext, intent: FamilyWhoIntent) -> Result<FamilyWhoAnswer, Refusal> {
    use FamilyWhoAnswer as A;
    Ok(match intent {
        FamilyWhoIntent::WhoOpening { wait, quiet } => {
            A::WhoOpening(Box::new(opening::opening(context, wait, quiet).await?))
        }
        FamilyWhoIntent::WhoFresh => A::WhoFresh(Box::new(opening::fresh(context).await?)),
        FamilyWhoIntent::WhoSettle => {
            context.with_state(|memory: &mut memory::WhoMemory| memory.settle());
            A::WhoSettle(())
        }
        FamilyWhoIntent::WhoBoard => {
            let user = context.session.user_id();
            let listing = listing::read(context).await?.seen_by(user.as_deref());
            A::WhoBoard(Box::new(listing.board(false)))
        }
        FamilyWhoIntent::WhoBoardAtLaunch => A::WhoBoardAtLaunch(Box::new(listing::read(context).await?.board(true))),
        FamilyWhoIntent::WhoPick {
            id,
            pin,
            entry,
            stay,
            device_name,
        } => {
            let wanted = pick::Pick {
                id: &id,
                pin: pin.as_deref(),
                entry,
                stay,
                device_name: device_name.as_deref(),
            };
            A::WhoPick(Box::new(pick::pick(context, wanted).await?))
        }
        FamilyWhoIntent::WhoOffer => A::WhoOffer(Box::new(offer::offer(context).await?)),
        FamilyWhoIntent::WhoFace => A::WhoFace(offer::face(context).await.map(Box::new)),
        FamilyWhoIntent::WhoSetAsks { on } => A::WhoSetAsks(Box::new(offer::set_asks(context, on).await?)),
        FamilyWhoIntent::WhoEndProfile => {
            let ended = crate::session::end_profile(context).await;
            A::WhoEndProfile(ended.map_err(|error| Refusal(error.code()))?)
        }
        FamilyWhoIntent::WhoExits { has_content } => A::WhoExits(exits::exits(context, has_content).await),
    })
}
