//! Les règles pures de la file hors ligne et de la préférence d'une lecture locale.

use serde_json::json;

use super::LibraryPreference;
use super::pick::{ItemTrackPref, LocalTitle, local_pref_for};
use super::queue::{PendingPref, ServerPref, Settle, TrackValues, effective, photo_of, queue_edit, settle};

fn values(audio: Option<&str>, subtitle: Option<&str>, mode: &str) -> TrackValues {
    TrackValues {
        audio_lang: audio.map(str::to_owned),
        subtitle_lang: subtitle.map(str::to_owned),
        subtitle_mode: mode.to_owned(),
    }
}

fn row(library: &str, values: TrackValues, updated_at: Option<i64>) -> ServerPref {
    ServerPref {
        library_id: library.to_owned(),
        values,
        updated_at,
    }
}

fn pending(library: &str, wanted: Option<TrackValues>, at: i64, base: Option<TrackValues>) -> PendingPref {
    PendingPref {
        library_id: library.to_owned(),
        wanted,
        at,
        base,
    }
}

#[test]
fn la_derniere_valeur_gagne_la_base_reste_celle_du_premier_geste() {
    let photo = vec![row("animes", values(Some("jpn"), Some("fre"), "always"), None)];
    let mut queue = Vec::new();
    queue_edit(
        &mut queue,
        &photo,
        "animes",
        Some(values(Some("jpn"), Some("eng"), "always")),
        100,
    );
    // Une photo reprise entre-temps ne change pas la base : elle dit ce que le serveur avait AVANT.
    let later = vec![row("animes", values(None, None, "none"), None)];
    queue_edit(
        &mut queue,
        &later,
        "animes",
        Some(values(Some("jpn"), Some("ger"), "forced")),
        200,
    );
    assert_eq!(
        queue,
        vec![pending(
            "animes",
            Some(values(Some("jpn"), Some("ger"), "forced")),
            200,
            Some(values(Some("jpn"), Some("fre"), "always")),
        )]
    );
    // Une autre bibliothèque a sa propre entrée ; sans ligne du serveur, pas de base.
    queue_edit(&mut queue, &photo, "films", None, 300);
    assert_eq!(queue.len(), 2);
    assert_eq!(queue[1], pending("films", None, 300, None));
}

#[test]
fn l_appareil_applique_ses_gestes_par_dessus_la_photo() {
    let photo = vec![
        row("animes", values(Some("jpn"), Some("fre"), "always"), None),
        row("films", values(Some("fre"), None, "none"), None),
    ];
    let queue = vec![
        pending("animes", Some(values(Some("jpn"), Some("eng"), "always")), 10, None),
        pending("films", None, 11, None),
        pending("series", Some(values(None, Some("fre"), "forced")), 12, None),
    ];
    let ids: Vec<(String, Option<String>)> = effective(&photo, &queue)
        .into_iter()
        .map(|pref| (pref.library_id, pref.subtitle_lang))
        .collect();
    assert_eq!(
        ids,
        vec![
            ("animes".to_owned(), Some("eng".to_owned())),
            ("series".to_owned(), Some("fre".to_owned())),
        ]
    );
}

#[test]
fn un_conflit_se_tranche_par_horodatage() {
    let base = values(Some("jpn"), Some("fre"), "always");
    let mine = values(Some("jpn"), Some("eng"), "always");
    let elsewhere = values(Some("fre"), None, "none");
    let entry = pending("animes", Some(mine.clone()), 1_000, Some(base.clone()));
    // Le serveur a déjà la valeur : rien à envoyer, quelle que soit sa date.
    assert_eq!(
        settle(&entry, Some(&row("animes", mine, Some(5_000)))),
        Settle::AlreadyThere
    );
    // Changé ailleurs APRÈS le geste : le serveur garde sa valeur.
    assert_eq!(
        settle(&entry, Some(&row("animes", elsewhere.clone(), Some(1_001)))),
        Settle::ServerWins
    );
    // Changé ailleurs AVANT le geste : le geste de l'appareil part ; à égalité aussi.
    assert_eq!(
        settle(&entry, Some(&row("animes", elsewhere.clone(), Some(999)))),
        Settle::Push
    );
    assert_eq!(
        settle(&entry, Some(&row("animes", elsewhere.clone(), Some(1_000)))),
        Settle::Push
    );
    // Sans date (serveur d'avant) : inchangé depuis la base → l'appareil pousse ; changé → il garde.
    assert_eq!(settle(&entry, Some(&row("animes", base, None))), Settle::Push);
    assert_eq!(
        settle(&entry, Some(&row("animes", elsewhere, None))),
        Settle::ServerWins
    );
}

#[test]
fn un_retrait_se_tranche_comme_une_valeur() {
    let base = values(Some("jpn"), Some("fre"), "always");
    let reset = pending("animes", None, 1_000, Some(base.clone()));
    // Déjà absente chez le serveur.
    assert_eq!(settle(&reset, None), Settle::AlreadyThere);
    assert_eq!(settle(&reset, Some(&row("animes", base.clone(), None))), Settle::Push);
    assert_eq!(
        settle(&reset, Some(&row("animes", base, Some(2_000)))),
        Settle::ServerWins
    );
    // Une ligne créée sans serveur, que personne n'a touchée ailleurs : elle part.
    let created = pending("films", Some(values(Some("fre"), None, "none")), 1_000, None);
    assert_eq!(settle(&created, None), Settle::Push);
}

#[test]
fn la_photo_lit_la_date_du_serveur_en_iso_ou_en_millisecondes() {
    let photo = photo_of(&json!([
        { "libraryId": "a", "audioLang": "fre", "subtitleLang": "", "subtitleMode": "none",
          "updatedAt": "2026-12-06T10:00:00.000Z" },
        { "libraryId": "b", "subtitleMode": "always", "updatedAt": 1_765_015_200_000_i64 },
        { "libraryId": "c", "subtitleMode": "forced" },
        { "bogus": true }
    ]));
    assert_eq!(photo.len(), 3);
    assert_eq!(photo[0].updated_at, Some(1_796_551_200_000));
    // Une langue vide vaut « aucune » (comme le serveur la range).
    assert_eq!(photo[0].values.subtitle_lang, None);
    assert_eq!(photo[1].updated_at, Some(1_765_015_200_000));
    assert_eq!(photo[2].updated_at, None);
}

fn pref(library: &str, audio: &str) -> LibraryPreference {
    LibraryPreference {
        library_id: library.to_owned(),
        audio_lang: Some(audio.to_owned()),
        subtitle_lang: None,
        subtitle_mode: "none".to_owned(),
    }
}

#[test]
fn une_lecture_locale_prend_la_serie_puis_le_contenu_puis_la_bibliotheque() {
    let prefs = vec![pref("BIBLIO-1", "fre"), pref("serie", "jpn")];
    let items = vec![ItemTrackPref {
        item_id: "ep7".into(),
        values: values(Some("eng"), Some("eng"), "always"),
    }];
    let title = LocalTitle {
        item_id: "ep7",
        series_id: Some("serie"),
        library_id: Some("biblio1"),
    };
    assert_eq!(
        local_pref_for(&prefs, &items, &[], title).and_then(|v| v.audio_lang),
        Some("jpn".into())
    );
    let no_series = LocalTitle {
        series_id: None,
        ..title
    };
    assert_eq!(
        local_pref_for(&prefs, &items, &[], no_series).and_then(|v| v.audio_lang),
        Some("eng".into())
    );
    let other = LocalTitle {
        item_id: "autre",
        ..no_series
    };
    // La bibliothèque, identifiants comparés sans tirets ni casse.
    assert_eq!(
        local_pref_for(&prefs, &items, &[], other).and_then(|v| v.audio_lang),
        Some("fre".into())
    );
}

#[test]
fn le_repli_sur_l_unique_preference_ne_prend_jamais_une_serie() {
    let title = LocalTitle {
        item_id: "x",
        series_id: None,
        library_id: None,
    };
    let lone = vec![pref("films", "fre")];
    assert_eq!(
        local_pref_for(&lone, &[], &[], title).and_then(|v| v.audio_lang),
        Some("fre".into())
    );
    // Bibliothèques connues : une ligne qui n'en est pas une (une série) n'est pas un repli.
    let series_only = vec![pref("serie", "jpn")];
    let libraries = vec!["films".to_owned()];
    assert_eq!(local_pref_for(&series_only, &[], &libraries, title), None);
    assert_eq!(
        local_pref_for(&lone, &[], &libraries, title).and_then(|v| v.audio_lang),
        Some("fre".into())
    );
    // Deux préférences : pas de repli.
    let two = vec![pref("films", "fre"), pref("animes", "jpn")];
    assert_eq!(local_pref_for(&two, &[], &[], title), None);
}
