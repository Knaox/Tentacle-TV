//! Ce que la résolution en ligne demande au serveur — les cas de `trackPrefScope.test.ts` (web).

use crate::playback::tracks::{ScopedItem, TrackPrefScope, track_pref_scope};

const EPISODE: ScopedItem<'static> = ScopedItem {
    id: "ep7",
    kind: Some("Episode"),
    series_id: Some("serie"),
    parent_id: Some("saison2"),
};
const MOVIE: ScopedItem<'static> = ScopedItem {
    id: "film",
    kind: Some("Movie"),
    series_id: None,
    parent_id: Some("dossier"),
};

fn ids(list: &[&str]) -> Vec<String> {
    list.iter().map(|id| (*id).to_owned()).collect()
}

#[test]
fn sans_serie_cochee_le_contenu_la_saison_la_serie_les_ancetres() {
    let ancestors = ids(&["saison2", "serie", "biblio", "racine"]);
    assert_eq!(
        track_pref_scope(&EPISODE, &ancestors, false),
        Some(TrackPrefScope {
            library_id: "saison2".into(),
            library_ids: ids(&["saison2", "serie", "biblio", "racine"]),
            item_id: Some("ep7".into()),
        })
    );
}

#[test]
fn serie_cochee_elle_seule_sans_le_contenu() {
    assert_eq!(
        track_pref_scope(&EPISODE, &ids(&["biblio"]), true),
        Some(TrackPrefScope {
            library_id: "serie".into(),
            library_ids: ids(&["serie"]),
            item_id: None,
        })
    );
}

#[test]
fn un_film_ne_change_pas_meme_serie_cochee() {
    assert_eq!(
        track_pref_scope(&MOVIE, &ids(&["biblio"]), true),
        Some(TrackPrefScope {
            library_id: "dossier".into(),
            library_ids: ids(&["dossier", "biblio"]),
            item_id: Some("film".into()),
        })
    );
}

#[test]
fn sans_aucun_niveau_rien_a_demander() {
    let lone = ScopedItem {
        id: "x",
        ..ScopedItem::default()
    };
    assert_eq!(track_pref_scope(&lone, &[], false), None);
    // Un identifiant vide ne compte pas pour un niveau.
    assert_eq!(track_pref_scope(&lone, &ids(&[""]), false), None);
}
