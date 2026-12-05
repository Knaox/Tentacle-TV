//! AUJOURD'HUI dans un calendrier (M-15) : le jour que l'extension dit être aujourd'hui CHEZ LE CLIENT
//! (`today` du nœud, relu par elle juste après minuit) est ENCADRÉ au dégradé de marque, nommé
//! « Aujourd'hui », montré même sans sortie quand la période le contient, et la page s'ouvre dessus.
//! Aucune date n'est calculée ici : seules des chaînes « AAAA-MM-JJ » se comparent.
use std::cell::RefCell;
use std::rc::Rc;

use gpui::{Context, Div, canvas, div, prelude::*, px};
use tentacle_client::ViewCalendarEvent;
use tentacle_gpui_kit::theme;

use crate::pane::Pane;

/// La marge laissée au-dessus du jour quand la page défile jusqu'à lui (la barre d'onglets du hub).
const SCROLL_MARGIN: f32 = 96.0;

/// Les jours servis, avec AUJOURD'HUI à sa place s'il n'a rien : quand la période s'ouvre sur lui
/// (`value`), ou qu'il tombe entre son premier et son dernier jour. Une période sans aucune sortie le
/// reste (la vue dit alors son état vide). PUR, testé.
pub fn with_today<'a>(
    days: Vec<(&'a str, Vec<&'a ViewCalendarEvent>)>,
    today: Option<&'a str>,
    value: &str,
) -> Vec<(&'a str, Vec<&'a ViewCalendarEvent>)> {
    let Some(today) = today else {
        return days;
    };
    let (Some(first), Some(last)) = (days.first().map(|day| day.0), days.last().map(|day| day.0)) else {
        return days;
    };
    if days.iter().any(|(date, _)| *date == today) {
        return days;
    }
    let inside = value == today || (first < today && today < last);
    if !inside {
        return days;
    }
    let mut days = days;
    let at = days.iter().position(|(date, _)| *date > today).unwrap_or(days.len());
    days.insert(at, (today, Vec::new()));
    days
}

impl Pane {
    /// Le cadre du jour d'aujourd'hui : un anneau au dégradé de marque autour de sa colonne (ou de sa
    /// rangée), son fond un cran au-dessus de la page ; `scroll` : la page défile jusqu'à lui à
    /// l'ouverture (agenda, mois — une semaine tient en largeur).
    pub(super) fn today_frame(&self, column: Div, today: &str, scroll: bool, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let ring = theme::RADIUS_LG + px(2.0);
        let inner = div()
            .w_full()
            .p(px(10.0))
            .rounded(theme::RADIUS_LG)
            .bg(p.surface_1)
            .child(column.w_full());
        div()
            .relative()
            .p(px(2.0))
            .rounded(ring)
            .bg(theme::cta_brand_gradient())
            .child(inner)
            .when(scroll, |frame| frame.child(self.today_probe(today, cx)))
    }

    /// La sonde du jour : à sa PREMIÈRE peinture pour ce jour-là, s'il est hors de vue, la page
    /// défile pour le poser en haut (avec sa marge) — une fois, jamais en reprenant la main ensuite.
    fn today_probe(&self, today: &str, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let seen: Rc<RefCell<Option<String>>> = self.ui.today_seen.clone();
        if seen.borrow().as_deref() == Some(today) {
            return div().into_any_element();
        }
        let today = today.to_owned();
        let stack = self.stack.clone();
        let handle = self.stack.upgrade().map(|stack| stack.read(cx).scroll_handle());
        canvas(
            move |bounds, window, cx| {
                let Some(handle) = handle.clone() else {
                    return;
                };
                if seen.borrow().as_deref() == Some(today.as_str()) {
                    return;
                }
                *seen.borrow_mut() = Some(today.clone());
                let mask = window.content_mask().bounds;
                let top = f32::from(bounds.origin.y - mask.origin.y);
                let visible = f32::from(mask.size.height);
                // Déjà bien en vue (dans le haut de la fenêtre) : on ne bouge rien.
                if top >= 0.0 && top + SCROLL_MARGIN.min(f32::from(bounds.size.height)) <= visible * 0.6 {
                    return;
                }
                let scrolled = -f32::from(handle.offset().y);
                let target = (scrolled + top - SCROLL_MARGIN).max(0.0);
                let stack = stack.clone();
                cx.defer(move |cx| {
                    handle.set_offset(gpui::point(px(0.0), px(-target)));
                    let _ = stack.update(cx, |_, cx| cx.notify());
                });
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::with_today;
    use tentacle_client::{ViewCalendarEvent, ViewTone};

    fn event(date: &str) -> ViewCalendarEvent {
        ViewCalendarEvent {
            id: date.into(),
            date: date.into(),
            time: None,
            title: "t".into(),
            subtitle: None,
            image: None,
            tone: ViewTone::Neutral,
            badges: Vec::new(),
            logos: Vec::new(),
            subject: None,
            open: None,
        }
    }

    fn dates(days: &[(&str, Vec<&ViewCalendarEvent>)]) -> Vec<String> {
        days.iter()
            .map(|(date, list)| format!("{date}:{}", list.len()))
            .collect()
    }

    #[test]
    fn today_takes_its_place_even_empty() {
        let (a, c) = (event("2026-12-03"), event("2026-12-07"));
        let days = vec![("2026-12-03", vec![&a]), ("2026-12-07", vec![&c])];
        // Entre deux jours servis : il s'intercale, vide.
        let got = with_today(days.clone(), Some("2026-12-05"), "2026-12-01");
        assert_eq!(dates(&got), ["2026-12-03:1", "2026-12-05:0", "2026-12-07:1"]);
        // La période s'ouvre sur lui, avant tous les autres jours : en tête.
        let got = with_today(days.clone(), Some("2026-12-01"), "2026-12-01");
        assert_eq!(dates(&got), ["2026-12-01:0", "2026-12-03:1", "2026-12-07:1"]);
        // Après le dernier jour, la période ne s'ouvrant pas sur lui : hors période, rien.
        let got = with_today(days.clone(), Some("2026-12-09"), "2026-12-01");
        assert_eq!(dates(&got), ["2026-12-03:1", "2026-12-07:1"]);
        // Déjà servi : rien ne change ; sans `today` (une extension d'avant), rien non plus.
        let got = with_today(days.clone(), Some("2026-12-07"), "2026-12-07");
        assert_eq!(dates(&got), ["2026-12-03:1", "2026-12-07:1"]);
        assert_eq!(
            dates(&with_today(days, None, "2026-12-05")),
            ["2026-12-03:1", "2026-12-07:1"]
        );
        // Une période vide le reste.
        assert!(with_today(Vec::new(), Some("2026-12-05"), "2026-12-05").is_empty());
    }
}
