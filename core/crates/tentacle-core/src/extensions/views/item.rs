//! Les ÉLÉMENTS des collections d'une vue — pendant exact de `viewItems.ts` :
//! lignes de liste, cases de grille, évènements de calendrier, diapositives,
//! état vide, page suivante, sélection.

use std::collections::BTreeSet;

use serde_json::Value;

use super::action::{read_action, read_actions, read_call_actions};
use super::field::{LINE_KINDS, read_fields_all};
use super::media::{ReadContext, read_image, read_logos};
use super::model_fields::{ViewEmpty, ViewMore, ViewSelect};
use super::model_nodes::{
    ViewBand, ViewCalendarEvent, ViewGridItem, ViewJourney, ViewJourneyStep, ViewListItem, ViewNode, ViewSlide,
    ViewStepState,
};
use super::path::read_view_path;
use super::read::{
    get, read_badges, read_enum, read_icon, read_id, read_line, read_lines, read_list, read_number, read_paragraphs,
    read_progress, read_share, read_string_map, read_title_key, read_tone, record,
};

/// L'état d'une étape (`steps`, `journey`).
pub fn read_step_state(value: Option<&Value>) -> Option<ViewStepState> {
    match read_enum(value, &["done", "current", "todo", "error"])? {
        "done" => Some(ViewStepState::Done),
        "current" => Some(ViewStepState::Current),
        "todo" => Some(ViewStepState::Todo),
        _ => Some(ViewStepState::Error),
    }
}

/// Un parcours : deux à six étapes, chacune un mot et son état ; en dessous de deux, rien.
pub fn read_journey(value: Option<&Value>) -> Option<ViewJourney> {
    let journey = record(value)?;
    let steps = read_list(get(journey, "steps"), 6, |raw| {
        let step = record(Some(raw))?;
        Some(ViewJourneyStep {
            label: read_line(get(step, "label"), 30)?,
            state: read_step_state(get(step, "state"))?,
        })
    });
    (steps.len() >= 2).then(|| ViewJourney {
        steps,
        hint: read_line(get(journey, "hint"), 80),
    })
}

pub fn read_empty(value: Option<&Value>, context: &ReadContext) -> Option<ViewEmpty> {
    let empty = record(value)?;
    let title = read_line(get(empty, "title"), 80)?;
    Some(ViewEmpty {
        icon: read_icon(get(empty, "icon")),
        title,
        text: read_paragraphs(get(empty, "text"), 300),
        action: read_action(get(empty, "action"), context),
    })
}

pub fn read_more(value: Option<&Value>) -> Option<ViewMore> {
    let more = record(value)?;
    let path = read_view_path(get(more, "path"))?;
    Some(ViewMore {
        path,
        params: read_string_map(get(more, "params")),
    })
}

/// Le mode sélection : des gestes groupés (des `call`), 4 au plus ; aucun → pas de sélection.
pub fn read_select(value: Option<&Value>, context: &ReadContext) -> Option<ViewSelect> {
    let select = record(value)?;
    let actions = read_call_actions(get(select, "actions"), 4, context);
    (!actions.is_empty()).then_some(ViewSelect { actions })
}

/// Un total à dire : un entier de 0 à 10⁷.
pub fn read_total(value: Option<&Value>) -> Option<u32> {
    read_number(value)
        .filter(|total| total.fract() == 0.0 && (0.0..=1e7).contains(total))
        .map(|total| total as u32)
}

/// Une ligne ; `read_detail` lit son détail dépliable (des nœuds, un niveau plus bas).
pub fn read_list_item(
    value: &Value,
    context: &mut ReadContext,
    read_detail: impl FnOnce(Option<&Value>, &mut ReadContext) -> Vec<ViewNode>,
) -> Option<ViewListItem> {
    let raw = record(Some(value))?;
    let id = read_id(get(raw, "id"))?;
    let title = read_line(get(raw, "title"), 120)?;
    let controls = match get(raw, "controls") {
        None => Vec::new(),
        Some(controls) => read_fields_all(Some(controls), 4, Some(LINE_KINDS), context, true).unwrap_or_default(),
    };
    let item = ViewListItem {
        id,
        title,
        subtitle: read_line(get(raw, "subtitle"), 200),
        text: read_paragraphs(get(raw, "text"), 600),
        image: read_image(get(raw, "image"), context),
        icon: read_icon(get(raw, "icon")),
        badges: read_badges(get(raw, "badges")),
        meta: read_lines(get(raw, "meta"), 6, 80),
        logos: read_logos(get(raw, "logos"), context),
        progress: read_progress(get(raw, "progress")),
        subject: read_title_key(get(raw, "subject")),
        open: read_action(get(raw, "open"), context),
        primary: read_action(get(raw, "primary"), context),
        actions: read_actions(get(raw, "actions"), 6, context),
        controls,
        detail: Vec::new(),
        reveal: read_share(get(raw, "reveal")),
        journey: read_journey(get(raw, "journey")),
    };
    Some(ViewListItem {
        detail: read_detail(get(raw, "detail"), context),
        ..item
    })
}

fn read_band(value: Option<&Value>) -> Option<ViewBand> {
    let band = record(value)?;
    let label = read_line(get(band, "label"), 30)?;
    Some(ViewBand {
        label,
        tone: read_tone(get(band, "tone")),
        value: read_number(get(band, "value")).map(|value| value.clamp(0.0, 1.0)),
        icon: read_icon(get(band, "icon")),
    })
}

pub fn read_grid_item(value: &Value, context: &ReadContext) -> Option<ViewGridItem> {
    let raw = record(Some(value))?;
    let id = read_id(get(raw, "id"))?;
    let title = read_line(get(raw, "title"), 120)?;
    Some(ViewGridItem {
        id,
        title,
        subtitle: read_line(get(raw, "subtitle"), 120),
        image: read_image(get(raw, "image"), context),
        backdrop: read_image(get(raw, "backdrop"), context),
        badges: read_badges(get(raw, "badges")),
        band: read_band(get(raw, "band")),
        lines: read_lines(get(raw, "lines"), 3, 80),
        logos: read_logos(get(raw, "logos"), context),
        progress: read_progress(get(raw, "progress")),
        rating: read_number(get(raw, "rating")).filter(|rating| (0.0..=10.0).contains(rating)),
        subject: read_title_key(get(raw, "subject")),
        open: read_action(get(raw, "open"), context),
        primary: read_action(get(raw, "primary"), context),
        actions: read_actions(get(raw, "actions"), 6, context),
        reveal: read_share(get(raw, "reveal")),
    })
}

fn two_digits(text: &str, low: u8, high: u8) -> bool {
    text.len() == 2
        && text.bytes().all(|byte| byte.is_ascii_digit())
        && (low..=high).contains(&text.parse::<u8>().unwrap_or(99))
}

/// `^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])$`.
fn is_date(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() == 10
        && bytes[..4].iter().all(u8::is_ascii_digit)
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && two_digits(&text[5..7], 1, 12)
        && two_digits(&text[8..10], 1, 31)
}

/// `^([01][0-9]|2[0-3]):[0-5][0-9]$`.
fn is_time(text: &str) -> bool {
    text.len() == 5 && text.as_bytes()[2] == b':' && two_digits(&text[..2], 0, 23) && two_digits(&text[3..], 0, 59)
}

pub fn read_calendar_event(value: &Value, context: &ReadContext) -> Option<ViewCalendarEvent> {
    let raw = record(Some(value))?;
    let id = read_id(get(raw, "id"));
    let title = read_line(get(raw, "title"), 120);
    let date = get(raw, "date").and_then(Value::as_str).filter(|date| is_date(date));
    let (id, title, date) = (id?, title?, date?.to_owned());
    Some(ViewCalendarEvent {
        id,
        date,
        time: get(raw, "time")
            .and_then(Value::as_str)
            .filter(|time| is_time(time))
            .map(str::to_owned),
        title,
        subtitle: read_line(get(raw, "subtitle"), 120),
        image: read_image(get(raw, "image"), context),
        tone: read_tone(get(raw, "tone")),
        badges: read_badges(get(raw, "badges")),
        logos: read_logos(get(raw, "logos"), context),
        subject: read_title_key(get(raw, "subject")),
        open: read_action(get(raw, "open"), context),
        backdrop: read_image(get(raw, "backdrop"), context),
    })
}

pub fn read_slide(value: &Value, context: &ReadContext) -> Option<ViewSlide> {
    let raw = record(Some(value))?;
    let id = read_id(get(raw, "id"))?;
    let title = read_line(get(raw, "title"), 120)?;
    Some(ViewSlide {
        id,
        eyebrow: read_line(get(raw, "eyebrow"), 60),
        title,
        subtitle: read_line(get(raw, "subtitle"), 200),
        text: read_paragraphs(get(raw, "text"), 600),
        backdrop: read_image(get(raw, "backdrop"), context),
        poster: read_image(get(raw, "poster"), context),
        badges: read_badges(get(raw, "badges")),
        subject: read_title_key(get(raw, "subject")),
        open: read_action(get(raw, "open"), context),
        actions: read_actions(get(raw, "actions"), 3, context),
        logo: read_image(get(raw, "logo"), context),
    })
}

/// Les éléments d'une collection : `max` au plus, identifiants distincts, chacun compté au budget.
pub fn read_items<T>(
    value: Option<&Value>,
    context: &mut ReadContext,
    max: usize,
    mut read: impl FnMut(&Value, &mut ReadContext) -> Option<T>,
    id_of: impl Fn(&T) -> &str,
) -> Vec<T> {
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    let Some(Value::Array(items)) = value else { return out };
    for raw in items {
        if out.len() >= max || context.budget == 0 {
            break;
        }
        if let Some(item) = read(raw, context)
            && seen.insert(id_of(&item).to_owned())
        {
            out.push(item);
            context.spend();
        }
    }
    out
}
