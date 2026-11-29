//! Les cas de `musicImport.test.ts`, à l'identique : la liste fermée des liens.

use super::links::{recognize_import_url, recognize_tentacle_share};

#[test]
fn the_closed_list_of_links() {
    let cases = [
        (
            "https://open.spotify.com/playlist/37i9dQZF1DXcBWIGoYBM5M?si=abc",
            "spotify",
            "playlist",
            "37i9dQZF1DXcBWIGoYBM5M",
        ),
        (
            "https://open.spotify.com/intl-fr/playlist/37i9dQZF1DXcBWIGoYBM5M",
            "spotify",
            "playlist",
            "37i9dQZF1DXcBWIGoYBM5M",
        ),
        (
            "https://open.spotify.com/embed/album/4aawyAB9vmqN3uQ7FjRGTy",
            "spotify",
            "album",
            "4aawyAB9vmqN3uQ7FjRGTy",
        ),
        (
            "spotify:playlist:37i9dQZF1DXcBWIGoYBM5M",
            "spotify",
            "playlist",
            "37i9dQZF1DXcBWIGoYBM5M",
        ),
        (
            "https://music.apple.com/fr/playlist/todays-hits/pl.f4d106fed2bd41149aaacabb233eb5eb",
            "apple",
            "playlist",
            "pl.f4d106fed2bd41149aaacabb233eb5eb",
        ),
        (
            "https://music.apple.com/us/album/housewife/6822497770",
            "apple",
            "album",
            "6822497770",
        ),
        (
            "https://www.deezer.com/fr/playlist/1109890291",
            "deezer",
            "playlist",
            "1109890291",
        ),
        ("https://deezer.com/album/302127", "deezer", "album", "302127"),
        ("https://link.deezer.com/s/31abcDEF", "deezer", "short", "31abcDEF"),
        ("https://spotify.link/AbCdEf123", "spotify", "short", "AbCdEf123"),
        (
            "https://music.youtube.com/playlist?list=PLx0sYbCqOb8TBPRdmBHs5Iftvv9TPboYG",
            "youtube",
            "playlist",
            "PLx0sYbCqOb8TBPRdmBHs5Iftvv9TPboYG",
        ),
        (
            "https://www.youtube.com/watch?v=abc&list=OLAK5uy_kdpYi8fFeMV1Mm9gHgvf3BU1x5Q",
            "youtube",
            "playlist",
            "OLAK5uy_kdpYi8fFeMV1Mm9gHgvf3BU1x5Q",
        ),
    ];
    for (input, source, kind, id) in cases {
        let found = recognize_import_url(input).unwrap_or_else(|| panic!("{input}"));
        assert_eq!(
            (found.source.as_str(), found.kind.as_str(), found.id.as_str()),
            (source, kind, id),
            "{input}"
        );
    }
}

#[test]
fn a_canonical_link_on_a_listed_host() {
    let url = |input: &str| recognize_import_url(input).map(|found| found.url);
    assert_eq!(
        url("http://www.deezer.com/en/playlist/42?utm=x").as_deref(),
        Some("https://www.deezer.com/playlist/42")
    );
    assert_eq!(
        url("https://music.apple.com/fr/playlist/x/pl.u-abcdefgh12").as_deref(),
        Some("https://music.apple.com/fr/playlist/x/pl.u-abcdefgh12")
    );
}

#[test]
fn everything_else_is_refused() {
    let long = format!("https://open.spotify.com/playlist/{}", "a".repeat(3000));
    for input in [
        "https://evil.example/playlist/37i9dQZF1DXcBWIGoYBM5M",
        "https://open.spotify.com.evil.example/playlist/37i9dQZF1DXcBWIGoYBM5M",
        "https://open.spotify.com/track/37i9dQZF1DXcBWIGoYBM5M",
        "https://open.spotify.com/playlist/../../x",
        "https://music.apple.com/fr/playlist/x/6822497770",
        "https://www.deezer.com/playlist/abc",
        "file:///etc/passwd",
        "ftp://www.deezer.com/playlist/1",
        "https://127.0.0.1/playlist/1",
        "pas un lien",
        long.as_str(),
    ] {
        assert_eq!(recognize_import_url(input), None, "{input}");
    }
}

#[test]
fn a_tentacle_share_keeps_its_origin_and_prefix() {
    let token = "AbCdEfGhIjKlMnOpQrStUv";
    let found = recognize_tentacle_share(&format!("http://192.0.2.7:3001/app/octave/share/{token}/")).expect("reconnu");
    assert_eq!(found.url, format!("http://192.0.2.7:3001/app/octave/share/{token}"));
    assert_eq!(
        recognize_import_url(&format!("https://tv.example/octave/share/{token}")).map(|f| f.source),
        Some("tentacle".into())
    );
    assert_eq!(
        recognize_tentacle_share(&format!("https://u:p@tv.example/octave/share/{token}")),
        None
    );
    assert_eq!(recognize_tentacle_share("https://tv.example/octave/share/court"), None);
}
