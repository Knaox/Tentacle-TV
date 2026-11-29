use super::{decodable, head, sniff, source};

#[test]
fn les_premiers_octets_disent_ce_qu_est_le_corps() {
    assert_eq!(sniff(b""), "corps vide");
    assert_eq!(sniff(b"\xFF\xD8\xFF\xE0\0\x10JFIF"), "JPEG");
    assert_eq!(sniff(b"\x89PNG\r\n\x1a\n\0\0"), "PNG");
    assert_eq!(sniff(b"RIFF\x10\0\0\0WEBPVP8 "), "WebP");
    assert_eq!(sniff(b"GIF89a\x01\0"), "GIF");
    assert_eq!(sniff(b"\0\0\0\x1cftypavif\0\0\0\0"), "AVIF");
    assert_eq!(sniff(b"\0\0\0\x18ftypheic\0\0\0\0"), "HEIC");
    assert_eq!(sniff(b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>"), "SVG");
    assert_eq!(
        sniff(b"\xEF\xBB\xBF  <?xml version=\"1.0\"?>\n<!-- logo -->\n<svg viewBox=\"0 0 1 1\"></svg>"),
        "SVG"
    );
    assert_eq!(sniff(b"<!DOCTYPE html><html><head>"), "HTML");
    assert_eq!(sniff(b"\n<html lang=\"fr\">"), "HTML");
    assert_eq!(sniff(b"<!doctype html><body><svg class=\"icon\"></svg>"), "HTML");
    assert_eq!(sniff(b"<?xml version=\"1.0\"?><Error/>"), "XML");
    assert_eq!(sniff(b"{\"error\":\"not_found\"}"), "JSON");
    assert_eq!(sniff(b"Not Found"), "texte");
    assert_eq!(sniff(&[0x01, 0x02, 0x80, 0x90]), "inconnu");
}

#[test]
fn se_decode_ce_dont_le_decodeur_est_compile_et_le_svg() {
    assert!(decodable(b"\xFF\xD8\xFF\xDB"));
    assert!(decodable(b"\x89PNG\r\n\x1a\n"));
    assert!(decodable(b"RIFF\0\0\0\0WEBPVP8L"));
    assert!(decodable(b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>"));
    assert!(decodable(b"GIF89a\x01\0"));
    // Allumés par GPUI (traits unifiés) : ils se décodaient avant, ils ne sont jamais refusés.
    assert!(decodable(b"BM\0\0\0\0"));
    assert!(decodable(b"II*\0\x08\0"));
    for refused in [&b""[..], b"<!doctype html>", b"{}", b"\0\0\0\x1cftypavif"] {
        assert!(!decodable(refused), "{refused:?}");
    }
}

#[test]
fn les_huit_premiers_octets_en_hexadecimal() {
    assert_eq!(head(b"<!doctype html>"), "3c 21 64 6f 63 74 79 70");
    assert_eq!(head(b"\x89P"), "89 50");
    assert_eq!(head(b""), "—");
}

#[test]
fn la_source_se_lit_dans_le_chemin_sans_hote_ni_identifiant_ni_jeton() {
    let cases = [
        (
            "https://serveur.exemple.fr/Items/0123456789abcdef0123456789abcdef/Images/Logo?tag=abc&api_key=SECRET",
            "Jellyfin, Logo",
        ),
        (
            "http://192.0.2.1:8096/jellyfin/Items/0123abcd/Images/Backdrop/0?maxHeight=1080",
            "Jellyfin, Backdrop",
        ),
        (
            "https://serveur.exemple.fr/api/jellyfin/Items/0123abcd/Images/Primary?ApiKey=SECRET",
            "Jellyfin par le relais du serveur, Primary",
        ),
        (
            "https://serveur.exemple.fr/api/music/artwork/0123abcd?tag=t&ApiKey=SECRET",
            "Octave (serveur)",
        ),
        (
            "https://serveur.exemple.fr/api/plugins/vigie/poster/0123abcd.svg",
            "extension « vigie », .svg",
        ),
        ("https://serveur.exemple.fr/api/plugins/0123-ABCD/x", "extension"),
        (
            "https://serveur.exemple.fr/avatars/houle-dune.webp",
            "avatar de la troupe, .webp",
        ),
        (
            "https://image.tmdb.org/t/p/w342/abcdef.jpg",
            "autre hôte ou chemin, .jpg",
        ),
        ("file:///Users/a/Mes%20vignettes/x.jpg", "fichier local, .jpg"),
        ("data:image/svg+xml;utf8,<svg/>", "adresse data:"),
    ];
    for (url, expected) in cases {
        let said = source(url);
        assert_eq!(said, expected, "{url}");
        for secret in [
            "SECRET",
            "serveur.exemple",
            "192.0.2.1",
            "0123",
            "tmdb",
            "abcdef",
            "houle",
        ] {
            assert!(!said.contains(secret), "{said} révèle {secret}");
        }
    }
}
