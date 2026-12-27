//! Un geste TYPÉ de la Famille, demandé au moteur : aucune route, aucun corps écrit ici. Le serveur (ou
//! Jellyfin, en direct) juge ; le refus revient par son code (`own_pin::refusal_text`).
use tentacle_client::{Client, FamilyAnswer, FamilyGestureAnswer, FamilyGestureIntent, FamilyIntent};
use tentacle_gpui_kit::engine::Refused;

pub(crate) async fn gesture(client: &Client, intent: FamilyGestureIntent) -> Result<FamilyGestureAnswer, Refused> {
    match client.ask(FamilyIntent::Gesture(Box::new(intent))).await? {
        FamilyAnswer::Gesture(answer) => Ok(answer),
        _ => Err(Refused::internal()),
    }
}
