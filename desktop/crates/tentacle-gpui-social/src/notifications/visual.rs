//! Ce qu'une notification MONTRE : son icône et son ton (`notifVisuals.tsx`), son titre (clé et
//! paramètres du moteur), son heure relative (`formatAgo` de `NotifRow.tsx`). Le moteur a déjà
//! tranché (`visual`, `state`, `ago`) : on traduit seulement en icône, en jeton et en mots.
use gpui::Rgba;
use tentacle_client::{NotificationAgo, NotificationParam, NotificationTitle};
use tentacle_gpui_kit::theme::Palette;
use tentacle_gpui_kit::{Icon, i18n};

/// Le ton d'une pastille dans les jetons du thème (`TONE_STYLE`) : (encre, fond).
pub fn tone_colors(tone: &str, p: &Palette) -> (Rgba, Rgba) {
    match tone {
        "success" => (p.status_success_fg, p.status_success_bg),
        "info" => (p.status_info_fg, p.status_info_bg),
        "warning" => (p.status_warning_fg, p.status_warning_bg),
        "danger" => (p.status_error_fg, p.status_error_bg),
        // `neutral` et tout ton inconnu : l'encre tertiaire sur `--fill-soft`.
        _ => (p.text_tertiary, p.fill_soft),
    }
}

/// L'icône de la famille ou de l'état (`STATE_ICON`, puis `notifIcon`) — jamais d'emoji.
pub fn glyph_icon(glyph: &str) -> Icon {
    match glyph {
        "available" => Icon::CheckCircle,
        "progress" => Icon::Truck,
        "pending" => Icon::Hourglass,
        "blocked" => Icon::Warning,
        "declined" => Icon::Prohibit,
        "failed" => Icon::XCircle,
        "ticket" => Icon::Lifebuoy,
        "family" => Icon::Users,
        "watchlist" => Icon::Queue,
        "request" => Icon::Clock,
        "title" => Icon::FilmStrip,
        _ => Icon::Bell,
    }
}

/// Le titre : la clé et ses paramètres (un paramètre peut être lui-même une clé), sinon le texte brut.
pub fn title_text(title: &NotificationTitle) -> String {
    let Some(key) = &title.key else {
        return title.text.clone().unwrap_or_default();
    };
    let params: Vec<(&str, String)> = title
        .params
        .iter()
        .map(|(name, param)| match param {
            NotificationParam::Text(value) => (*name, value.clone()),
            NotificationParam::Key(key) => (*name, i18n::tr(key)),
        })
        .collect();
    i18n::tr_with(key, &params)
}

/// L'heure relative de la ligne (`formatAgo`) ; au-delà d'une semaine, la date courte de la langue.
pub fn ago_text(ago: &NotificationAgo) -> String {
    let count = |value: f64| format!("{value}");
    match ago {
        NotificationAgo::Now => i18n::tr("common:timeJustNow"),
        NotificationAgo::Minutes { count: n } => i18n::tr_with("common:timeMinutesAgo", &[("mins", count(*n))]),
        NotificationAgo::Hours { count: n } => i18n::tr_with("common:timeHoursAgo", &[("hours", count(*n))]),
        NotificationAgo::Days { count: n } => i18n::tr_with("common:timeDaysAgo", &[("days", count(*n))]),
        NotificationAgo::Date { at } => short_date(*at),
    }
}

/// `Date.toLocaleDateString()` : `16/11/2026` en français, `11/16/2026` en anglais (jour civil UTC
/// décalé de l'appareil — voir `tz_offset_minutes`).
fn short_date(at_ms: f64) -> String {
    let local = at_ms + super::tz_offset_minutes() * 60_000.0;
    let days = (local / 86_400_000.0).floor() as i64;
    let (year, month, day) = civil_from_days(days);
    match i18n::current_lang() {
        i18n::Lang::Fr => format!("{day:02}/{month:02}/{year}"),
        _ => format!("{month}/{day}/{year}"),
    }
}

/// Jours depuis 1970-01-01 → (année, mois, jour) — l'algorithme de Howard Hinnant.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::civil_from_days;

    #[test]
    fn jours_civils() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(20_773), (2026, 11, 16));
        assert_eq!(civil_from_days(11_016), (2000, 2, 29));
    }
}
