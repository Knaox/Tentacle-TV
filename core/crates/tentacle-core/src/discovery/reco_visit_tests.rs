//! La page de la visite : ce qui remplace l'écran, ce qui attend, ce qui mérite la pastille.

use serde_json::json;

use super::*;
use crate::discovery::reco_view::reco_page_view;
use crate::session::Provider;

fn page(rows: serde_json::Value, providers: &[i64]) -> RecoPageView {
    let page = json!({ "state": "ready", "rows": rows, "filter": { "providers": providers } });
    reco_page_view(Provider::Tentacle, &page, |id: &str| format!("jf:{id}"))
}

fn row(key: &str, items: &[&str]) -> serde_json::Value {
    json!({ "key": key, "items": items.iter().map(|k| json!({ "key": k, "title": k, "jellyfinItemId": k })).collect::<Vec<_>>() })
}

#[test]
fn a_recomputed_page_waits_unless_the_screen_has_nothing_personal_or_the_user_changed_something() {
    let shown = page(json!([row("forYou", &["a", "b"])]), &[]);
    let served = page(json!([row("forYou", &["a", "c"])]), &[]);
    assert_eq!(
        served_page_verdict(None, Some(&served), false),
        ServedPageVerdict::Adopt
    );
    assert_eq!(
        served_page_verdict(Some(&shown), Some(&shown.clone()), false),
        ServedPageVerdict::Keep
    );
    assert_eq!(
        served_page_verdict(Some(&shown), Some(&served), false),
        ServedPageVerdict::Hold
    );
    assert_eq!(
        served_page_verdict(Some(&shown), Some(&served), true),
        ServedPageVerdict::Adopt
    );
    let filtered = page(json!([row("forYou", &["a", "c"])]), &[8]);
    assert_eq!(
        served_page_verdict(Some(&shown), Some(&filtered), false),
        ServedPageVerdict::Adopt
    );
    let headed = page(json!([row("trendingNow", &["t"]), row("forYou", &["a", "b"])]), &[]);
    assert_eq!(
        served_page_verdict(Some(&shown), Some(&headed), false),
        ServedPageVerdict::Adopt
    );
    let provisional = page(json!([row("bestOfLibrary", &["x"])]), &[]);
    assert_eq!(
        served_page_verdict(Some(&provisional), Some(&served), false),
        ServedPageVerdict::Adopt
    );
}

#[test]
fn only_a_new_row_or_title_deserves_the_pill() {
    let shown = page(json!([row("forYou", &["a", "b"])]), &[]);
    assert!(has_new_reco_content(
        &shown,
        &page(json!([row("forYou", &["a", "c"])]), &[])
    ));
    assert!(has_new_reco_content(
        &shown,
        &page(json!([row("forYou", &["a"]), row("discover", &["b"])]), &[])
    ));
    assert!(
        !has_new_reco_content(&shown, &page(json!([row("forYou", &["b", "a"])]), &[])),
        "réordonner"
    );
    assert!(
        !has_new_reco_content(&shown, &page(json!([row("forYou", &["a"])]), &[])),
        "retirer"
    );
}
