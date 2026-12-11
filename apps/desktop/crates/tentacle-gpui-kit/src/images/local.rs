//! Une image d'un FICHIER local (`file://…`) — les vignettes des titres gardés hors ligne (`fiche`) :
//! lue sur le disque hors du fil de l'interface, puis décodée, plafonnée, fondue et gardée comme
//! toute autre (même `ImageBox`, même cache). Ses octets ne vont pas au cache des encodées : le
//! disque les rend à chaque demande, sans réseau.
use std::path::PathBuf;

/// Le chemin d'une adresse `file://` (les `%XX` décodés), `None` pour toute autre adresse.
pub(super) fn path(url: &str) -> Option<PathBuf> {
    let rest = url.strip_prefix("file://")?;
    // Un `?` brut ouvre la requête (`file_url` échappe celui d'un nom en `%3F`) : une VERSION de
    // l'adresse (`?v=…` : la photo du compte gardée hors ligne), jamais une part du chemin.
    let rest = rest.split_once('?').map_or(rest, |(path, _)| path);
    // `file://localhost/…` vaut `file:///…`.
    let rest = rest.strip_prefix("localhost").unwrap_or(rest);
    let bytes = rest.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        let hex = |at: usize| bytes.get(at).and_then(|b| (*b as char).to_digit(16));
        match (bytes[index], hex(index + 1), hex(index + 2)) {
            (b'%', Some(high), Some(low)) => {
                out.push((high * 16 + low) as u8);
                index += 3;
            }
            (byte, _, _) => {
                out.push(byte);
                index += 1;
            }
        }
    }
    let text = String::from_utf8(out).ok()?;
    // Windows : `file:///C:/…` — le chemin est `C:/…`, sans la barre qui précède le lecteur.
    let drive = text.as_bytes();
    let text = if drive.len() > 2 && drive[0] == b'/' && drive[1].is_ascii_alphabetic() && drive[2] == b':' {
        text[1..].to_owned()
    } else {
        text
    };
    Some(PathBuf::from(text))
}

/// L'adresse `file://` d'un chemin du disque (le pendant de `path`, `%` et espaces échappés).
pub fn file_url(path: &std::path::Path) -> String {
    let text = path.to_string_lossy().replace('\\', "/");
    let mut out = String::from("file://");
    if !text.starts_with('/') {
        out.push('/');
    }
    for ch in text.chars() {
        match ch {
            '%' => out.push_str("%25"),
            ' ' => out.push_str("%20"),
            '#' => out.push_str("%23"),
            '?' => out.push_str("%3F"),
            other => out.push(other),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{file_url, path};

    #[test]
    fn un_chemin_windows_fait_l_aller_retour() {
        let url = file_url(std::path::Path::new(r"C:\Users\a\Mes vignettes\x#1.jpg"));
        assert_eq!(url, "file:///C:/Users/a/Mes%20vignettes/x%231.jpg");
        assert_eq!(path(&url), Some(PathBuf::from("C:/Users/a/Mes vignettes/x#1.jpg")));
    }
    use std::path::PathBuf;

    #[test]
    fn une_adresse_de_fichier_devient_son_chemin() {
        assert_eq!(
            path("file:///Users/a/Mes%20vignettes/t%C3%AAte.jpg"),
            Some(PathBuf::from("/Users/a/Mes vignettes/tête.jpg"))
        );
        assert_eq!(path("file://localhost/tmp/x.png"), Some(PathBuf::from("/tmp/x.png")));
        // Une version en requête ne fait pas partie du chemin ; un `?` du nom, échappé, si.
        assert_eq!(path("file:///tmp/a.img?v=1f-2a"), Some(PathBuf::from("/tmp/a.img")));
        assert_eq!(path("file:///tmp/a%3Fb.img?v=1"), Some(PathBuf::from("/tmp/a?b.img")));
        assert_eq!(path("http://h/x.png"), None);
    }
}
