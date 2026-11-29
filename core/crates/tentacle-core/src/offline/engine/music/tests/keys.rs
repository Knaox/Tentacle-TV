//! Identifiants et adresses : les valeurs attendues sont celles que rend le
//! TypeScript (`musicKeep.ts`, calculées avec `tsx` sur le module même, le
//! 13/11) — l'empreinte NOMME DES FICHIERS, elle se vérifie à l'octet près.

use crate::offline::engine::music::art_url::is_public_art_url;
use crate::offline::engine::music::keys::{is_server_path, music_item_id};

const JF: &str = "0123456789abcdef0123456789abcdef";

#[test]
fn a_library_track_keeps_its_jellyfin_id_and_an_external_one_the_typescript_digest() {
    let cases: [(String, Option<&str>); 17] = [
        (format!("jf:{JF}"), Some(JF)),
        ("jf:01234567-89AB-cdef-0123-456789abcdef".to_owned(), Some(JF)),
        ("jf:../../etc".to_owned(), None),
        ("jf:0123456789abcdef0123456789abcde".to_owned(), None),
        ("autre".to_owned(), None),
        ("ext:a".to_owned(), None),
        ("ext:ab".to_owned(), None),
        ("ext:abc".to_owned(), Some("ext-16a253feff4a30d4a9bb2ddabd8c5b3c")),
        (
            "ext:sillon:ytm:t:dQw4w9WgXcQ".to_owned(),
            Some("ext-f96a3663684044995effe47f4fd4c0d1"),
        ),
        (
            "ext:sillon:ytm:t:a".to_owned(),
            Some("ext-927d1f5e6db8d2489eb6dd4a722dc640"),
        ),
        (
            "ext:sillon:ytm:t:b".to_owned(),
            Some("ext-917d1dcb70b8d7019db6dbb7752dcaf9"),
        ),
        (
            "ext:sillon:rec:11111111-2222-3333-4444-555555555555~rel:66666666-7777-8888-9999-000000000000".to_owned(),
            Some("ext-93980e50226ca27af17c1aa4edf8c852"),
        ),
        // Hors du plan de base : l'empreinte suit les UNITÉS UTF-16 (`charCodeAt`), pas les octets.
        (
            "ext:sillon:été:Æon—🎵".to_owned(),
            Some("ext-181749af89567de5bfada983a471bbcd"),
        ),
        (
            format!("ext:{}", "x".repeat(396)),
            Some("ext-b2eaddcab3b098dcccc0a61e36a38cd4"),
        ),
        (format!("ext:{}", "x".repeat(397)), None),
        // 4 + 2 × 198 = 400 unités : admis ; une de plus, refusé.
        (
            format!("ext:{}", "🎵".repeat(198)),
            Some("ext-7efa557ad2485024e961e80e14b3209c"),
        ),
        (format!("ext:{}", "🎵".repeat(199)), None),
    ];
    for (key, expected) in cases {
        assert_eq!(music_item_id(&key).as_deref(), expected, "{key}");
    }
}

#[test]
fn only_a_tentacle_server_path_is_admitted() {
    let cases: [(String, bool); 18] = [
        ("/api/plugins/sillon/music/offline/abc".to_owned(), true),
        ("https://ailleurs.exemple/x".to_owned(), false),
        ("//ailleurs.exemple/api/x".to_owned(), false),
        ("/api/../secret".to_owned(), false),
        ("/autre/chose".to_owned(), false),
        (
            "/api/plugins/sillon/music/art/q/7ccc7db2f0e090e3/250?ar=D.Meletis&ti=Giyu+VS+Akaza+-+Tomioka+Slayer+Mark+-+%28From+%27Demon+Slayer+Infinity+Castle%27%29&al=Giyu+VS+Akaza".to_owned(),
            true,
        ),
        ("/api/x?a=b*c".to_owned(), true),
        ("/api/x?a=<b>".to_owned(), false),
        ("/api/".to_owned(), false),
        ("/api/x?".to_owned(), true),
        ("/api/x?a?b".to_owned(), false),
        ("/api/x\n".to_owned(), false),
        ("/api/x y".to_owned(), false),
        ("/api/a//b".to_owned(), false),
        ("/api/a..b".to_owned(), false),
        (format!("/api/{}", "a".repeat(595)), true),
        (format!("/api/{}", "a".repeat(596)), false),
        ("/api/é".to_owned(), false),
    ];
    for (path, expected) in cases {
        assert_eq!(is_server_path(&path), expected, "{path}");
    }
}

#[test]
fn an_artwork_from_elsewhere_is_public_https_and_never_carries_a_token() {
    let cases: [(String, bool); 40] = [
        ("https://lh3.googleusercontent.com/abc=w544-h544".to_owned(), true),
        ("http://ailleurs.exemple/a.jpg".to_owned(), false),
        ("https://u:p@ailleurs.exemple/a.jpg".to_owned(), false),
        ("https://u@ailleurs.exemple/a.jpg".to_owned(), false),
        ("https://:p@ailleurs.exemple/a.jpg".to_owned(), false),
        ("https://@ailleurs.exemple/a.jpg".to_owned(), true),
        ("https://:@ailleurs.exemple/a.jpg".to_owned(), true),
        ("https://ailleurs.exemple/a.jpg?token=x".to_owned(), false),
        ("https://ailleurs.exemple/a.jpg?a=1&API_KEY=x".to_owned(), false),
        ("https://ailleurs.exemple/a.jpg?apikey=x".to_owned(), false),
        ("https://ailleurs.exemple/a.jpg?mytoken=x".to_owned(), true),
        ("https://ailleurs.exemple/a.jpg#?token=x".to_owned(), true),
        ("https://ailleurs.exemple/a.jpg?to\nken=x".to_owned(), false),
        ("https://ailleurs.exemple/a.jpg?to\tken=x".to_owned(), false),
        (format!("https://ailleurs.exemple/{}", "a".repeat(600)), false),
        (format!("https://ailleurs.exemple/{}", "a".repeat(575)), true),
        ("https://".to_owned(), false),
        ("https:///x".to_owned(), true),
        ("https://a b/x".to_owned(), false),
        ("https://exemple.com:99999/x".to_owned(), false),
        ("https://exemple.com:443/x".to_owned(), true),
        ("https://exemple.com:/x".to_owned(), true),
        ("https://exemple.com:8a/x".to_owned(), false),
        ("https://[::1]/x".to_owned(), true),
        ("https://[::1/x".to_owned(), false),
        ("https://exemple.com\\a.jpg".to_owned(), true),
        ("https://ex<mple.com/a".to_owned(), false),
        ("https://exemple.com/a b.jpg".to_owned(), true),
        ("https://Éxemple.com/a.jpg".to_owned(), true),
        ("https://1.2.3.999/a".to_owned(), false),
        ("https://exemple.09/a".to_owned(), false),
        ("https://%41.com/a".to_owned(), true),
        ("https://a%2Fb.com/a".to_owned(), false),
        ("HTTPS://exemple.com/a".to_owned(), false),
        ("https://exemple.com".to_owned(), true),
        ("https://exemple.com?token=1".to_owned(), false),
        ("https://u%40x@exemple.com/a".to_owned(), false),
        ("https://a@b@exemple.com/a".to_owned(), false),
        ("https://exemple.com:0/a".to_owned(), true),
        ("https://exemple.com:/a?x&token=2".to_owned(), false),
    ];
    for (url, expected) in cases {
        assert_eq!(is_public_art_url(&url), expected, "{url}");
    }
}
