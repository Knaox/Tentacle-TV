//! `GPUI_X11_SCALE_FACTOR` sans plantage — Linux, session X11.
//!
//! GPUI lit cette variable à l'ouverture de sa connexion X11 (`gpui-pre-linux`, `x11/client.rs` ›
//! `get_scale_factor`) et PANIQUE sur toute valeur qui n'est ni un nombre positif ni `randr` : l'app
//! sortait au lancement, sans fenêtre (relevé du 06/12/2026 sur le banc X11, `1,5`). La variable est
//! celle de Zed, que sa documentation conseille sous X11 : un utilisateur français y écrit la virgule.
//! Avant tout fil (`platform::prepare_process`), la virgule devient un point ; une valeur toujours
//! illisible est retirée (GPUI prend alors `Xft.dpi`, puis RandR) et l'avis part sur la sortie d'erreur.

/// Ce qu'on fait de la valeur. PUR, testé.
#[derive(Debug, PartialEq, Eq)]
enum Fix {
    /// GPUI la lit telle quelle.
    Keep,
    /// La même échelle, écrite comme GPUI la lit.
    Replace(String),
    /// Illisible : retirée.
    Drop,
}

/// Ce que GPUI accepte : vide, `randr` (sans casse), un nombre positif normal.
fn gpui_reads(value: &str) -> bool {
    value.is_empty()
        || value.eq_ignore_ascii_case("randr")
        || value
            .parse::<f32>()
            .is_ok_and(|scale| scale.is_sign_positive() && scale.is_normal())
}

fn fix(value: &str) -> Fix {
    if gpui_reads(value) {
        return Fix::Keep;
    }
    let written = value.trim().replace(',', ".");
    if !written.is_empty() && gpui_reads(&written) {
        Fix::Replace(written)
    } else {
        Fix::Drop
    }
}

/// À appeler avant tout autre fil (l'environnement change ici).
pub(crate) fn sanitize() {
    const VAR: &str = "GPUI_X11_SCALE_FACTOR";
    let Some(value) = std::env::var_os(VAR) else { return };
    let value = value.to_string_lossy().into_owned();
    match fix(&value) {
        Fix::Keep => {}
        // SAFETY : appelée au tout début de `main` (`prepare_process`), avant tout autre fil.
        Fix::Replace(written) => unsafe {
            eprintln!("{VAR}=« {value} » lu comme « {written} » (GPUI veut un point décimal).");
            std::env::set_var(VAR, written);
        },
        Fix::Drop => unsafe {
            eprintln!("{VAR}=« {value} » ignorée : un nombre positif ou « randr » (l'échelle vient alors de Xft.dpi).");
            std::env::remove_var(VAR);
        },
    }
}

#[cfg(test)]
mod tests {
    use super::{Fix, fix};

    #[test]
    fn what_gpui_reads_is_kept() {
        for value in ["", "2", "1.5", "0.75", "randr", "RandR"] {
            assert_eq!(fix(value), Fix::Keep, "{value}");
        }
    }

    #[test]
    fn a_decimal_comma_or_spaces_become_what_gpui_reads() {
        assert_eq!(fix("1,5"), Fix::Replace("1.5".to_owned()));
        assert_eq!(fix(" 2 "), Fix::Replace("2".to_owned()));
    }

    #[test]
    fn what_would_make_gpui_panic_is_dropped() {
        for value in ["abc", "0", "-1", "NaN", "inf", "2x", " "] {
            assert_eq!(fix(value), Fix::Drop, "{value}");
        }
    }
}
