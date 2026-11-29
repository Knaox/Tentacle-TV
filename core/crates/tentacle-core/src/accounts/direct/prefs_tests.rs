//! Le rangement des préférences du compte chez Jellyfin, éprouvé contre la
//! forme de sa réponse (`DisplayPreferencesDto`, Jellyfin 10.11).

use serde_json::{Value, json};

use super::hints::{HintRefusal, direct_hints, direct_set_hint};
use super::jellyfin_prefs::*;

/// Ce que Jellyfin rend pour un rangement jamais écrit.
pub fn fresh_drawer() -> Value {
    json!({
        "Id": "3ce5b65d-e116-d731-65d1-efc4a30ec35c", "SortBy": "SortName", "RememberIndexing": false,
        "PrimaryImageHeight": 250, "PrimaryImageWidth": 250,
        "CustomPrefs": { "chromecastVersion": "stable", "skipForwardLength": "30000", "skipBackLength": "10000",
            "enableNextVideoInfoOverlay": "False", "tvhome": null, "dashboardTheme": null, "homesection0": "smalllibrarytiles" },
        "ScrollDirection": "Horizontal", "ShowBackdrop": true, "RememberSorting": false, "SortOrder": "Ascending",
        "ShowSidebar": false, "Client": "tentacle"
    })
}

#[test]
fn an_empty_or_unreadable_drawer_holds_no_document() {
    assert_eq!(read_account_pref(&fresh_drawer(), "reco"), None);
    for unreadable in [
        json!(null),
        json!("x"),
        json!({ "CustomPrefs": [] }),
        json!({ "CustomPrefs": { "tentacle.reco": "{pas du json" } }),
    ] {
        assert_eq!(read_account_pref(&unreadable, "reco"), None);
    }
    assert!(is_pref_document_name("octave.order-v2"));
    for name in ["", "Reco", "a b", "é", "a/b"] {
        assert!(!is_pref_document_name(name), "{name}");
    }
}

#[test]
fn writing_one_document_keeps_everything_jellyfin_gave() {
    let reco = json!({ "enabled": true, "trendingNow": false });
    let body = account_pref_write_body(&fresh_drawer(), "reco", Some(&reco));
    // Le document est un TEXTE JSON ; le reste de la réponse repart tel quel.
    assert_eq!(body["CustomPrefs"]["tentacle.reco"], json!(reco.to_string()));
    assert_eq!(body["CustomPrefs"]["skipForwardLength"], "30000");
    assert_eq!(
        (&body["Id"], &body["Client"], &body["SortBy"]),
        (&json!("tentacle"), &json!("tentacle"), &json!("SortName"))
    );
    assert_eq!(read_account_pref(&body, "reco"), Some(reco.clone()));
    // Un second document n'écrase pas le premier ; le retirer n'emporte que lui.
    let two = account_pref_write_body(&body, "language", Some(&json!("fr")));
    assert_eq!(
        (read_account_pref(&two, "reco"), read_account_pref(&two, "language")),
        (Some(reco.clone()), Some(json!("fr")))
    );
    let one = account_pref_write_body(&two, "reco", None);
    assert_eq!(
        (read_account_pref(&one, "reco"), read_account_pref(&one, "language")),
        (None, Some(json!("fr")))
    );
    // Une réponse illisible donne un corps minimal.
    let minimal = account_pref_write_body(&Value::Null, "reco", Some(&reco));
    assert_eq!(minimal.as_object().map(|fields| fields.len()), Some(3));
}

#[test]
fn hints_follow_the_server_rule() {
    assert!(direct_hints(None).dismissed.is_empty());
    assert_eq!(direct_hints(None).known.len(), 11);
    // Masquer avec une marque, puis un autre rappel : l'ordre du contrat, la marque gardée.
    let first = direct_set_hint(None, "serverUpdate", true, Some("1.40.0")).expect("masqué");
    let second = direct_set_hint(first.as_ref(), "trailerHelp", true, None).expect("masqué");
    assert_eq!(
        second,
        Some(json!(["trailerHelp", { "hint": "serverUpdate", "mark": "1.40.0" }]))
    );
    let read = direct_hints(second.as_ref());
    assert_eq!(read.dismissed, vec!["trailerHelp", "serverUpdate"]);
    assert_eq!(read.marks.get("serverUpdate"), Some(&json!("1.40.0")));
    // Masquer de nouveau sans marque l'efface ; réafficher l'oublie ; plus rien : le document part.
    let unmarked = direct_set_hint(second.as_ref(), "serverUpdate", true, None).expect("masqué");
    assert!(direct_hints(unmarked.as_ref()).marks.is_empty());
    let restored = direct_set_hint(unmarked.as_ref(), "serverUpdate", false, Some("1.41.0")).expect("réaffiché");
    assert_eq!(restored, Some(json!(["trailerHelp"])));
    assert_eq!(direct_set_hint(restored.as_ref(), "trailerHelp", false, None), Ok(None));
    assert_eq!(
        direct_set_hint(None, "inconnu", true, None),
        Err(HintRefusal::UnknownHint)
    );
    assert_eq!(
        direct_set_hint(None, "serverUpdate", true, Some("pas une marque")),
        Err(HintRefusal::InvalidMark)
    );
}
