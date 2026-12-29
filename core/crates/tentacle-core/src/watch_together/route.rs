//! L'aiguillage d'une intention de Watch Together vers la partie qui la rend : le direct
//! (SyncPlay), l'affinité, la séance avec serveur, le lien de lecture, puis le moteur.

use super::{WatchTogetherAnswer, WatchTogetherIntent, affinity, around, direct, drive, playback_link, server};
use crate::context::CoreContext;
use crate::door::Refusal;

pub async fn handle(context: &CoreContext, intent: WatchTogetherIntent) -> Result<WatchTogetherAnswer, Refusal> {
    if let WatchTogetherIntent::Around(intent) = intent {
        return Ok(WatchTogetherAnswer::Around(around::handle(context, intent)));
    }
    let intent = match direct::door::handle(context, intent).await {
        Ok(answer) => return answer,
        Err(intent) => intent,
    };
    let intent = match affinity::handle(context, intent).await {
        Ok(answer) => return answer,
        Err(intent) => intent,
    };
    let intent = match server::door::handle(context, intent).await {
        Ok(answer) => return answer,
        Err(intent) => intent,
    };
    match playback_link::handle(context, intent) {
        Ok(answer) => Ok(answer),
        Err(intent) => drive::door::handle(context, intent),
    }
}
