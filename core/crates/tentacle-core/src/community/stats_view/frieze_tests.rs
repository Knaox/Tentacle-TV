//! La frise : ce qu'elle dit, et ce qu'elle refuse d'inventer.
use serde_json::{Value, json};

use super::frieze::{Band, Frieze, Unit, days_of};

fn answer(unit: &str, buckets: Value, movies: Value) -> Value {
    json!({
        "timeline": { "unit": unit, "buckets": buckets, "undatedSeconds": 90 },
        "movies": movies,
        "topSeries": [],
    })
}

fn bucket(key: &str, measured: f64, estimated: f64) -> Value {
    json!({ "key": key, "measuredSeconds": measured, "estimatedSeconds": estimated })
}

fn movie(id: &str, seconds: f64, at: &str) -> Value {
    json!({ "id": id, "name": id, "seconds": seconds, "lastPlayedAt": at })
}

fn close(band: Band, from: f32, to: f32) {
    assert!(
        (band.from - from).abs() < 1e-4 && (band.to - to).abs() < 1e-4,
        "{band:?}"
    );
}

#[test]
fn a_month_is_as_tall_as_its_time_and_keeps_its_unknown_part() {
    let raw = answer(
        "month",
        json!([bucket("2026-01", 3000.0, 7000.0), bucket("2026-02", 0.0, 0.0)]),
        json!([
            movie("late", 3000.0, "2026-01-20T20:00:00Z"),
            movie("early", 2000.0, "2026-01-03T20:00:00Z")
        ]),
    );
    let frieze = Frieze::of(&raw, 60).unwrap();
    assert_eq!(
        (frieze.unit, frieze.peak(), frieze.undated),
        (Unit::Month, Some(0), 90.0)
    );
    let january = &frieze.columns[0];
    assert_eq!(january.seconds(), 10_000.0);
    // Dans l'ordre des jours ; la moitié du mois n'a pas de titre daté.
    assert_eq!(frieze.titles[january.bands[0].title].id, "early");
    close(january.bands[0], 0.0, 0.2);
    close(january.bands[1], 0.2, 0.5);
    assert_eq!(january.main_title(), Some(1));
    assert!(frieze.columns[1].bands.is_empty());
}

#[test]
fn a_series_seen_for_months_never_overflows_its_last_one() {
    let raw = answer(
        "month",
        json!([bucket("2026-05", 1000.0, 0.0)]),
        json!([
            movie("saga", 90_000.0, "2026-05-02T10:00:00Z"),
            movie("film", 1000.0, "2026-05-09T10:00:00Z")
        ]),
    );
    let column = Frieze::of(&raw, 0).unwrap().columns.remove(0);
    close(column.bands[0], 0.0, 0.5);
    close(column.bands[1], 0.5, 1.0);
}

#[test]
fn a_late_night_belongs_to_the_day_of_this_device() {
    let raw = answer(
        "day",
        json!([bucket("2026-01-01", 100.0, 0.0), bucket("2026-01-02", 100.0, 0.0)]),
        json!([movie("night", 100.0, "2026-01-01T23:30:00Z")]),
    );
    let paris = Frieze::of(&raw, 60).unwrap();
    assert!(paris.columns[0].bands.is_empty() && paris.columns[1].bands.len() == 1);
    assert_eq!(Frieze::of(&raw, 0).unwrap().columns[0].bands.len(), 1);
}

#[test]
fn a_whole_year_of_days_is_marked_by_its_months() {
    let days = days_of(2026);
    assert_eq!((days.len(), days_of(2028).len()), (365, 366));
    let buckets: Vec<Value> = days.iter().map(|day| bucket(day, 60.0, 0.0)).collect();
    let frieze = Frieze::of(&answer("day", json!(buckets), json!([])), 0).unwrap();
    assert_eq!((0..365).filter(|rank| frieze.labelled(*rank)).count(), 12);
}

#[test]
fn two_years_of_months_are_marked_by_quarters_and_one_by_every_month() {
    let months = |from: i64, count: i64| -> Vec<Value> {
        let key = |at: i64| format!("{:04}-{:02}", 2024 + at / 12, at % 12 + 1);
        (from..from + count).map(|at| bucket(&key(at), 60.0, 0.0)).collect()
    };
    let marks = |frieze: &Frieze| (0..frieze.columns.len()).filter(|rank| frieze.labelled(*rank)).count();
    let two = Frieze::of(&answer("month", json!(months(3, 21)), json!([])), 0).unwrap();
    assert_eq!(marks(&two), 7);
    let one = Frieze::of(&answer("month", json!(months(0, 12)), json!([])), 0).unwrap();
    assert_eq!(marks(&one), 12);
}

#[test]
fn an_empty_year_has_no_peak_and_no_timeline_no_frieze() {
    let raw = answer("month", json!([bucket("2026-01", 0.0, 0.0)]), json!([]));
    assert_eq!(Frieze::of(&raw, 0).unwrap().peak(), None);
    assert!(Frieze::of(&json!({}), 0).is_none());
    assert!(Frieze::of(&answer("day", json!([]), json!([])), 0).is_none());
}
