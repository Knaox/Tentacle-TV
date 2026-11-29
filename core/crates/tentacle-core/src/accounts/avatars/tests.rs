//! Les avatars, face aux cas communs écrits par le TypeScript
//! (`avatars.parity.test.ts`).

use serde::Deserialize;
use serde_json::{Value, json as value};

use super::*;
use crate::family::testing::{assert_parity, json};
use crate::parity;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
enum Op {
    Catalog,
    Find {
        id: String,
    },
    ShouldInvite {
        context: AvatarInviteContext,
    },
    ParseInvited {
        #[serde(default)]
        raw: Option<String>,
    },
    Invited {
        invited: Vec<String>,
        subject_id: String,
    },
    Round {
        stored_round: Option<String>,
        stored_invited: Option<String>,
        round: i64,
    },
    Subject {
        input: AvatarInviteSubjectInput,
    },
}

#[test]
fn matches_the_typescript_rules_on_the_shared_cases() {
    let cases = parity::load::<Op, Value>("accounts/avatars.cases.json");
    assert!(cases.len() >= 80, "le jeu de cas communs est trop mince");
    for case in cases {
        let got = match case.input {
            Op::Catalog => value!({
                "collections": AVATAR_COLLECTIONS,
                "characters": AVATAR_CHARACTERS.as_slice(),
                "byCollection": AVATAR_COLLECTIONS.map(|collection| avatars_of(collection).into_iter().map(|avatar| avatar.id).collect::<Vec<_>>()),
                "keys": { "seen": AVATAR_INVITE_SEEN_KEY, "round": AVATAR_INVITE_ROUND_KEY, "mobileRound": MOBILE_AVATAR_INVITE_ROUND },
            }),
            Op::Find { id } => json(find_avatar(&id)),
            Op::ShouldInvite { context } => json(should_invite_to_avatars(&context)),
            Op::ParseInvited { raw } => json(parse_invited_subjects(raw.as_deref())),
            Op::Invited { invited, subject_id } => value!({
                "with": with_subject_invited(&invited, &subject_id),
                "without": without_subject_invited(&invited, &subject_id),
            }),
            Op::Round {
                stored_round,
                stored_invited,
                round,
            } => json(honor_avatar_invite_round(
                stored_round.as_deref(),
                stored_invited.as_deref(),
                round,
            )),
            Op::Subject { input } => json(avatar_invite_subject(&input)),
        };
        assert_parity(&got, &case.expected, &case.name);
    }
}

#[test]
fn the_troupe_has_thirty_six_characters_twelve_per_collection() {
    assert_eq!(AVATAR_CHARACTERS.len(), 36);
    for collection in AVATAR_COLLECTIONS {
        assert_eq!(avatars_of(collection).len(), 12, "{collection}");
    }
}
