//! LES DATES À L'ÉCRAN — la règle du moteur (`tentacle_core::text::when`, écrite comme `Intl`), à
//! l'heure de l'appareil et dans la langue de l'app. Une vue écrit `when::when(at_ms, WhenStyle::Day)`,
//! jamais un calendrier ni des noms de mois à elle (audit H-10 : neuf copies dans le bureau).

pub use tentacle_client::WhenStyle;

/// Un instant (ms depuis l'époque) écrit dans `style` — « 29 sept. 2026 », « 13:48 »…
pub fn when(at_ms: f64, style: WhenStyle) -> String {
    tentacle_client::format_when(at_ms, crate::device::tz_offset_minutes(), lang(), style)
}

/// Une date ISO (`2026-09-29T11:48:00Z`) écrite dans `style` ; illisible, elle se dit telle quelle
/// (`formatDay` / `formatMoment` du web).
pub fn when_iso(iso: &str, style: WhenStyle) -> String {
    tentacle_client::iso_date_ms(iso).map_or_else(|| iso.to_owned(), |ms| when(ms as f64, style))
}

/// Un JOUR « AAAA-MM-JJ » (sans heure : un calendrier, une sortie) écrit dans `style` ; un texte qui
/// n'est pas une date se dit tel quel.
pub fn when_day(ymd: &str, style: WhenStyle) -> String {
    try_when_day(ymd, style).unwrap_or_else(|| ymd.to_owned())
}

/// Comme `when_day`, mais `None` quand le texte n'est pas une date (l'écran choisit quoi dire).
pub fn try_when_day(ymd: &str, style: WhenStyle) -> Option<String> {
    tentacle_client::format_day_text(ymd, lang(), style)
}

/// L'âge relatif (`formatAgo`), d'après ce que le moteur a mesuré (`community::notification_view::ago`) :
/// « À l'instant », « Il y a 3 min », « Il y a 2h », « Il y a 4j » ; au-delà d'une semaine, la date de
/// l'appareil (`toLocaleDateString()`).
pub fn ago_text(ago: &tentacle_client::NotificationAgo) -> String {
    use crate::i18n::{tr, tr_with};
    use tentacle_client::NotificationAgo;
    let count = |value: f64| format!("{value}");
    match ago {
        NotificationAgo::Now => tr("common:timeJustNow"),
        NotificationAgo::Minutes { count: n } => tr_with("common:timeMinutesAgo", &[("mins", count(*n))]),
        NotificationAgo::Hours { count: n } => tr_with("common:timeHoursAgo", &[("hours", count(*n))]),
        NotificationAgo::Days { count: n } => tr_with("common:timeDaysAgo", &[("days", count(*n))]),
        NotificationAgo::Date { at } => when(*at, WhenStyle::Numeric),
    }
}

/// La langue de l'app, comme `Intl` la lit.
fn lang() -> &'static str {
    crate::i18n::current_lang().code()
}
