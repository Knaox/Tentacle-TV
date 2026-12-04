//! La tenue à jour face à un fichier du serveur REMPLACÉ (vague 4K, K-6) : la meilleure qualité se garde,
//! l'ancienne copie ne part qu'une fois la nouvelle complète — jamais un titre sans fichier.

use std::collections::HashMap;

use super::kept::{KeptMusicCollection, KeptMusicTrack};
use super::sync_plan::{SyncInputs, WantedForm, plan_sync};

const KEY: &str = "jf:0123456789abcdef0123456789abcdef";

fn copy(file_id: i64, size: i64, status: &str) -> KeptMusicTrack {
    KeptMusicTrack {
        file_id,
        item_id: "0123456789abcdef0123456789abcdef".to_owned(),
        track_key: KEY.to_owned(),
        origin: "library".to_owned(),
        variant: "original".to_owned(),
        status: status.to_owned(),
        expected_size: Some(size),
        title: "Aube".to_owned(),
        track_json: format!(
            r#"{{"key":"{KEY}","jellyfinId":"0123456789abcdef0123456789abcdef","title":"Aube","availability":"library"}}"#
        ),
        ..KeptMusicTrack::default()
    }
}

fn held() -> Vec<KeptMusicCollection> {
    vec![KeptMusicCollection {
        key: "playlist:jf:p1".to_owned(),
        kind: "playlist".to_owned(),
        title: "Route".to_owned(),
        subtitle: None,
        cover_item_id: None,
        track_keys: vec![KEY.to_owned()],
        updated_at: 0,
    }]
}

fn original(size: Option<i64>) -> Vec<(String, WantedForm)> {
    vec![(
        KEY.to_owned(),
        WantedForm {
            variant: "original".to_owned(),
            preset: None,
            expected_size: size,
            source_version: None,
        },
    )]
}

fn plan(kept: &[KeptMusicTrack], wanted: &[(String, WantedForm)]) -> super::sync_plan::SyncActions {
    let (collections, playlists, twins) = (held(), HashMap::new(), HashMap::new());
    let input = SyncInputs {
        kept,
        collections: &collections,
        playlists: &playlists,
        twins: &twins,
        wanted,
    };
    plan_sync(&input, |_| true)
}

#[test]
fn un_fichier_remplace_cote_serveur_se_regarde_puis_l_ancien_part() {
    // Le serveur annonce un fichier de 9 octets ; la copie en a 3 : elle est d'hier.
    let actions = plan(&[copy(1, 3, "complete")], &original(Some(9)));
    assert_eq!(actions.keep.len(), 1, "la nouvelle qualité se garde");
    assert!(
        actions.remove_file_ids.is_empty(),
        "l'ancienne copie reste tant que la nouvelle n'est pas là"
    );

    // La nouvelle copie est en route : rien ne part, rien ne se redemande.
    let actions = plan(&[copy(1, 3, "complete"), copy(2, 9, "downloading")], &original(Some(9)));
    assert!(actions.keep.is_empty() && actions.remove_file_ids.is_empty());

    // Complète : l'ancienne part.
    let actions = plan(&[copy(1, 3, "complete"), copy(2, 9, "complete")], &original(Some(9)));
    assert!(actions.keep.is_empty());
    assert_eq!(actions.remove_file_ids, [1]);
}

#[test]
fn la_meme_taille_ou_une_taille_inconnue_ne_retransfere_rien() {
    assert!(plan(&[copy(1, 3, "complete")], &original(Some(3))).keep.is_empty());
    assert!(plan(&[copy(1, 3, "complete")], &original(None)).keep.is_empty());
}

/// Vague 4L : un Allégé tiré d'une AUTRE version de la source (un FLAC remplacé par un autre) se regarde ; une copie
/// d'avant la marque (`v=` absent) tient — la mise à jour ne retransfère pas tout ce qui est gardé.
#[test]
fn un_allege_tire_d_une_autre_version_de_la_source_se_regarde() {
    let light = |file_id: i64, version: Option<&str>, status: &str| KeptMusicTrack {
        variant: "light".to_owned(),
        preset: Some("a256".to_owned()),
        source_path: Some(format!(
            "/api/downloads/light/0123456789abcdef0123456789abcdef?mediaSourceId=0123456789abcdef0123456789abcdef&preset=a256{}",
            version.map(|v| format!("&v={v}")).unwrap_or_default()
        )),
        ..copy(file_id, 5, status)
    };
    let wanted = |version: &str| {
        vec![(
            KEY.to_owned(),
            WantedForm {
                variant: "light".to_owned(),
                preset: Some("a256".to_owned()),
                expected_size: None,
                source_version: Some(version.to_owned()),
            },
        )]
    };
    assert_eq!(
        plan(&[light(1, Some("100"), "complete")], &wanted("200")).keep.len(),
        1,
        "l'autre version se garde"
    );
    assert!(
        plan(&[light(1, Some("200"), "complete")], &wanted("200"))
            .keep
            .is_empty()
    );
    assert!(
        plan(&[light(1, None, "complete")], &wanted("200")).keep.is_empty(),
        "une copie d'avant tient"
    );
    let done = plan(
        &[light(1, Some("100"), "complete"), light(2, Some("200"), "complete")],
        &wanted("200"),
    );
    assert_eq!(
        done.remove_file_ids,
        [1],
        "l'ancienne part une fois la nouvelle complète"
    );
}
