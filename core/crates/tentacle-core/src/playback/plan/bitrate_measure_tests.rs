//! La part pure de la mesure du débit : ses règles dites en mots (reprises de
//! `bitrateMeasure.buffered.test.ts`), puis la parité avec le TypeScript sur
//! des scénarios de requêtes.

use serde::Deserialize;

use super::bitrate_measure::{
    BITRATE_CACHE_MS, BITRATE_LATENCY_PROBE_BYTES, BITRATE_TEST_SIZE_BYTES, BITRATE_TEST_TIMEOUT_MS,
    BitrateMeasureMode, BitrateMeasureRun, BitrateMeasured, BitrateSample, bitrate_route_key, bounded_bps,
    cached_bitrate,
};
use crate::parity;
use crate::playback::js_number::js_round;

fn seconds(seconds: f64) -> BitrateSample {
    BitrateSample::Seconds { seconds }
}

/// Mène une mesure sur ces réponses ; rend les tailles demandées et le débit.
fn run(mode: BitrateMeasureMode, samples: &[BitrateSample]) -> (Vec<f64>, Option<f64>) {
    let mut measure = BitrateMeasureRun::new(mode);
    let mut sizes = Vec::new();
    let mut answers = samples.iter();
    while let Some(size) = measure.next_request() {
        sizes.push(size);
        measure.record(*answers.next().unwrap_or(&BitrateSample::Failed));
    }
    assert!(measure.is_done());
    (sizes, measure.result())
}

#[test]
fn a_rate_is_bounded_to_what_is_plausible() {
    assert_eq!(bounded_bps(3_000_000.0, 0.48), Some(50_000_000.0));
    // Durée nulle, négative, ou qui n'est pas un nombre : pas de mesure.
    for seconds in [0.0, -1.0, f64::NAN] {
        assert_eq!(bounded_bps(3_000_000.0, seconds), None);
    }
    // Sous 100 kb/s le réseau était en panne ; au-dessus de 1 Gb/s le corps venait d'un cache.
    assert_eq!(bounded_bps(3_000_000.0, 241.0), None);
    assert_eq!(bounded_bps(3_000_000.0, 0.001), None);
    assert_eq!(bounded_bps(3_000_000.0, 0.024), Some(1_000_000_000.0));
}

#[test]
fn a_buffered_fetch_measures_the_latency_first_then_the_witness_twice() {
    let (sizes, bps) = run(
        BitrateMeasureMode::Buffered,
        &[seconds(0.02), seconds(0.01), seconds(0.5), seconds(0.49)],
    );
    let (probe, witness) = (BITRATE_LATENCY_PROBE_BYTES, BITRATE_TEST_SIZE_BYTES);
    assert_eq!(sizes, [probe, probe, witness, witness]);
    // Le meilleur témoin moins la meilleure sonde : 3 Mo en 0,48 s.
    assert_eq!(bps, Some(50_000_000.0));
}

#[test]
fn a_witness_past_the_delay_after_two_probes_is_an_upper_bound_without_a_second_pass() {
    let (sizes, bps) = run(
        BitrateMeasureMode::Buffered,
        &[seconds(0.034), seconds(0.034), BitrateSample::TimedOut],
    );
    assert_eq!(sizes.len(), 3);
    let ceiling = js_round((3_000_000.0 * 8.0) / (BITRATE_TEST_TIMEOUT_MS / 1_000.0 - 0.034));
    assert_eq!(bps, Some(ceiling));
    // La seconde sonde muette : pas de borne. Une première sonde muette : pas de témoin du tout.
    let silent = [seconds(0.034), BitrateSample::Failed, BitrateSample::TimedOut];
    assert_eq!(run(BitrateMeasureMode::Buffered, &silent).1, None);
    let (sizes, bps) = run(BitrateMeasureMode::Buffered, &[BitrateSample::TimedOut]);
    assert_eq!((sizes.len(), bps), (1, None));
}

#[test]
fn a_streamed_body_is_timed_twice_and_the_best_pass_wins() {
    let (sizes, bps) = run(BitrateMeasureMode::Stream, &[seconds(0.48), seconds(0.3)]);
    assert_eq!(sizes, [BITRATE_TEST_SIZE_BYTES, BITRATE_TEST_SIZE_BYTES]);
    assert_eq!(bps, Some(80_000_000.0));
    // La seconde passe ratée : la première vaut ; la première ratée : rien, sans seconde passe.
    let alone = [seconds(0.48), BitrateSample::Failed];
    assert_eq!(run(BitrateMeasureMode::Stream, &alone).1, Some(50_000_000.0));
    let (sizes, bps) = run(BitrateMeasureMode::Stream, &[BitrateSample::Failed, seconds(0.3)]);
    assert_eq!((sizes.len(), bps), (1, None));
}

#[test]
fn a_measure_is_kept_ten_minutes_and_only_for_the_route_it_was_taken_on() {
    let measured = BitrateMeasured {
        bps: 50_000_000.0,
        at: 1_000.0,
        route: bitrate_route_key(Some("http://jf.lan:8096")),
    };
    let fresh = 1_000.0 + BITRATE_CACHE_MS;
    assert_eq!(cached_bitrate(Some(&measured), None, fresh), Some(50_000_000.0));
    assert_eq!(cached_bitrate(Some(&measured), None, fresh + 1.0), None);
    // Hors du réseau local, ou direct coupé : la lecture repasse par le proxy.
    assert_eq!(cached_bitrate(Some(&measured), Some("proxy"), fresh), None);
    assert_eq!(
        cached_bitrate(Some(&measured), Some("direct:http://jf.lan:8096"), fresh),
        Some(50_000_000.0)
    );
    assert_eq!(cached_bitrate(None, None, fresh), None);
}

/// Une requête d'un scénario : le délai de la réponse, son issue, la lecture du corps.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RequestPlan {
    ms: f64,
    status: String,
    body_ms: f64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Scenario {
    buffered: bool,
    requests: Vec<RequestPlan>,
    prefer_direct: bool,
    measured_direct: Option<String>,
    age_ms: f64,
    read_direct: Option<String>,
}

#[derive(Deserialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
struct Outcome {
    bps: Option<f64>,
    sizes: Vec<f64>,
    route: String,
    cached_for_client: Option<f64>,
    cached_any: Option<f64>,
}

/// Ce que le chronomètre du TypeScript tire d'une requête du scénario.
fn sample_of(plan: &RequestPlan, buffered: bool) -> BitrateSample {
    let ok = plan.status == "ok";
    if buffered {
        // La requête entière, de son départ à la réponse.
        return match (plan.ms >= BITRATE_TEST_TIMEOUT_MS, ok) {
            (true, _) => BitrateSample::TimedOut,
            (false, true) => seconds(plan.ms / 1_000.0),
            (false, false) => BitrateSample::Failed,
        };
    }
    // Le corps seul, compté à l'arrivée des en-têtes ; le délai court sur le tout.
    if !ok {
        BitrateSample::Failed
    } else if plan.ms + plan.body_ms >= BITRATE_TEST_TIMEOUT_MS {
        BitrateSample::TimedOut
    } else {
        seconds(plan.body_ms / 1_000.0)
    }
}

fn play(scenario: &Scenario) -> Outcome {
    let mode = if scenario.buffered {
        BitrateMeasureMode::Buffered
    } else {
        BitrateMeasureMode::Stream
    };
    let samples: Vec<BitrateSample> = (0..4)
        .map(|index| {
            let plan = &scenario.requests[index.min(scenario.requests.len() - 1)];
            sample_of(plan, scenario.buffered)
        })
        .collect();
    let (sizes, bps) = run(mode, &samples);
    // La voie directe n'est mesurée que demandée ET ouverte.
    let route_of = |direct: &Option<String>| bitrate_route_key(direct.as_deref().filter(|_| scenario.prefer_direct));
    let route = route_of(&scenario.measured_direct);
    let measured_at = 5_000.0;
    let measured = bps.map(|bps| BitrateMeasured {
        bps,
        at: measured_at,
        route: route.clone(),
    });
    let read_at = measured_at + scenario.age_ms;
    Outcome {
        bps,
        sizes,
        cached_for_client: cached_bitrate(measured.as_ref(), Some(&route_of(&scenario.read_direct)), read_at),
        cached_any: cached_bitrate(measured.as_ref(), None, read_at),
        route,
    }
}

#[test]
fn matches_the_typescript_measure_on_the_shared_scenarios() {
    let cases = parity::load::<Scenario, Outcome>("playback/bitrateMeasure.cases.json");
    assert!(cases.len() >= 150, "le jeu de cas communs est trop mince");
    for case in cases {
        assert_eq!(play(&case.input), case.expected, "{}", case.name);
    }
}
