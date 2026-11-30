//! La jaquette du moteur contre celle du TypeScript (`musicMosaic.ts`) : vecteurs tirés de la règle
//! partagée (mêmes titres, même graine, mêmes jours) — un écart ferait deux jaquettes pour une playlist.

use serde_json::json;

use super::{album_key, artwork_owner, candidates, pick};
use crate::octave::track::Track;

const NOW: i64 = 1793188800000;
const DAY: i64 = 86_400_000;

fn track(album: &str, artist: &str, own: &str, album_id: Option<&str>) -> Track {
    let id = album_id.map(str::to_owned);
    let value = json!({ "album": { "title": format!("Album {album}"), "jellyfinId": id },
        "artists": [{ "name": artist, "jellyfinId": format!("ar{artist}") }],
        "artworkUrl": format!("/api/music/artwork/{own}?tag=t") });
    serde_json::from_value(value).expect("un titre")
}

fn playlist(n: usize, artists: usize) -> Vec<Track> {
    (0..n)
        .flat_map(|k| {
            let (album, artist) = (k.to_string(), (k % artists).to_string());
            let id = format!("al{album}");
            [
                track(&album, &artist, &format!("t{k}a"), Some(&id)),
                track(&album, &artist, &format!("t{k}b"), Some(&id)),
            ]
        })
        .collect()
}

fn mosaic(tracks: &[Track], subject: &str, now: i64) -> Vec<String> {
    pick(
        &candidates(tracks, |t| t.text("artworkUrl").map(str::to_owned)),
        subject,
        now,
    )
    .iter()
    .map(|url| {
        url.split("/artwork/")
            .nth(1)
            .and_then(|rest| rest.split('?').next())
            .unwrap_or("")
            .to_owned()
    })
    .collect()
}

#[test]
fn la_jaquette_est_celle_du_typescript() {
    let expected: [(&str, &[&str]); 19] = [
        ("3-3-0", &["t0a"]),
        ("3-3-1", &["t2a"]),
        ("3-3-7", &["t1a"]),
        ("4-4-0", &["t3a", "t0a", "t2a", "t1a"]),
        ("4-4-1", &["t3a", "t2a", "t0a", "t1a"]),
        ("4-4-7", &["t1a", "t3a", "t0a", "t2a"]),
        ("12-12-0", &["t11a", "t4a", "t6a", "t9a"]),
        ("12-12-1", &["t8a", "t4a", "t3a", "t2a"]),
        ("12-12-7", &["t10a", "t5a", "t1a", "t4a"]),
        ("20-4-0", &["t16a", "t15a", "t6a", "t17a"]),
        ("20-4-1", &["t19a", "t4a", "t14a", "t5a"]),
        ("20-4-7", &["t17a", "t10a", "t12a", "t7a"]),
        ("50-50-0", &["t42a", "t33a", "t21a", "t15a"]),
        ("50-50-1", &["t49a", "t28a", "t27a", "t15a"]),
        ("50-50-7", &["t49a", "t10a", "t5a", "t39a"]),
        ("6-1-0", &["t4a", "t5a", "t3a", "t0a"]),
        ("6-1-1", &["t4a", "t3a", "t2a", "t5a"]),
        ("6-1-7", &["t5a", "t1a", "t4a", "t3a"]),
        ("noid", &["5", "1", "4", "3"]),
    ];
    for (name, want) in expected {
        let got = if name == "noid" {
            let letters = [
                ("a", "x", "1"),
                ("b", "y", "2"),
                ("c", "z", "3"),
                ("d", "w", "4"),
                ("é", "v", "5"),
            ];
            let tracks: Vec<Track> = letters.iter().map(|(a, b, c)| track(a, b, c, None)).collect();
            mosaic(&tracks, "016730ba", NOW)
        } else {
            let parts: Vec<usize> = name.split('-').map(|part| part.parse().expect("un nombre")).collect();
            mosaic(&playlist(parts[0], parts[1]), "p", NOW + parts[2] as i64 * DAY)
        };
        assert_eq!(got, want, "{name}");
    }
}

#[test]
fn une_pochette_d_artiste_n_est_pas_candidate() {
    let mut artist = track("b", "x", "arx", Some("alb"));
    artist
        .0
        .insert("artworkUrl".to_owned(), json!("/api/music/artwork/arx?tag=1"));
    let tracks = [track("a", "x", "1", Some("ala")), artist];
    let found = candidates(&tracks, |t| t.text("artworkUrl").map(str::to_owned));
    assert_eq!(found.iter().map(|c| c.album.as_str()).collect::<Vec<_>>(), ["jf:ala"]);
}

#[test]
fn l_image_montree_peut_etre_locale() {
    let tracks = [track("a", "x", "1", Some("ala")), track("b", "y", "2", Some("alb"))];
    let found = candidates(&tracks, |t| {
        t.text("artworkUrl")
            .filter(|u| u.contains("/1?"))
            .map(|_| "file:///a.jpg".to_owned())
    });
    assert_eq!(
        found.iter().map(|c| c.url.as_str()).collect::<Vec<_>>(),
        ["file:///a.jpg"]
    );
    assert!(pick(&[], "p", NOW).is_empty());
}

#[test]
fn identites_et_proprietaires() {
    assert_eq!(artwork_owner("/api/music/artwork/AB-CD?tag=1").as_deref(), Some("abcd"));
    assert_eq!(artwork_owner("https://example.org/cover.jpg"), None);
    assert_eq!(album_key(&track("a", "x", "1", None)).as_deref(), Some("t:album a|x"));
}
