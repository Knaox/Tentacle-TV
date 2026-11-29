//! « Vu » ET « à reprendre à 3 min » : la contradiction que Jellyfin laisse
//! derrière lui — la règle qui la reconnaît.
//!
//! Portage à l'identique de la part pure de `hooks/resumeOverPlayed.ts`
//! (api-client). Jellyfin marque un média `Played` dès qu'on dépasse ~90 % de
//! sa durée, et ne le DÉMARQUE jamais : terminer un épisode, revenir au début,
//! puis quitter laisse l'item vu, et pourtant repris quelque part. Il sort
//! alors de « Reprendre la lecture », alors que sa reprise est bien là.
//!
//! ⚠️ La réparation reste à l'hôte, et elle a sa règle : relire l'objet ENTIER
//! de `UserItems/{id}/UserData` et le renvoyer avec le seul `Played` retourné.
//! `DELETE /Users/{id}/PlayedItems/{itemId}` démarque, mais REMET LA POSITION À
//! ZÉRO. Le compte est NOMMÉ (`userId`) : par le proxy, qui parle à Jellyfin
//! avec sa clé d'administration, la route sans compte répond 400.

use super::items::TrackingUserData;
use crate::offline::direct::query::encode_uri_component;

/// La route de lecture ET d'écriture de l'état d'un titre pour un compte.
pub fn user_data_path(item_id: &str, user_id: &str) -> String {
    format!("/UserItems/{item_id}/UserData?userId={}", encode_uri_component(user_id))
}

/// La position à conserver quand la contradiction existe : « vu » ET une
/// reprise. `None` : rien à défaire — une fin normale rend `Played` avec une
/// position à zéro, et c'est un état parfaitement juste qu'on ne touche pas.
pub fn played_but_resumable(data: Option<&TrackingUserData>) -> Option<f64> {
    let data = data?;
    let ticks = data.playback_position_ticks.unwrap_or(0.0);
    // `ticks <= 0` : un NaN passe, comme dans le TypeScript.
    if data.played != Some(true) || ticks <= 0.0 {
        return None;
    }
    Some(ticks)
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use serde_json::{Value, json};

    use super::*;
    use crate::parity;
    use crate::playback::trickplay::testing::assert_json;

    fn data(played: Option<bool>, ticks: Option<f64>) -> TrackingUserData {
        TrackingUserData {
            playback_position_ticks: ticks,
            played,
            ..TrackingUserData::default()
        }
    }

    #[test]
    fn played_and_resumed_somewhere_is_the_contradiction() {
        assert_eq!(
            played_but_resumable(Some(&data(Some(true), Some(1_800_000_000.0)))),
            Some(1_800_000_000.0)
        );
        // Une fin normale, une reprise ordinaire, rien de lu : on n'y touche pas.
        assert_eq!(played_but_resumable(Some(&data(Some(true), Some(0.0)))), None);
        assert_eq!(played_but_resumable(Some(&data(Some(false), Some(1_800.0)))), None);
        assert_eq!(played_but_resumable(Some(&data(None, None))), None);
        assert_eq!(played_but_resumable(None), None);
    }

    #[test]
    fn the_account_is_named_in_the_route() {
        assert_eq!(
            user_data_path("item1", "compte d'été"),
            "/UserItems/item1/UserData?userId=compte%20d'%C3%A9t%C3%A9"
        );
    }

    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Input {
        item_id: String,
        user_id: String,
        data: Option<TrackingUserData>,
        write_fails: bool,
    }

    #[test]
    fn the_rule_matches_what_the_typescript_does_on_the_shared_cases() {
        let cases = parity::load::<Input, Value>("playback/tracking.resumeOverPlayed.cases.json");
        assert!(cases.len() >= 60, "le jeu de cas communs est trop mince");
        for case in cases {
            let input = &case.input;
            let kept = played_but_resumable(input.data.as_ref());
            let actual = json!({
                "path": user_data_path(&input.item_id, &input.user_id),
                // L'écriture n'est tentée que devant la contradiction ; ratée, rien n'est rendu.
                "wrote": kept.is_some(),
                "kept": kept.filter(|_| !input.write_fails),
            });
            assert_json(&actual, &case.expected, &case.name);
        }
    }
}
