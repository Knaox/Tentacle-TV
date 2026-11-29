//! Ce qu'une notification MONTRE : son icône et son ton (`notifVisuals.tsx`), son titre (clé et
//! paramètres du moteur), son heure relative (`formatAgo` de `NotifRow.tsx`). Le moteur a déjà
//! tranché (`visual`, `state`, `ago`) : on traduit seulement en icône, en jeton et en mots.
use gpui::Rgba;
use tentacle_client::{NotificationParam, NotificationTitle};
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

/// L'heure relative de la ligne (`formatAgo`) ; au-delà d'une semaine, la date courte de la langue — la
/// règle du kit et du moteur (`tentacle_gpui_kit::when::ago_text`, `text::when`), plus de calendrier ici (H-10).
pub use tentacle_gpui_kit::when::ago_text;
