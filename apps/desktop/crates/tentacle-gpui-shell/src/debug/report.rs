//! Le RAPPORT texte de « Copier » (`debugReport.ts` de la référence) : la coquille et l'heure,
//! l'état de chaque action MONTRÉE, puis chaque section — ce qu'on colle dans un message quand on
//! essaie sur une machine que personne d'autre n'a sous la main. PUR (testé).
use std::collections::HashMap;

use tentacle_gpui_kit::debug::{DebugAction, DebugSection, DebugStatus};

/// Des secondes depuis 1970 vers « 2026-12-03 14:05:09 UTC » (jours civils : l'algorithme de
/// Howard Hinnant, sans table ni bibliothèque de dates).
pub fn utc_stamp(epoch_seconds: u64) -> String {
    let (days, rest) = (epoch_seconds / 86_400, epoch_seconds % 86_400);
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02} UTC",
        rest / 3_600,
        rest % 3_600 / 60,
        rest % 60
    )
}

/// L'état d'une action : « allumé / coupé » pour une BASCULE seulement (un geste n'est ni l'un ni l'autre).
fn action_state(action: &DebugAction, status: Option<&DebugStatus>) -> String {
    let Some(status) = status else {
        return "disponible".to_owned();
    };
    if let Some(why) = &status.unavailable {
        return format!("indisponible — {why}");
    }
    let parts: Vec<String> = [
        status
            .on
            .filter(|_| action.switch)
            .map(|on| if on { "allumé" } else { "coupé" }.to_owned()),
        status.value.clone(),
    ]
    .into_iter()
    .flatten()
    .collect();
    if parts.is_empty() {
        "disponible".to_owned()
    } else {
        parts.join(" · ")
    }
}

/// Le rapport : l'en-tête, « ACTIONS » (celles qui existent ici), puis les sections.
pub fn report(
    shell: &str,
    stamp: &str,
    actions: &[DebugAction],
    statuses: &HashMap<&'static str, DebugStatus>,
    sections: &[DebugSection],
) -> String {
    let mut out = format!("Tentacle — diagnostic ({shell}) — {stamp}\n\nACTIONS\n");
    for action in actions {
        out.push_str(&format!(
            "  [{}] {} : {}\n",
            action.key.to_uppercase(),
            action.label,
            action_state(action, statuses.get(action.id))
        ));
    }
    for section in sections {
        out.push_str(&format!("\n{}\n", section.title.to_uppercase()));
        for (key, value, state) in &section.lines {
            let mark = match state {
                Some(false) => "   ← à voir",
                _ => "",
            };
            out.push_str(&format!("  {key} : {value}{mark}\n"));
        }
    }
    out
}

/// Écrit le rapport à côté des captures (`<temp>/tentacle-debug/diagnostic.txt`, remplacé à chaque
/// fois) ; rend son chemin, ou `None` si le dossier ne s'écrit pas.
pub fn write(text: &str) -> Option<std::path::PathBuf> {
    let dir = std::env::temp_dir().join("tentacle-debug");
    std::fs::create_dir_all(&dir).ok()?;
    let path = dir.join("diagnostic.txt");
    std::fs::write(&path, text).ok()?;
    Some(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tentacle_gpui_kit::debug::DebugGroup;

    #[test]
    fn the_stamp_is_a_civil_utc_date() {
        assert_eq!(utc_stamp(0), "1970-01-01 00:00:00 UTC");
        assert_eq!(utc_stamp(951_782_400), "2000-02-29 00:00:00 UTC");
        assert_eq!(utc_stamp(1_796_306_709), "2026-12-03 14:05:09 UTC");
    }

    #[test]
    fn the_report_says_each_action_and_each_line_with_its_state() {
        let actions = [
            DebugAction::switch("frames", DebugGroup::Display, "Compteur d'images", "f"),
            DebugAction::button("lang", DebugGroup::Display, "Langue", "a"),
            DebugAction::button("update", DebugGroup::App, "Pop-up de mise à jour", "u"),
        ];
        // Un geste qui dit un état (« la démonstration est à l'écran ») n'est ni allumé ni coupé.
        let statuses = HashMap::from([
            ("frames", DebugStatus::on(false)),
            ("lang", DebugStatus::value("fr")),
            ("update", DebugStatus::on(false)),
        ]);
        let sections = [DebugSection::new("Lecture")
            .line("HDR", "OUI — pq / bt.2020", Some(true))
            .line("Décodage", "LOGICIEL", Some(false))];
        let text = report(
            "GPUI · Linux (Wayland)",
            "2026-12-03 14:05:09 UTC",
            &actions,
            &statuses,
            &sections,
        );
        assert_eq!(
            text,
            "Tentacle — diagnostic (GPUI · Linux (Wayland)) — 2026-12-03 14:05:09 UTC\n\n\
             ACTIONS\n  [F] Compteur d'images : coupé\n  [A] Langue : fr\n  [U] Pop-up de mise à jour : disponible\n\n\
             LECTURE\n  HDR : OUI — pq / bt.2020\n  Décodage : LOGICIEL   ← à voir\n"
        );
    }
}
