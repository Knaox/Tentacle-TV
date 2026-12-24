//! Le NIVEAU du son qui joue — `music/audio_rules.cpp` de la coquille CEF (`kLevelFilter`, `parseLevel`) : un
//! filtre de MESURE dans la chaîne audio de mpv (`astats`, qui ne touche pas au son) publie le niveau RMS des
//! dernières trames ; la houle d'Octave le lit quelques fois par seconde (`player/energy.rs`). Lu seulement
//! pendant la lecture ; rien d'autre ne l'écoute.

/// L'étiquette du filtre dans la chaîne (`@octave-level`).
const LABEL: &str = "octave-level";
/// L'option `af` d'une platine : le filtre de mesure, étiqueté.
pub const FILTER: &str =
    "@octave-level:lavfi=[astats=metadata=1:reset=2:measure_perchannel=none:measure_overall=RMS_level]";
/// Un silence numérique (`-inf` de `astats`).
pub const SILENCE_DB: f64 = -120.0;

/// La propriété de mpv qui porte la mesure.
pub fn property() -> String {
    format!("af-metadata/{LABEL}/lavfi.astats.Overall.RMS_level")
}

/// Le niveau en dBFS d'après le texte de la propriété (`parseLevel`) : borné à [-120, 0] ; `None` sans mesure.
pub fn parse(raw: Option<&str>) -> Option<f64> {
    let text = raw?.trim().to_ascii_lowercase();
    if text == "-inf" {
        return Some(SILENCE_DB);
    }
    let level: f64 = text.parse().ok()?;
    level.is_finite().then(|| level.clamp(SILENCE_DB, 0.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_niveau_se_lit_comme_dans_la_coquille_cef() {
        assert_eq!(parse(Some("-23.512")), Some(-23.512));
        assert_eq!(parse(Some("  -inf\n")), Some(SILENCE_DB));
        assert_eq!(parse(Some("-INF")), Some(SILENCE_DB));
        assert_eq!(parse(Some("3.2")), Some(0.0), "jamais au-dessus du plein niveau");
        assert_eq!(parse(Some("-400")), Some(SILENCE_DB));
        assert_eq!(parse(Some("")), None);
        assert_eq!(parse(Some("nan")), None);
        assert_eq!(parse(Some("abc")), None);
        assert_eq!(parse(None), None);
    }

    #[test]
    fn le_filtre_et_sa_propriete_portent_la_meme_etiquette() {
        assert!(FILTER.starts_with("@octave-level:lavfi=[astats="));
        assert_eq!(property(), "af-metadata/octave-level/lavfi.astats.Overall.RMS_level");
    }
}
