//! Les règles de `tmdbKey.test.ts` (indice de forme, avis d'un test, d'un enregistrement).

use super::countries::COUNTRIES;
use super::notices::{save_notice, test_notice, tmdb_key_hint};

#[test]
fn hints_at_a_v4_token_or_a_wrong_shape() {
    assert_eq!(tmdb_key_hint(""), None);
    assert_eq!(tmdb_key_hint("  0123456789abcdef0123456789ABCDEF "), None);
    assert_eq!(tmdb_key_hint("eyJhbGciOi"), Some("v4-token"));
    assert_eq!(tmdb_key_hint("Bearer eyJhbGciOi"), Some("v4-token"));
    assert_eq!(tmdb_key_hint("12345"), Some("format"));
}

#[test]
fn says_what_a_test_or_a_save_found() {
    let key = |n: super::MetadataNotice| (n.tone, n.key);
    assert_eq!(key(test_notice("valid", false)), ("success".into(), "testValid".into()));
    assert_eq!(
        key(test_notice("valid", true)),
        ("success".into(), "testValidSaved".into())
    );
    assert_eq!(
        key(test_notice("tmdb-key-invalid", true)),
        ("error".into(), "testInvalidSaved".into())
    );
    assert_eq!(
        key(test_notice("unreachable", false)),
        ("warning".into(), "testUnreachable".into())
    );
    assert_eq!(
        key(test_notice("unsupported", false)),
        ("info".into(), "testUnsupported".into())
    );
    assert_eq!(key(test_notice("", false)), ("error".into(), "testFailed".into()));
    assert_eq!(
        key(save_notice("tmdb-unreachable")),
        ("warning".into(), "saveUnreachable".into())
    );
    assert_eq!(key(save_notice("other")), ("error".into(), "saveFailed".into()));
}

#[test]
fn names_the_countries_in_both_languages() {
    let de = COUNTRIES.iter().find(|(c, ..)| *c == "DE").unwrap();
    assert_eq!((de.1, de.2), ("Allemagne", "Germany"));
    assert!(!COUNTRIES.iter().any(|(c, ..)| *c == "EU"));
}

#[test]
fn finds_a_country_by_code_or_either_name() {
    use super::{CountryOption, filter_country_options};
    let option = |code: &str, name: &str, english: &str| CountryOption {
        code: code.into(),
        name: name.into(),
        english_name: english.into(),
        providers: None,
    };
    let all = [
        option("DE", "Allemagne", "Germany"),
        option("FR", "France", "France"),
        option("DK", "Danemark", "Denmark"),
    ];
    let codes = |q: &str| {
        filter_country_options(&all, q)
            .into_iter()
            .map(|o| o.code)
            .collect::<Vec<_>>()
    };
    assert_eq!(codes(""), ["DE", "FR", "DK"]);
    assert_eq!(codes("germ"), ["DE"]);
    assert_eq!(codes("fr")[0], "FR");
    assert!(codes("zzz").is_empty());
}
