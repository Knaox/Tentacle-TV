//! Le préchargement en volume dit en mots (`prefetchVolume.test.ts`), puis
//! la parité sur les cas communs.

use serde::Deserialize;
use serde_json::json;

use super::parity_json::assert_same_json;
use super::prefetch_volume::{
    BufferedEndInput, LoadedRange, PREFETCH_VOLUME, PrefetchStreamSize, av_player_forward_buffer_sec, buffered_end,
    prism_prefetch, stream_byte_rate,
};
use crate::parity;

const MB: f64 = 1024.0 * 1024.0;

fn size(size_bytes: Option<f64>, duration_sec: Option<f64>, bitrate_bps: Option<f64>) -> PrefetchStreamSize {
    PrefetchStreamSize {
        size_bytes,
        duration_sec,
        bitrate_bps,
    }
}

fn bar(position: f64, playable: f64, ranges: &[(f64, f64)], duration_sec: Option<f64>) -> f64 {
    buffered_end(&BufferedEndInput {
        position,
        playable,
        ranges: Some(
            ranges
                .iter()
                .map(|(start, end)| LoadedRange {
                    start: *start,
                    end: *end,
                })
                .collect(),
        ),
        duration_sec,
        slack_sec: None,
    })
}

#[test]
fn the_file_size_over_its_duration_first_then_the_announced_bitrate() {
    let rate = stream_byte_rate(&size(Some(200.0 * MB), Some(1200.0), Some(99_000_000.0)));
    assert_eq!(rate, Some((200.0 * MB) / 1200.0));
    assert_eq!(
        stream_byte_rate(&size(None, None, Some(8_000_000.0))),
        Some(1_000_000.0)
    );
    assert_eq!(
        stream_byte_rate(&size(Some(200.0 * MB), None, Some(8_000_000.0))),
        Some(1_000_000.0)
    );
    assert_eq!(stream_byte_rate(&size(None, None, None)), None);
    assert_eq!(stream_byte_rate(&size(Some(0.0), Some(0.0), Some(f64::NAN))), None);
}

#[test]
fn the_memory_budget_in_seconds_of_this_bitrate_never_below_the_old_floor() {
    // 20 Mb/s = 2,5 Mo/s → 256 Mio ≈ 107 s.
    assert_eq!(
        av_player_forward_buffer_sec(false, Some(2_500_000.0), Some(7200.0)),
        ((256.0 * MB) / 2_500_000.0).floor()
    );
    // Un épisode plus petit que le budget se précharge EN ENTIER.
    let rate = stream_byte_rate(&size(Some(200.0 * MB), Some(1200.0), None));
    assert_eq!(av_player_forward_buffer_sec(false, rate, Some(1200.0)), 1200.0);
    // 4K remux à 120 Mb/s : 256 Mio ≈ 17 s → plancher.
    assert_eq!(
        av_player_forward_buffer_sec(false, Some(15_000_000.0), Some(7200.0)),
        30.0
    );
    assert_eq!(av_player_forward_buffer_sec(false, None, None), 30.0);
    // Bouclage PrismCore : 10 s en mémoire, l'avance est sur le disque.
    assert_eq!(av_player_forward_buffer_sec(true, Some(100.0), Some(7200.0)), 10.0);
}

#[test]
fn the_disk_budget_in_seconds_and_a_retention_always_above_the_lead() {
    let prism = prism_prefetch(Some(8_000_000.0), Some(7200.0));
    assert_eq!(prism.producer_lead_sec, ((1024.0 * MB) / 8_000_000.0).floor());
    let rate = stream_byte_rate(&size(Some(800.0 * MB), Some(2700.0), None));
    assert_eq!(prism_prefetch(rate, Some(2700.0)).producer_lead_sec, 2700.0);
    assert_eq!(prism_prefetch(None, None).producer_lead_sec, 30.0);
    assert_eq!(
        prism_prefetch(Some(100_000_000.0), Some(7200.0)).producer_lead_sec,
        30.0
    );
    assert_eq!(
        prism.segment_cache_bytes,
        PREFETCH_VOLUME.disk_bytes + PREFETCH_VOLUME.disk_margin_bytes
    );
}

#[test]
fn the_bar_follows_the_range_that_contains_the_position() {
    assert_eq!(bar(100.0, 160.0, &[], Some(1200.0)), 160.0);
    // Jamais derrière la position.
    assert_eq!(bar(100.0, 0.0, &[], None), 100.0);
    assert_eq!(bar(100.0, 110.0, &[(0.0, 540.0)], Some(1200.0)), 540.0);
    // Un bloc écrit plus loin, après un saut, n'est pas de l'avance continue.
    assert_eq!(bar(100.0, 110.0, &[(600.0, 900.0)], None), 110.0);
    // Des intervalles qui se suivent à un segment près s'enchaînent, dans n'importe quel ordre.
    assert_eq!(bar(10.0, 20.0, &[(306.0, 500.0), (0.0, 300.0)], None), 500.0);
    // Jamais au-delà de la durée.
    assert_eq!(bar(10.0, 20.0, &[(0.0, 1300.0)], Some(1200.0)), 1200.0);
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Input {
    size: PrefetchStreamSize,
    loopback: bool,
    #[serde(default)]
    byte_rate: Option<f64>,
    bar: BufferedEndInput,
}

#[test]
fn matches_the_typescript_rule_on_the_shared_cases() {
    let cases = parity::load::<Input, serde_json::Value>("playback/recovery.prefetchVolume.cases.json");
    assert!(cases.len() >= 150, "le jeu de cas communs est trop mince");
    for case in cases {
        let input = &case.input;
        let duration_sec = input.size.duration_sec;
        let actual = json!({
            "byteRate": stream_byte_rate(&input.size),
            "forward": av_player_forward_buffer_sec(input.loopback, input.byte_rate, duration_sec),
            "prism": prism_prefetch(input.byte_rate, duration_sec),
            "end": buffered_end(&input.bar),
            "volume": PREFETCH_VOLUME,
        });
        assert_same_json(&actual, &case.expected, &case.name);
    }
}
