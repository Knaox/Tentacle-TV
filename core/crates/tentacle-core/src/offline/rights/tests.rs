//! Les droits du hors ligne, éprouvés seuls puis contre le TypeScript (cas communs).

use std::collections::BTreeMap;

use serde::Deserialize;

use super::*;
use crate::offline::rules::connectivity::OfflineConnectivityState;
use crate::parity;

const ACCOUNT_USER: &str = r#"{"Id":"account-1","Name":"Compte"}"#;

fn signed_in() -> OfflineSessionStorage {
    OfflineSessionStorage {
        token: Some("account-token".to_owned()),
        user: Some(ACCOUNT_USER.to_owned()),
        ..OfflineSessionStorage::default()
    }
}

/// Le stockage pendant le profil d'un membre ; `escrowed` : le serveur tient le jeton du compte (le web).
fn in_profile(escrowed: bool) -> OfflineSessionStorage {
    let stash = if escrowed {
        serde_json::json!({ "token": null, "user": ACCOUNT_USER, "held": "server" })
    } else {
        serde_json::json!({ "token": "account-token", "user": ACCOUNT_USER, "deviceId": null })
    };
    OfflineSessionStorage {
        token: Some("member-token".to_owned()),
        user: Some(r#"{"Id":"member-1","Name":"Membre"}"#.to_owned()),
        profile_session: Some(r#"{"id":"member-1","name":"Membre","kind":"member","color":"violet"}"#.to_owned()),
        account_session: Some(stash.to_string()),
    }
}

fn owner(token: Option<&str>) -> Option<OfflineOwner> {
    Some(OfflineOwner {
        user_id: "account-1".to_owned(),
        token: token.map(str::to_owned),
    })
}

#[test]
fn the_device_account_owns_the_offline_content_even_during_a_profile() {
    assert_eq!(offline_owner_of(&signed_in()), owner(Some("account-token")));
    let member = in_profile(false);
    assert!(is_profile_session_in(&member));
    assert_eq!(offline_owner_of(&member), owner(Some("account-token")));
    // Le navigateur, dont le serveur tient le jeton : le compte, sans jeton.
    assert_eq!(offline_owner_of(&in_profile(true)), owner(None));
    assert_eq!(offline_owner_of(&OfflineSessionStorage::default()), None);
}

#[test]
fn a_profile_session_or_a_refused_right_shows_nothing() {
    let all = OfflineSurfaceInput {
        profile_session: false,
        keep_right: OfflineKeepRight::Granted,
        engine_can_keep: true,
        has_content: true,
    };
    let shown = |visible, can_keep| OfflineSurface { visible, can_keep };
    assert_eq!(offline_surface_of(&all), shown(true, true));
    let profile = OfflineSurfaceInput {
        profile_session: true,
        ..all
    };
    assert_eq!(offline_surface_of(&profile), shown(false, false));
    let refused = OfflineSurfaceInput {
        keep_right: OfflineKeepRight::Refused,
        ..all
    };
    assert_eq!(offline_surface_of(&refused), shown(false, false));
    // Droit jamais su : les titres déjà gardés restent lisibles, rien de nouveau.
    let unknown = OfflineSurfaceInput {
        keep_right: OfflineKeepRight::Unknown,
        ..all
    };
    assert_eq!(offline_surface_of(&unknown), shown(true, false));
}

#[test]
fn offline_during_a_profile_returns_to_the_account_when_it_can() {
    let fallback = |connectivity, account_restorable| {
        offline_session_fallback(&OfflineSessionFallbackInput {
            profile_session: true,
            connectivity,
            account_restorable,
        })
    };
    let auto = OfflineConnectivityState::OfflineAuto;
    assert_eq!(fallback(auto, true), OfflineSessionFallback::ReturnToAccount);
    assert_eq!(fallback(auto, false), OfflineSessionFallback::Stranded);
    let manual = OfflineConnectivityState::OfflineManual;
    assert_eq!(fallback(manual, true), OfflineSessionFallback::CancelManual);
    assert_eq!(
        fallback(OfflineConnectivityState::Online, true),
        OfflineSessionFallback::None
    );
}

#[test]
fn the_last_word_is_kept_per_account_without_dashes_or_case_and_without_useless_writes() {
    let raw = remember_keep_right(None, "AB-CD", false);
    assert_eq!(raw.as_deref(), Some(r#"{"abcd":false}"#));
    assert_eq!(last_keep_right(raw.as_deref(), Some("abcd")), Some(false));
    assert_eq!(last_keep_right(raw.as_deref(), Some("autre")), None);
    assert_eq!(remember_keep_right(raw.as_deref(), "abcd", false), None);
    assert_eq!(last_keep_right(Some("{illisible"), Some("abcd")), None);
}

#[test]
fn a_hidden_title_leaves_the_list_of_that_identity_only_and_comes_back_with_the_right() {
    let pulp = "BBBBBBBB-BBBB-BBBB-BBBB-BBBBBBBBBBBB";
    let entries = ["aaaa".to_owned(), pulp.to_lowercase()];
    let verdict = |hidden: &[&str]| OfflineVisibilityVerdict {
        hidden: hidden.iter().map(|id| (*id).to_owned()).collect(),
    };
    let map = apply_offline_verdict(&OfflineHiddenMap::default(), "Membre-1", &verdict(&[pulp]));
    let kept = |map: &OfflineHiddenMap, identity| without_offline_hidden(map, Some(identity), &entries, String::as_str);
    assert_eq!(kept(&map, "membre1"), ["aaaa"]);
    assert_eq!(kept(&map, "autre").len(), 2);
    assert!(!is_offline_hidden(&map, None, pulp));
    let back = apply_offline_verdict(&map, "membre1", &verdict(&[]));
    assert!(back.is_empty() && same_offline_hidden(&back, &parse_offline_hidden(Some("{oops"))));
}

#[derive(Deserialize)]
struct OwnerInput {
    storage: OfflineSessionStorage,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct OwnerExpected {
    owner: Option<OfflineOwner>,
    profile_session: bool,
}

#[test]
fn the_owner_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<OwnerInput, OwnerExpected>("offline/rights.offlineOwner.cases.json");
    assert!(cases.len() >= 400, "le jeu de cas communs est trop mince");
    for case in cases {
        let storage = &case.input.storage;
        assert_eq!(offline_owner_of(storage), case.expected.owner, "{}", case.name);
        assert_eq!(
            is_profile_session_in(storage),
            case.expected.profile_session,
            "profil — {}",
            case.name
        );
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct KeepInput {
    state: OfflineKeepAbilitiesState,
    last_known: Option<bool>,
}

#[test]
fn the_keep_right_surface_fallback_and_picker_match_the_typescript_rules() {
    let keep = parity::load::<KeepInput, OfflineKeepRight>("offline/rights.keepRight.cases.json");
    assert_eq!(keep.len(), 12);
    for case in keep {
        let right = keep_right_of(&case.input.state, case.input.last_known);
        assert_eq!(right, case.expected, "{}", case.name);
    }
    let surface = parity::load::<OfflineSurfaceInput, OfflineSurface>("offline/rights.offlineSurface.cases.json");
    assert_eq!(surface.len(), 32);
    for case in surface {
        assert_eq!(offline_surface_of(&case.input), case.expected, "{}", case.name);
    }
    let fallback = parity::load::<OfflineSessionFallbackInput, OfflineSessionFallback>(
        "offline/rights.sessionFallback.cases.json",
    );
    assert_eq!(fallback.len(), 16);
    for case in fallback {
        assert_eq!(offline_session_fallback(&case.input), case.expected, "{}", case.name);
    }
    let picker = parity::load::<OfflinePickerUnreachableInput, OfflinePickerUnreachableExits>(
        "offline/rights.pickerUnreachable.cases.json",
    );
    assert_eq!(picker.len(), 24);
    for case in picker {
        assert_eq!(picker_unreachable_exits(&case.input), case.expected, "{}", case.name);
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MemoryInput {
    raw: Option<String>,
    account_id: Option<String>,
    right: bool,
}

#[derive(Deserialize)]
struct MemoryExpected {
    last: Option<bool>,
    remembered: Option<String>,
}

#[test]
fn the_keep_right_memory_matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<MemoryInput, MemoryExpected>("offline/rights.keepRightMemory.cases.json");
    assert!(cases.len() >= 200, "le jeu de cas communs est trop mince");
    for case in cases {
        let MemoryInput { raw, account_id, right } = &case.input;
        let last = last_keep_right(raw.as_deref(), account_id.as_deref());
        assert_eq!(last, case.expected.last, "lu — {}", case.name);
        let remembered = remember_keep_right(raw.as_deref(), account_id.as_deref().unwrap_or(""), *right);
        assert_eq!(remembered, case.expected.remembered, "écrit — {}", case.name);
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    item_id: String,
    name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct HiddenInput {
    raw: Option<String>,
    other_raw: Option<String>,
    identity: Option<String>,
    hidden: Vec<String>,
    item_id: String,
    entries: Vec<Entry>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct HiddenExpected {
    parsed: BTreeMap<String, Vec<String>>,
    parsed_keys: Vec<String>,
    applied: BTreeMap<String, Vec<String>>,
    applied_keys: Vec<String>,
    hidden_before: bool,
    hidden_after: bool,
    kept_before: Vec<Entry>,
    kept_after: Vec<Entry>,
    same_as_other: bool,
    same_after: bool,
}

fn item_id(entry: &Entry) -> &str {
    &entry.item_id
}

fn flat(map: &OfflineHiddenMap) -> BTreeMap<String, Vec<String>> {
    map.iter().map(|(key, ids)| (key.to_owned(), ids.clone())).collect()
}

#[test]
fn the_hidden_titles_match_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<HiddenInput, HiddenExpected>("offline/rights.offlineHidden.cases.json");
    assert!(cases.len() >= 150, "le jeu de cas communs est trop mince");
    for case in cases {
        let (input, expected, name) = (&case.input, &case.expected, &case.name);
        let identity = input.identity.as_deref();
        let verdict = OfflineVisibilityVerdict {
            hidden: input.hidden.clone(),
        };
        let parsed = parse_offline_hidden(input.raw.as_deref());
        let applied = apply_offline_verdict(&parsed, identity.unwrap_or(""), &verdict);
        assert_eq!(flat(&parsed), expected.parsed, "relu — {name}");
        assert_eq!(parsed.keys(), expected.parsed_keys, "ordre relu — {name}");
        assert_eq!(flat(&applied), expected.applied, "verdict — {name}");
        assert_eq!(applied.keys(), expected.applied_keys, "ordre du verdict — {name}");
        let before = is_offline_hidden(&parsed, identity, &input.item_id);
        assert_eq!(before, expected.hidden_before, "caché avant — {name}");
        let after = is_offline_hidden(&applied, identity, &input.item_id);
        assert_eq!(after, expected.hidden_after, "caché après — {name}");
        let kept_before = without_offline_hidden(&parsed, identity, &input.entries, item_id);
        assert_eq!(kept_before, expected.kept_before, "liste avant — {name}");
        let kept_after = without_offline_hidden(&applied, identity, &input.entries, item_id);
        assert_eq!(kept_after, expected.kept_after, "liste après — {name}");
        let other = parse_offline_hidden(input.other_raw.as_deref());
        assert_eq!(
            same_offline_hidden(&parsed, &other),
            expected.same_as_other,
            "comparaison — {name}"
        );
        assert_eq!(
            same_offline_hidden(&parsed, &applied),
            expected.same_after,
            "inchangé — {name}"
        );
    }
}
