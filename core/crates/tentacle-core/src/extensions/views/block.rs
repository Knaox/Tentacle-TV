//! Les BLOCS composés d'une vue — pendant exact de `viewBlocks.ts` :
//! calendrier, carrousel, filtres, tableau, étapes, tuiles, faits.

use std::collections::BTreeSet;

use serde_json::Value;

use super::action::{read_action, read_actions};
use super::field::{FILTER_KINDS, LINE_KINDS, read_field, read_fields_all};
use super::item::{read_calendar_event, read_empty, read_items, read_slide, read_total};
use super::media::ReadContext;
use super::model_nodes::{
    ViewAlign, ViewCalendarMode, ViewCell, ViewColumn, ViewFact, ViewFilterSection, ViewFiltersLook, ViewNode, ViewRow,
    ViewStat, ViewStep, ViewStepState,
};
use super::read::{
    get, read_align, read_badge, read_enum, read_id, read_key, read_line, read_list, read_paragraphs, read_tone, record,
};

/// `^[0-9A-Za-z_:-]{1,20}$` : une période que l'extension nomme (« 2026-11 », « 2026-W46 »).
fn read_period(value: Option<&Value>) -> Option<String> {
    let text = value?.as_str()?;
    let ok = (1..=20).contains(&text.len())
        && text
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b':' | b'-'));
    ok.then(|| text.to_owned())
}

pub fn read_calendar(v: &Value, context: &mut ReadContext) -> Option<ViewNode> {
    let mode = match read_enum(get(v, "mode"), &["month", "week", "agenda"]) {
        Some("month") => Some(ViewCalendarMode::Month),
        Some("week") => Some(ViewCalendarMode::Week),
        Some(_) => Some(ViewCalendarMode::Agenda),
        None => None,
    };
    let (param, value, title) = (
        read_key(get(v, "param")),
        read_period(get(v, "value")),
        read_line(get(v, "title"), 60),
    );
    let (mode, param, value, title) = (mode?, param?, value?, title?);
    Some(ViewNode::Calendar {
        mode,
        param,
        value,
        title,
        prev: read_period(get(v, "prev")),
        next: read_period(get(v, "next")),
        today: read_period(get(v, "today")),
        events: read_items(
            get(v, "events"),
            context,
            500,
            |raw, context| read_calendar_event(raw, context),
            |event| &event.id,
        ),
        days: None,
    })
}

pub fn read_carousel(v: &Value, context: &mut ReadContext) -> Option<ViewNode> {
    let slides = read_items(
        get(v, "slides"),
        context,
        10,
        |raw, context| read_slide(raw, context),
        |slide| &slide.id,
    );
    (!slides.is_empty()).then_some(ViewNode::Carousel { slides })
}

/// Les filtres : des sections, des clés distinctes dans tout le bloc, tout ou rien par section.
pub fn read_filters(v: &Value, context: &ReadContext) -> Option<ViewNode> {
    let mut keys = BTreeSet::new();
    let sections = read_list(get(v, "sections"), 12, |raw| {
        let section = record(Some(raw))?;
        let fields = read_fields_all(get(section, "fields"), 8, Some(FILTER_KINDS), context, false)?;
        if fields.iter().any(|field| keys.contains(&field.key)) {
            return None;
        }
        keys.extend(fields.iter().map(|field| field.key.clone()));
        Some(ViewFilterSection {
            title: read_line(get(section, "title"), 60),
            summary: read_line(get(section, "summary"), 80),
            collapsed: matches!(get(section, "collapsed"), Some(Value::Bool(true))),
            fields,
            posed: None,
        })
    });
    if sections.is_empty() {
        return None;
    }
    Some(ViewNode::Filters {
        sections,
        result_count: read_total(get(v, "resultCount")),
        live: !matches!(get(v, "live"), Some(Value::Bool(false))),
        align: read_align(get(v, "align")),
        look: match get(v, "look").and_then(Value::as_str) {
            Some("panel") => Some(ViewFiltersLook::Panel),
            Some("chips") => Some(ViewFiltersLook::Chips),
            _ => None,
        },
    })
}

fn read_column(value: &Value) -> Option<ViewColumn> {
    let column = record(Some(value))?;
    let (key, label) = (read_key(get(column, "key")), read_line(get(column, "label"), 40));
    let align = if get(column, "align").and_then(Value::as_str) == Some("end") {
        ViewAlign::End
    } else {
        ViewAlign::Start
    };
    Some(ViewColumn {
        key: key?,
        label: label?,
        align,
    })
}

fn read_cell(value: Option<&Value>, context: &ReadContext) -> ViewCell {
    let empty = ViewCell {
        text: None,
        badge: None,
        control: None,
    };
    match value {
        Some(Value::String(_)) => ViewCell {
            text: read_line(value, 120),
            ..empty
        },
        Some(cell @ Value::Object(_)) => ViewCell {
            text: read_line(get(cell, "text"), 120),
            badge: get(cell, "badge").and_then(read_badge),
            control: record(get(cell, "control"))
                .and_then(|control| read_field(control, context, true))
                .filter(|control| LINE_KINDS.contains(&control.kind)),
        },
        _ => empty,
    }
}

/// Le tableau : 1 à 8 colonnes, une cellule par colonne.
pub fn read_table(v: &Value, context: &mut ReadContext) -> Option<ViewNode> {
    let columns = read_list(get(v, "columns"), 8, read_column);
    if columns.is_empty() {
        return None;
    }
    let count = columns.len();
    let rows = read_items(
        get(v, "rows"),
        context,
        200,
        |raw, context| {
            let row = record(Some(raw))?;
            let id = read_id(get(row, "id"))?;
            let cells = get(row, "cells").and_then(Value::as_array);
            Some(ViewRow {
                id,
                cells: (0..count)
                    .map(|index| read_cell(cells.and_then(|cells| cells.get(index)), context))
                    .collect(),
                open: read_action(get(row, "open"), context),
                actions: read_actions(get(row, "actions"), 3, context),
            })
        },
        |row| &row.id,
    );
    Some(ViewNode::Table {
        columns,
        rows,
        empty: read_empty(get(v, "empty"), context),
    })
}

pub fn read_steps(
    v: &Value,
    context: &mut ReadContext,
    read_children: impl Fn(Option<&Value>, &mut ReadContext) -> Vec<ViewNode>,
) -> Option<ViewNode> {
    let items = read_list(get(v, "items"), 12, |raw| {
        let step = record(Some(raw))?;
        let title = read_line(get(step, "title"), 80);
        let state = match read_enum(get(step, "state"), &["done", "current", "todo", "error"]) {
            Some("done") => Some(ViewStepState::Done),
            Some("current") => Some(ViewStepState::Current),
            Some("todo") => Some(ViewStepState::Todo),
            Some(_) => Some(ViewStepState::Error),
            None => None,
        };
        let (title, state) = (title?, state?);
        Some(ViewStep {
            title,
            state,
            text: read_paragraphs(get(step, "text"), 600),
            children: read_children(get(step, "children"), context),
        })
    });
    (!items.is_empty()).then_some(ViewNode::Steps { items })
}

pub fn read_stats(v: &Value) -> Option<ViewNode> {
    let items = read_list(get(v, "items"), 8, |raw| {
        let stat = record(Some(raw))?;
        let (label, value) = (read_line(get(stat, "label"), 40)?, read_line(get(stat, "value"), 40)?);
        Some(ViewStat {
            label,
            value,
            hint: read_line(get(stat, "hint"), 120),
            tone: read_tone(get(stat, "tone")),
        })
    });
    (!items.is_empty()).then_some(ViewNode::Stats { items })
}

pub fn read_facts(v: &Value) -> Option<ViewNode> {
    let rows = read_list(get(v, "rows"), 30, |raw| {
        let fact = record(Some(raw))?;
        let (label, value) = (read_line(get(fact, "label"), 60)?, read_line(get(fact, "value"), 200)?);
        Some(ViewFact {
            label,
            value,
            tone: read_tone(get(fact, "tone")),
        })
    });
    (!rows.is_empty()).then_some(ViewNode::Facts { rows })
}
