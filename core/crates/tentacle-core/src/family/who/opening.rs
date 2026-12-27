//! L'OUVERTURE de l'app : la question se pose-t-elle, et que montrer ? Le miroir d'abord (décider sans
//! attendre), puis le serveur, qui remplace la liste montrée ou impose encore la question à l'app
//! ouverte (`fresh`). Un refus, un serveur muet : l'app s'ouvre, jamais une impasse.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::super::picker_opening::OpeningQuestion;
use super::board::{Listing, WhoBoard};
use super::listing::{device_accounts, heard, kept, read, refusal_known, with_server};
use super::memory::WhoMemory;
use crate::accounts::ask_direct;
use crate::accounts::direct::DirectAccountsIntent;
use crate::context::CoreContext;
use crate::door::Refusal;

/// La réponse à la question de l'ouverture.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WhoOpening {
    /// Faux : rien ne se sait encore — sans attendre le serveur (`wait` était faux), ou la session d'avant
    /// pas encore relue ; redemander avec `wait`, ou au prochain `session/changed`.
    pub known: bool,
    /// « Qui regarde ? » se montre.
    pub asks: bool,
    pub board: Option<WhoBoard>,
    /// Décidé d'après ce que l'appareil gardait : le serveur se redemande en fond (`whoFresh`).
    pub follow: bool,
    /// En direct, la session relue vient de se refermer : son code est exigé comme pour tout autre.
    pub left_session: bool,
}

/// La réponse fraîche du serveur, après `follow`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WhoFresh {
    pub board: WhoBoard,
    /// L'app s'est ouverte sans la question, et le serveur l'impose encore.
    pub imposes: bool,
}

const OPENS: WhoOpening = WhoOpening {
    known: true,
    asks: false,
    board: None,
    follow: false,
    left_session: false,
};

fn settle(context: &CoreContext) {
    context.with_state(|memory: &mut WhoMemory| memory.settle());
}

/// La question se pose pour cette liste : d'elle-même (`asks`), ou parce que le serveur a fermé la
/// séance d'un profil et qu'il y a de quoi choisir.
fn stands(listing: &Listing, required: bool, quiet: bool) -> bool {
    let choosable = listing.setting.as_ref().is_some_and(|setting| setting.picker_required);
    if required && choosable {
        return true;
    }
    listing.asks && !quiet
}

fn asks_with(listing: Listing, follow: bool) -> WhoOpening {
    WhoOpening {
        known: true,
        asks: true,
        board: Some(listing.board(true)),
        follow,
        left_session: false,
    }
}

/// `wait` : attendre le serveur quand l'appareil ne sait rien. `quiet` : l'app rouvre sur l'identité
/// gardée, sans l'écran d'office (Octave, « Ne pas demander le code PIN au démarrage ») — une séance
/// de profil fermée par le serveur l'impose quand même.
pub async fn opening(context: &CoreContext, wait: bool, quiet: bool) -> Result<WhoOpening, Refusal> {
    if context.read_state(WhoMemory::too_early) {
        return Ok(WhoOpening { known: false, ..OPENS });
    }
    let (question, required) = context.read_state(|memory: &WhoMemory| (memory.question(), memory.required()));
    if question == OpeningQuestion::None && !required {
        return Ok(OPENS);
    }
    if !with_server(context) {
        return on_device(context, wait, quiet).await;
    }
    if question != OpeningQuestion::ServerOnly {
        if let Some(kept) = kept(context).await {
            if stands(&kept, required, quiet) {
                return Ok(asks_with(kept, true));
            }
            opened_from_mirror(context);
            return Ok(WhoOpening { follow: true, ..OPENS });
        }
        if refusal_known(context).await {
            opened_from_mirror(context);
            return Ok(WhoOpening { follow: true, ..OPENS });
        }
    }
    if !wait {
        return Ok(WhoOpening { known: false, ..OPENS });
    }
    let found = read(context).await;
    heard(context, found.as_ref().err()).await;
    match found {
        Ok(listing) if stands(&listing, required, quiet) => Ok(asks_with(listing, false)),
        // Rien à demander, ou un refus : l'app s'ouvre.
        _ => {
            settle(context);
            Ok(OPENS)
        }
    }
}

fn opened_from_mirror(context: &CoreContext) {
    let now = context.now_ms();
    context.with_state(|memory: &mut WhoMemory| memory.opened_from_mirror(now));
}

/// En direct : dès deux comptes sur l'appareil. La session relue se referme d'abord (son jeton reste
/// au coffre) ; sans session — l'app tuée sur le choix —, la question se repose telle quelle.
async fn on_device(context: &CoreContext, wait: bool, quiet: bool) -> Result<WhoOpening, Refusal> {
    let Ok(state) = device_accounts(context).await else {
        settle(context);
        return Ok(OPENS);
    };
    let listing = Listing::of_device(&state);
    if !stands(&listing, false, quiet) {
        settle(context);
        return Ok(OPENS);
    }
    if !wait || context.session.current().is_none() {
        return Ok(asks_with(listing, false));
    }
    let left = ask_direct(context, DirectAccountsIntent::DirectLeave).await?;
    Ok(WhoOpening {
        left_session: true,
        ..asks_with(Listing::of_device(&left), false)
    })
}

/// Le serveur redemandé en fond, une fois l'app ouverte (ou l'écran montré) d'après l'appareil.
pub async fn fresh(context: &CoreContext) -> Result<WhoFresh, Refusal> {
    let found = read(context).await;
    heard(context, found.as_ref().err()).await;
    let now = context.now_ms();
    let asks = found.as_ref().is_ok_and(|listing| listing.asks);
    let imposes = context.with_state(|memory: &mut WhoMemory| memory.late_answer(asks, now));
    Ok(WhoFresh {
        board: found?.board(true),
        imposes,
    })
}
