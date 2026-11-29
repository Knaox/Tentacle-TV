//! `Date.parse` éprouvé sur les dates HTTP et sur la tolérance de V8.

use super::*;

fn utc(text: &str) -> Option<f64> {
    js_date_parse(text).filter(|date| !date.local).map(|date| date.ms)
}

#[test]
fn the_three_http_date_forms_are_read() {
    // RFC 9110 § 5.6.7 : IMF-fixdate, RFC 850, et asctime (sans fuseau : locale pour V8).
    assert_eq!(utc("Sun, 06 Nov 1994 08:49:37 GMT"), Some(784_111_777_000.0));
    assert_eq!(utc("Sunday, 06-Nov-94 08:49:37 GMT"), Some(784_111_777_000.0));
    let asctime = js_date_parse("Sun Nov  6 08:49:37 1994");
    assert_eq!(
        asctime.map(|date| (date.ms, date.local)),
        Some((784_111_777_000.0, true))
    );
    assert_eq!(utc("Thu, 01 Jan 1970 00:00:00 GMT"), Some(0.0));
}

#[test]
fn v8_is_lenient_and_so_are_we() {
    let cases: [(&str, Option<f64>); 16] = [
        ("sun, 06 nov 1994 08:49:37 gmt", Some(784_111_777_000.0)),
        ("Sun, 06 Nov 1994 08:49:37 +0100", Some(784_108_177_000.0)),
        ("Sun, 06 Nov 1994 08:49:37 EST", Some(784_129_777_000.0)),
        ("6 Novembre 1994 08:49:37 GMT", Some(784_111_777_000.0)),
        ("Sun, 06 Nov 1994 8:49:37 pm GMT", Some(784_154_977_000.0)),
        ("Wed, 21 Oct 2015 24:00:00 GMT", Some(1_445_472_000_000.0)),
        ("Wed, 21 Oct 2015 25:00:00 GMT", None),
        ("Wed, 32 Oct 2015 07:28:00 GMT", None),
        ("Tue, 29 Feb 2023 00:00:00 GMT", Some(1_677_628_800_000.0)),
        ("Mon, 01 Jan 0001 00:00:00 GMT", Some(978_307_200_000.0)),
        ("Sun, 06 Nov 50 08:49:37 GMT", Some(-604_422_623_000.0)),
        ("Sun, 06 Nov 1994 08:49:37GMT", None),
        ("Sun, 06 Nov 1994 08:49:37 XYZ", None),
        ("Tue Nov 15 1994 08:12:31 GMT+0100 (CET)", Some(784_883_551_000.0)),
        ("bientôt", None),
        ("", None),
    ];
    for (text, expected) in cases {
        assert_eq!(utc(text), expected, "{text}");
    }
}

#[test]
fn the_ecmascript_form_is_read_first() {
    assert_eq!(utc("1994-11-06T08:49:37.123+01:00"), Some(784_108_177_123.0));
    assert_eq!(utc("1994-11-06"), Some(784_080_000_000.0));
    assert_eq!(utc("+275760-09-13T00:00:00.000Z"), Some(8.64e15));
    assert_eq!(utc("+275760-09-13T00:00:00.001Z"), None);
    assert_eq!(utc("1994-11-06T24:00:01Z"), None);
    // Une date avec heure, sans fuseau : locale.
    assert_eq!(js_date_parse("1994-11-06T08:49:37").map(|date| date.local), Some(true));
}

#[test]
fn an_instant_is_written_in_iso_form() {
    let cases: [(f64, Option<&str>); 9] = [
        (0.0, Some("1970-01-01T00:00:00.000Z")),
        (784_111_777_123.9, Some("1994-11-06T08:49:37.123Z")),
        (-1.0, Some("1969-12-31T23:59:59.999Z")),
        (951_782_400_000.0, Some("2000-02-29T00:00:00.000Z")),
        (253_402_300_800_000.0, Some("+010000-01-01T00:00:00.000Z")),
        (-62_198_755_200_000.0, Some("-000001-01-01T00:00:00.000Z")),
        (8.64e15, Some("+275760-09-13T00:00:00.000Z")),
        (8.64e15 + 1.0, None),
        (f64::NAN, None),
    ];
    for (ms, expected) in cases {
        assert_eq!(js_date_to_iso_string(ms).as_deref(), expected, "{ms}");
    }
}
