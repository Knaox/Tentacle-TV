use serde_json::{Value, json};

use super::*;

fn doc(refresh: Option<u32>, body: Value) -> ViewDocument {
    serde_json::from_value(json!({
        "contract": 1, "title": "Vue", "subtitle": null, "state": {}, "refreshMs": refresh,
        "toolbar": [], "body": body, "width": null, "open": null,
    }))
    .unwrap_or_else(|error| panic!("une vue lisible : {error}"))
}

fn progress(value: Option<f64>, tone: &str) -> Value {
    json!({ "value": value, "label": null, "tone": tone, "etaSec": null, "at": null })
}

fn row(progress: Value) -> Value {
    json!({ "id": "r", "title": "Titre", "subtitle": null, "text": null, "image": null, "icon": null, "badges": [],
            "meta": [], "logos": [], "progress": progress, "subject": null, "open": null, "primary": null,
            "actions": [], "controls": [], "detail": [] })
}

fn list(rows: Vec<Value>) -> Value {
    json!({ "kind": "list", "thumb": "poster", "total": null, "items": rows, "empty": null, "more": null, "select": null })
}

fn poster(band: Value) -> Value {
    json!({ "id": "p", "title": "Titre", "subtitle": null, "image": null, "backdrop": null, "badges": [], "band": band,
            "lines": [], "logos": [], "progress": null, "rating": null, "subject": null, "open": null, "primary": null,
            "actions": [] })
}

fn section(children: Vec<Value>) -> Value {
    json!({ "kind": "section", "title": "En cours", "subtitle": null, "collapsed": null, "actions": [], "children": children, "icon": null })
}

#[test]
fn une_arrivee_en_cours_se_relit_toutes_les_dix_secondes_meme_si_la_vue_demandait_plus() {
    let view = doc(
        Some(60_000),
        json!([section(vec![list(vec![row(progress(Some(0.42), "info"))])])]),
    );
    assert_eq!(next_read_ms(&view), Some(LIVE_REFRESH_MS));
    // Une vue qui ne demandait rien : elle aussi, tant que ça avance.
    let silent = doc(
        None,
        json!([section(vec![list(vec![row(progress(Some(0.1), "neutral"))])])]),
    );
    assert_eq!(next_read_ms(&silent), Some(LIVE_REFRESH_MS));
    // Plus pressée que la règle : on garde son rythme.
    let eager = doc(Some(4_000), json!([list(vec![row(progress(Some(0.5), "info"))])]));
    assert_eq!(next_read_ms(&eager), Some(4_000));
}

#[test]
fn le_bandeau_d_une_affiche_qui_se_remplit_compte_comme_une_arrivee() {
    let band = json!({ "label": "Téléchargement · 42 %", "tone": "info", "value": 0.42, "icon": null });
    let grid = json!({ "kind": "grid", "layout": "poster", "row": true, "total": null, "items": [poster(band)],
                       "empty": null, "more": null, "select": null, "seeAll": null });
    assert_eq!(
        next_read_ms(&doc(Some(60_000), json!([section(vec![grid])]))),
        Some(LIVE_REFRESH_MS)
    );
}

#[test]
fn sans_rien_qui_avance_le_rythme_de_l_extension_tel_quel() {
    // Rien de connu, une jauge pleine, une jauge en pause : rien n'avance à l'écran.
    for (value, tone) in [(None, "info"), (Some(1.0), "success"), (Some(0.3), "warning")] {
        let view = doc(Some(60_000), json!([list(vec![row(progress(value, tone))])]));
        assert_eq!(next_read_ms(&view), Some(60_000), "{value:?} {tone}");
    }
    assert_eq!(next_read_ms(&doc(None, json!([list(vec![row(Value::Null)])]))), None);
}
