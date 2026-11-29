//! La parité de la règle « même morceau » et de l'ajout groupé avec le TypeScript (`bulkRules.parity.test.ts`) :
//! cas communs `core/parity/octave/title-noise.cases.json`, `track-twins.cases.json` et `bulk-add.cases.json` (ce
//! dernier rejoué par la PORTE).

use serde_json::{Value, json};

use super::{MatchableTrack, base_title, is_same_track, match_text, strip_title_noise, without_edition_groups};
use crate::host::testing::TestHost;
use crate::parity;

#[test]
fn les_textes_d_un_titre_valent_ceux_du_typescript() {
    let cases = parity::load::<String, Value>("octave/title-noise.cases.json");
    assert!(cases.len() >= 100, "trop peu de titres : {}", cases.len());
    for case in cases {
        let title = &case.input;
        let got = json!({
            "text": match_text(title),
            "stripped": strip_title_noise(title),
            "base": base_title(title),
            "edition": without_edition_groups(title),
        });
        assert_eq!(got, case.expected, "« {} » ({title:?})", case.name);
    }
}

#[test]
fn deux_titres_sont_le_meme_morceau_quand_le_typescript_le_dit() {
    let cases = parity::load::<Value, Value>("octave/track-twins.cases.json");
    assert!(cases.len() >= 300, "trop peu de paires : {}", cases.len());
    for case in cases {
        let a: MatchableTrack = serde_json::from_value(case.input["a"].clone()).expect("titre a");
        let b: MatchableTrack = serde_json::from_value(case.input["b"].clone()).expect("titre b");
        let got = json!({ "same": is_same_track(&a, &b), "reverse": is_same_track(&b, &a) });
        assert_eq!(got, case.expected, "« {} » : {}", case.name, case.input);
    }
}

#[test]
fn l_ajout_groupe_compte_les_doublons_comme_le_typescript() {
    let host = TestHost::new();
    let ask = |op: Value| {
        let mut intent = op;
        intent["domain"] = json!("octave");
        intent["type"] = json!("selection");
        host.ask(intent)["data"].clone()
    };
    let cases = parity::load::<Value, Value>("octave/bulk-add.cases.json");
    assert!(cases.len() >= 120, "trop peu d'ajouts : {}", cases.len());
    for case in cases {
        let mut op = case.input.clone();
        op["op"] = json!("bulkAdd");
        let plan = ask(op)["bulkAdd"].clone();
        let picked = |choice: &str| ask(json!({ "op": "pickAdd", "plan": plan, "choice": choice }))["toAdd"].clone();
        let got = json!({ "plan": plan, "all": picked("all"), "skip": picked("skip"), "cancel": picked("cancel") });
        assert_eq!(got, case.expected, "« {} »", case.name);
    }
}

#[test]
fn un_titre_pathologique_et_un_gros_ajout_restent_rapides() {
    use super::{TwinEntry, TwinTrack, bulk_add_plan};
    let started = std::time::Instant::now();
    for title in [
        format!("{})", "(".repeat(4_000)),
        format!("Song {}", "(feat x ".repeat(800)),
        " ".repeat(2_000),
        "- ".repeat(2_000) + "feat",
        "remaster".repeat(500),
    ] {
        let _ = base_title(&title);
        let _ = without_edition_groups(&title);
    }
    let track = |i: usize| TwinTrack {
        key: format!("k{i}"),
        title: format!("Titre {} (feat. Invité {i}) - Remastered 2011", i % 50),
        artists: vec![super::MatchArtist {
            name: format!("Artiste {} & Autre", i % 30),
            mbid: None,
        }],
        duration_ms: Some(200_000.0 + (i % 7) as f64 * 1_000.0),
        ..TwinTrack::default()
    };
    let tracks: Vec<TwinTrack> = (0..300).map(track).collect();
    let entries: Vec<TwinEntry> = (300..900).map(|i| TwinEntry { track: track(i) }).collect();
    let plan = bulk_add_plan(&tracks, &entries, &[], "pl", &[]);
    assert_eq!(plan.fresh.len() + plan.duplicates.len(), 300);
    // Une règle redevenue quadratique par titre (ou cubique par motif) dépasse largement ce plafond, même sans
    // optimisation de compilation.
    assert!(started.elapsed().as_secs() < 20, "trop lent : {:?}", started.elapsed());
}
