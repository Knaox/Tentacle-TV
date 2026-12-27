//! LA VUE RANGÉE : ce que l'extension laisse à l'app se décide ici, une fois, pour toute app qui le demande
//! (`ViewClientContext::arranged`) — une liste est-elle un mur, ce qu'une affiche a de ses couleurs, un filtre est-il
//! posé, les jours d'un calendrier et ce qui tombe chacun d'eux. L'app n'a plus qu'à dessiner. Le bureau, qui applique
//! les mêmes règles en dessinant (`views::{days, values, wall}`), ne le demande pas : sa vue ne change pas d'un octet.

use std::collections::BTreeMap;

use crate::extensions::views::days::{
    day_label, group_days, month_weeks, parse, week_days, weekday, weekday_long, weekday_short, with_today,
};
use crate::extensions::views::values::is_posed;
use crate::extensions::views::wall::{is_wall, share_of};
use crate::extensions::views::{
    ViewCalendarDay, ViewCalendarEvent, ViewCalendarMode, ViewDayWhen, ViewDocument, ViewListItem, ViewListLook,
    ViewNode, ViewThumb,
};

/// Range une vue lue. `lang` : la langue de ses jours.
pub fn arrange_document(view: &mut ViewDocument, lang: &str) {
    arrange_nodes(&mut view.body, lang);
}

fn arrange_nodes(nodes: &mut [ViewNode], lang: &str) {
    nodes.iter_mut().for_each(|node| arrange_node(node, lang));
}

fn arrange_node(node: &mut ViewNode, lang: &str) {
    match node {
        ViewNode::Section { children, .. } | ViewNode::Columns { children, .. } => arrange_nodes(children, lang),
        ViewNode::List { items, thumb, look, .. } => {
            let wall = is_wall(*look, *thumb, items);
            *look = Some(if wall { ViewListLook::Wall } else { ViewListLook::Rows });
            for item in items {
                arrange_item(item, wall, *thumb, lang);
            }
        }
        ViewNode::Steps { items } => items
            .iter_mut()
            .for_each(|step| arrange_nodes(&mut step.children, lang)),
        ViewNode::Filters { sections, .. } => {
            for section in sections {
                section.posed = Some(section.fields.iter().any(|field| is_posed(field, &field.value)));
            }
        }
        ViewNode::Calendar {
            mode,
            value,
            today,
            events,
            days,
            ..
        } => *days = Some(days_of(*mode, value, today.as_deref(), events, lang)),
        _ => {}
    }
}

/// Une ligne : la part de ses couleurs, là où elle se montre en affiche (`wall`) ; une page suivante d'une liste de
/// lignes n'en a pas besoin.
fn arrange_item(item: &mut ViewListItem, wall: bool, thumb: ViewThumb, lang: &str) {
    if wall && thumb == ViewThumb::Poster {
        let value = item.progress.as_ref().and_then(|progress| progress.value);
        item.reveal = Some(share_of(item, value));
    }
    arrange_nodes(&mut item.detail, lang);
}

/// La page suivante d'une liste : ses affiches ont leur part de couleurs, que la liste soit un mur ou non.
pub fn arrange_more(items: &mut [ViewListItem], lang: &str) {
    for item in items {
        let value = item.progress.as_ref().and_then(|progress| progress.value);
        if item.image.is_some() && (item.reveal.is_some() || value.is_some()) {
            item.reveal = Some(share_of(item, value));
        }
        arrange_nodes(&mut item.detail, lang);
    }
}

/// Les jours à montrer : le mois en semaines entières, la semaine de lundi à dimanche, sinon les jours servis avec
/// aujourd'hui à sa place. Une période que l'app ne sait pas situer se montre par ses jours servis.
fn days_of(
    mode: ViewCalendarMode,
    period: &str,
    today: Option<&str>,
    events: &[ViewCalendarEvent],
    lang: &str,
) -> Vec<ViewCalendarDay> {
    let mut by_date: BTreeMap<&str, Vec<u32>> = BTreeMap::new();
    for (index, event) in (0u32..).zip(events) {
        by_date.entry(event.date.as_str()).or_default().push(index);
    }
    let day = |date: &str, inside: bool| ViewCalendarDay {
        number: parse(date).and_then(|(_, _, day)| u32::try_from(day).ok()),
        weekday: weekday(date).map(|at| weekday_short(at, lang).to_owned()),
        name: weekday(date).map_or_else(|| day_label(date, lang), |at| weekday_long(at, lang).to_owned()),
        label: day_label(date, lang),
        inside,
        when: today.map(|today| match date.cmp(today) {
            std::cmp::Ordering::Less => ViewDayWhen::Past,
            std::cmp::Ordering::Equal => ViewDayWhen::Today,
            std::cmp::Ordering::Greater => ViewDayWhen::Coming,
        }),
        events: by_date.get(date).cloned().unwrap_or_default(),
        date: date.to_owned(),
    };
    if events.is_empty() && mode == ViewCalendarMode::Agenda {
        return Vec::new();
    }
    if mode == ViewCalendarMode::Month
        && let Some(weeks) = month_weeks(period)
    {
        return weeks.iter().flatten().map(|one| day(&one.date, one.inside)).collect();
    }
    if mode == ViewCalendarMode::Week {
        let first = events.first().map_or("", |event| event.date.as_str());
        if let Some(dates) = week_days(period).or_else(|| week_days(first)) {
            return dates.iter().map(|date| day(date, true)).collect();
        }
    }
    with_today(group_days(events), today, period)
        .iter()
        .map(|(date, _)| day(date, true))
        .collect()
}

#[cfg(test)]
#[path = "arrange_tests.rs"]
mod tests;
