//! Les NŒUDS d'une vue, lus un à un — pendant exact de `viewNodes.ts`. Un
//! nœud illisible disparaît ; six niveaux au plus, 1 500 nœuds en tout.

use serde_json::Value;

use super::action::{read_action, read_actions, read_call_action};
use super::block::{read_calendar, read_carousel, read_facts, read_filters, read_stats, read_steps, read_table};
use super::field::read_fields_all;
use super::item::{
    read_empty, read_grid_item, read_items, read_journey, read_list_item, read_more, read_select, read_total,
};
use super::media::{ReadContext, read_image, read_logos};
use super::model_nodes::{
    ViewActionsStyle, ViewGridLayout, ViewListLook, ViewNode, ViewSectionLook, ViewTab, ViewTabsStyle, ViewTextStyle,
    ViewThumb,
};
use super::read::{
    get, read_align, read_badge, read_badges, read_enum, read_icon, read_key, read_line, read_lines, read_list,
    read_number, read_paragraphs, read_progress, read_title_key, read_tone, record, short_string,
};
use crate::extensions::text::utf16_len;

pub const VIEW_MAX_DEPTH: usize = 6;
pub const VIEW_MAX_NODES: usize = 1500;

/// Les enfants d'un bloc (60 au plus), au niveau `depth`.
pub fn read_children(value: Option<&Value>, context: &mut ReadContext, depth: usize) -> Vec<ViewNode> {
    if depth > VIEW_MAX_DEPTH {
        return Vec::new();
    }
    read_list(value, 60, |raw| read_node(raw, context, depth))
}

fn read_tab(value: &Value) -> Option<ViewTab> {
    let tab = record(Some(value))?;
    let raw = short_string(get(tab, "value"), 200)?;
    let label = read_line(get(tab, "label"), 40)?;
    Some(ViewTab {
        value: raw.to_owned(),
        label,
        badge: get(tab, "badge").and_then(read_badge),
        icon: read_icon(get(tab, "icon")),
    })
}

fn read_style(value: Option<&Value>) -> ViewTextStyle {
    match read_enum(value, &["body", "caption", "title", "heading"]) {
        Some("caption") => ViewTextStyle::Caption,
        Some("title") => ViewTextStyle::Title,
        Some("heading") => ViewTextStyle::Heading,
        _ => ViewTextStyle::Body,
    }
}

fn read_layout(value: Option<&Value>) -> ViewGridLayout {
    match read_enum(value, &["poster", "landscape", "square", "round"]) {
        Some("landscape") => ViewGridLayout::Landscape,
        Some("square") => ViewGridLayout::Square,
        Some("round") => ViewGridLayout::Round,
        _ => ViewGridLayout::Poster,
    }
}

fn read_thumb(value: Option<&Value>) -> ViewThumb {
    match read_enum(value, &["square", "poster", "round", "wide"]) {
        Some("poster") => ViewThumb::Poster,
        Some("round") => ViewThumb::Round,
        Some("wide") => ViewThumb::Wide,
        _ => ViewThumb::Square,
    }
}

fn is_form_id(text: &str) -> bool {
    (1..=40).contains(&text.len())
        && text
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

/// Un nombre de lignes avant « Lire la suite » : 1 à 20, entier.
fn read_clamp(value: Option<&Value>) -> Option<u8> {
    read_number(value)
        .filter(|lines| lines.fract() == 0.0 && (1.0..=20.0).contains(lines))
        .map(|lines| lines as u8)
}

fn read_rating(v: &Value, context: &ReadContext) -> Option<ViewNode> {
    let min = read_number(get(v, "min")).unwrap_or(0.5);
    let max = read_number(get(v, "max")).unwrap_or(10.0);
    let step = read_number(get(v, "step")).unwrap_or(0.5);
    let submit = read_call_action(get(v, "submit"), context)?;
    if !(min >= 0.0 && max <= 10.0 && min < max && step > 0.0 && step <= max - min) {
        return None;
    }
    Some(ViewNode::Rating {
        label: read_line(get(v, "label"), 60),
        value: read_number(get(v, "value")).filter(|value| (min..=max).contains(value)),
        min,
        max,
        step,
        submit: Box::new(submit),
        clear: read_call_action(get(v, "clear"), context).map(Box::new),
    })
}

/// Les enfants d'un nœud de niveau `depth` (un niveau plus bas).
fn children_of(depth: usize) -> impl Fn(Option<&Value>, &mut ReadContext) -> Vec<ViewNode> {
    move |raw, context| read_children(raw, context, depth + 1)
}

/// Un nœud, ou rien. `depth` : son niveau (1 pour le corps de la vue).
pub fn read_node(value: &Value, context: &mut ReadContext, depth: usize) -> Option<ViewNode> {
    let v = record(Some(value))?;
    if context.budget == 0 {
        return None;
    }
    context.spend();
    let at = |key| get(v, key);
    let children = children_of(depth);
    match at("kind").and_then(Value::as_str)? {
        "text" => read_paragraphs(at("text"), 4000).map(|text| ViewNode::Text {
            text,
            style: read_style(at("style")),
            tone: read_tone(at("tone")),
            clamp: read_clamp(at("clamp")),
        }),
        "section" => Some(ViewNode::Section {
            title: read_line(at("title"), 80),
            // Une phrase d'introduction entière : 300 (comme le lecteur TypeScript).
            subtitle: read_line(at("subtitle"), 300),
            collapsed: at("collapsed").and_then(Value::as_bool),
            actions: read_actions(at("actions"), 4, context),
            children: children(at("children"), context),
            icon: read_icon(at("icon")),
            look: match at("look").and_then(Value::as_str) {
                Some("settings") => Some(ViewSectionLook::Settings),
                Some("card") => Some(ViewSectionLook::Card),
                _ => None,
            },
        }),
        "columns" => {
            let mut nodes = children(at("children"), context);
            nodes.truncate(4);
            let aside = (at("aside").and_then(Value::as_bool) == Some(true) && nodes.len() > 1).then_some(true);
            (!nodes.is_empty()).then_some(ViewNode::Columns { children: nodes, aside })
        }
        "header" => {
            let title = read_line(at("title"), 120)?;
            Some(ViewNode::Header {
                eyebrow: read_line(at("eyebrow"), 60),
                title,
                subtitle: read_line(at("subtitle"), 200),
                image: read_image(at("image"), context),
                backdrop: read_image(at("backdrop"), context),
                meta: read_lines(at("meta"), 8, 60),
                text: read_paragraphs(at("text"), 2000),
                badges: read_badges(at("badges")),
                logos: read_logos(at("logos"), context),
                subject: read_title_key(at("subject")),
                open: read_action(at("open"), context).map(Box::new),
                actions: read_actions(at("actions"), 6, context),
                icon: read_icon(at("icon")),
                logo: read_image(at("logo"), context),
                journey: read_journey(at("journey")),
            })
        }
        "tabs" => {
            let param = read_key(at("param"));
            let tabs = read_list(at("tabs"), 12, read_tab);
            let param = param.filter(|_| tabs.len() >= 2)?;
            let selected = at("selected")
                .and_then(Value::as_str)
                .filter(|selected| tabs.iter().any(|tab| tab.value == *selected))
                .map(str::to_owned);
            let style = match read_enum(at("style"), &["tabs", "segmented", "pills"]) {
                Some("segmented") => ViewTabsStyle::Segmented,
                Some("pills") => ViewTabsStyle::Pills,
                _ => ViewTabsStyle::Tabs,
            };
            Some(ViewNode::Tabs {
                param,
                style,
                selected,
                tabs,
                sticky: at("sticky").and_then(Value::as_bool) == Some(true),
                align: read_align(at("align")),
            })
        }
        "list" => Some(ViewNode::List {
            total: read_total(at("total")),
            items: read_items(
                at("items"),
                context,
                200,
                |raw, context| read_list_item(raw, context, &children),
                |item| &item.id,
            ),
            empty: read_empty(at("empty"), context),
            more: read_more(at("more")),
            select: read_select(at("select"), context),
            thumb: read_thumb(at("thumb")),
            look: match at("look").and_then(Value::as_str) {
                Some("rows") => Some(ViewListLook::Rows),
                Some("wall") => Some(ViewListLook::Wall),
                _ => None,
            },
        }),
        "grid" => Some(ViewNode::Grid {
            layout: read_layout(at("layout")),
            row: matches!(at("row"), Some(Value::Bool(true))),
            total: read_total(at("total")),
            items: read_items(
                at("items"),
                context,
                200,
                |raw, context| read_grid_item(raw, context),
                |item| &item.id,
            ),
            empty: read_empty(at("empty"), context),
            more: read_more(at("more")),
            select: read_select(at("select"), context),
            see_all: read_action(at("seeAll"), context).map(Box::new),
        }),
        "carousel" => read_carousel(v, context),
        "calendar" => read_calendar(v, context),
        "rating" => read_rating(v, context),
        "form" => {
            let id = at("id")
                .and_then(Value::as_str)
                .filter(|id| is_form_id(id))
                .map(str::to_owned);
            let fields = read_fields_all(at("fields"), 12, None, context, false);
            let submit = read_call_action(at("submit"), context);
            let (id, fields, submit) = (id?, fields?, submit?);
            let secondary = read_actions(at("secondary"), 3, context);
            Some(ViewNode::Form {
                id,
                fields,
                submit: Box::new(submit),
                secondary,
            })
        }
        "filters" => read_filters(v, context),
        "table" => read_table(v, context),
        "notice" => read_paragraphs(at("text"), 1000).map(|text| ViewNode::Notice {
            tone: read_tone(at("tone")),
            title: read_line(at("title"), 80),
            text,
            actions: read_actions(at("actions"), 3, context),
        }),
        "stats" => read_stats(v),
        "facts" => read_facts(v),
        "progress" => read_progress(Some(v)).map(|progress| ViewNode::Progress { progress }),
        "steps" => read_steps(v, context, &children),
        "code" => at("text")
            .and_then(Value::as_str)
            .filter(|text| !text.is_empty() && utf16_len(text) <= 4000)
            .map(|text| ViewNode::Code {
                text: text.to_owned(),
                copy: matches!(at("copy"), Some(Value::Bool(true))),
            }),
        "image" => read_image(at("image"), context).map(|image| ViewNode::Image {
            image,
            caption: read_line(at("caption"), 200),
        }),
        "actions" => {
            let items = read_actions(at("items"), 6, context);
            let style = match read_enum(at("style"), &["buttons", "tiles"]) {
                Some("tiles") => ViewActionsStyle::Tiles,
                _ => ViewActionsStyle::Buttons,
            };
            (!items.is_empty()).then_some(ViewNode::Actions { items, style })
        }
        // La forme à plat (`{ kind, title, … }`), ou celle que la lecture RENVOIE (`{ kind, empty: { … } }`).
        "empty" => read_empty(
            Some(at("empty").filter(|inner| inner.is_object()).unwrap_or(v)),
            context,
        )
        .map(|empty| ViewNode::Empty { empty }),
        "divider" => Some(ViewNode::Divider),
        _ => None,
    }
}
