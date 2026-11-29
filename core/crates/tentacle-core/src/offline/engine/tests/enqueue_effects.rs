//! Les effets de la mise en file (`enqueue.test.ts`, « effets de la mise en
//! file ») : la fiche, le claim, les paramètres de l'Allégé, l'intention du
//! dialogue — et ce que la page peut laisser de côté.

use super::enqueue::{GIB, accepted, first, item, light};
use super::kit::{count_rows, mark_watched};
use crate::offline::engine::enqueue::{
    EnqueueItem, OfflineEnqueueItemInput, enqueue_batch, normalize_enqueue_item, validate_batch,
};
use crate::offline::engine::paths::CAPACITY_MARGIN_BYTES;
use crate::offline::engine::subs::{OfflineSubtitleSpec, parse_specs};
use crate::offline::engine::testing::database;

#[test]
fn enqueueing_sets_the_meta_the_claim_and_the_light_parameters() {
    let db = database();
    let subtitles = vec![OfflineSubtitleSpec {
        index: 7.0,
        format: "srt".to_owned(),
        lang_tag: "fre".to_owned(),
    }];
    let episode = EnqueueItem {
        kind: "episode".to_owned(),
        series_id: Some("serie1".to_owned()),
        season_id: Some("saison1".to_owned()),
        series_name: Some("Une serie".to_owned()),
        index_number: Some(4),
        parent_index_number: Some(2),
        audio_stream_index: Some(3),
        burn_subtitle_index: Some(5),
        subtitles: Some(subtitles.clone()),
        ..light(None, None)
    };
    accepted(&db, &[episode]);

    let entry = first(&db);
    assert_eq!(entry.series_name.as_deref(), Some("Une serie"));
    assert_eq!((entry.index_number, entry.file.audio_stream_index), (Some(4), Some(3)));
    let raw: String = db
        .query_row("SELECT subtitles_json AS s FROM files", [], |row| row.get(0))
        .expect("la liste interne");
    // Ce que `JSON.stringify` écrivait, à l'octet près — et qui se relit.
    assert_eq!(raw, r#"[{"index":7,"format":"srt","langTag":"fre"}]"#);
    assert_eq!(parse_specs(&raw), subtitles);
}

#[test]
fn the_light_keeps_its_estimate_the_original_its_exact_size() {
    // Sans taille attendue, la barre n'a aucun total à montrer.
    let db = database();
    accepted(&db, &[light(None, Some(700))]);
    assert_eq!(first(&db).file.expected_size, Some(700));

    // L'estimation servirait de contrôle d'intégrité et ferait jeter un fichier pourtant sain.
    let db = database();
    let original = EnqueueItem {
        expected_size: Some(1_234),
        estimated_size: Some(999),
        ..item()
    };
    accepted(&db, &[original]);
    assert_eq!(first(&db).file.expected_size, Some(1_234));
}

#[test]
fn enqueueing_again_applies_what_the_dialog_asked() {
    let db = database();
    accepted(&db, &[item()]);
    mark_watched(&db, "u", "item1");

    // Même titre, mais on coche cette fois « supprimer après visionnage ».
    let asked = EnqueueItem {
        auto_delete_after_watch: true,
        auto_delete_delay_minutes: 45,
        ..item()
    };
    accepted(&db, &[asked]);
    let entry = first(&db);
    assert_eq!(
        (entry.auto_delete_after_watch, entry.auto_delete_delay_minutes),
        (true, 45)
    );
}

#[test]
fn two_accounts_on_the_same_media_make_one_file() {
    let db = database();
    enqueue_batch(&db, "userA", &[item()], 100 * GIB, 1_000, CAPACITY_MARGIN_BYTES).expect("le lot passe");
    enqueue_batch(&db, "userB", &[item()], 100 * GIB, 2_000, CAPACITY_MARGIN_BYTES).expect("le lot passe");
    assert_eq!((count_rows(&db, "files"), count_rows(&db, "claims")), (1, 2));
}

#[test]
fn what_the_page_leaves_out_is_none_and_the_delay_defaults_to_zero() {
    let input: OfflineEnqueueItemInput = serde_json::from_str(
        r#"{"itemId":"item1","mediaSourceId":"ms1","variant":"light","containerExt":"mp4","kind":"episode",
            "autoDeleteAfterWatch":true,"preset":null,"title":null,"estimatedSize":700,
            "subtitles":[{"index":7,"format":"srt","langTag":"fre"}]}"#,
    )
    .expect("l'entrée de la page se lit");
    let normalized = normalize_enqueue_item(input);
    assert_eq!(
        (
            normalized.preset.as_deref(),
            normalized.title.as_deref(),
            normalized.expected_size
        ),
        (None, None, None)
    );
    assert_eq!(
        (normalized.estimated_size, normalized.auto_delete_delay_minutes),
        (Some(700), 0)
    );
    assert_eq!(normalized.subtitles.map(|specs| specs.len()), Some(1));
    // Une variante inconnue se LIT (c'est la validation qui la refuse, par son code).
    let odd: Result<OfflineEnqueueItemInput, _> = serde_json::from_str(
        r#"{"itemId":"i","mediaSourceId":"m","variant":"bogus","containerExt":"mkv","kind":"serie","autoDeleteAfterWatch":false}"#,
    );
    let odd = normalize_enqueue_item(odd.expect("se lit"));
    assert_eq!(
        validate_batch(&[odd]).err().map(|error| error.code()),
        Some("invalid-item")
    );
}
