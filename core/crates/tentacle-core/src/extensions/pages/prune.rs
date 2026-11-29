//! Une vue ne montre jamais un geste que l'app ne sait pas faire : les gestes
//! d'app sur un titre TMDB que CE CLIENT ne sert pas (`title::title_act_served`)
//! sont retirés de la vue lue, partout où un geste peut se poser. Une action
//! « obligatoire » d'un nœud (envoi, note) n'est jamais un geste de titre.
//!
//! `marks` : le client sait poser les marques du compte (noter, Ma liste,
//! j'aime) — il le DÉCLARE (`ViewClientContext::title_marks`) ; sans cela, ces
//! trois gestes tombent, comme avant.

use crate::extensions::views::{
    ViewAction, ViewDo, ViewDocument, ViewEmpty, ViewField, ViewGridItem, ViewListItem, ViewNode,
};

use super::title::title_act_served;

fn served(action: &ViewAction, marks: bool) -> bool {
    match &action.action {
        ViewDo::Title { act, .. } => title_act_served(*act, marks),
        _ => true,
    }
}

fn keep(actions: &mut Vec<ViewAction>, marks: bool) {
    actions.retain(|action| served(action, marks));
}

fn keep_one(action: &mut Option<ViewAction>, marks: bool) {
    if action.as_ref().is_some_and(|action| !served(action, marks)) {
        *action = None;
    }
}

fn keep_boxed(action: &mut Option<Box<ViewAction>>, marks: bool) {
    if action.as_ref().is_some_and(|action| !served(action, marks)) {
        *action = None;
    }
}

fn keep_empty(empty: &mut Option<ViewEmpty>, marks: bool) {
    if let Some(empty) = empty {
        keep_one(&mut empty.action, marks);
    }
}

fn keep_fields(fields: &mut [ViewField], marks: bool) {
    for field in fields {
        keep_boxed(&mut field.change, marks);
    }
}

pub fn prune_list_item(item: &mut ViewListItem, marks: bool) {
    keep_one(&mut item.open, marks);
    keep_one(&mut item.primary, marks);
    keep(&mut item.actions, marks);
    keep_fields(&mut item.controls, marks);
    prune_nodes(&mut item.detail, marks);
}

pub fn prune_grid_item(item: &mut ViewGridItem, marks: bool) {
    keep_one(&mut item.open, marks);
    keep_one(&mut item.primary, marks);
    keep(&mut item.actions, marks);
}

fn prune_node(node: &mut ViewNode, marks: bool) {
    match node {
        ViewNode::Section { actions, children, .. } => {
            keep(actions, marks);
            prune_nodes(children, marks);
        }
        ViewNode::Columns { children, .. } => prune_nodes(children, marks),
        ViewNode::Header { open, actions, .. } => {
            keep_boxed(open, marks);
            keep(actions, marks);
        }
        ViewNode::List {
            items, empty, select, ..
        } => {
            items.iter_mut().for_each(|item| prune_list_item(item, marks));
            keep_empty(empty, marks);
            if let Some(select) = select {
                keep(&mut select.actions, marks);
            }
        }
        ViewNode::Grid {
            items,
            empty,
            select,
            see_all,
            ..
        } => {
            items.iter_mut().for_each(|item| prune_grid_item(item, marks));
            keep_empty(empty, marks);
            keep_boxed(see_all, marks);
            if let Some(select) = select {
                keep(&mut select.actions, marks);
            }
        }
        ViewNode::Carousel { slides } => slides.iter_mut().for_each(|slide| {
            keep_one(&mut slide.open, marks);
            keep(&mut slide.actions, marks);
        }),
        ViewNode::Calendar { events, .. } => events.iter_mut().for_each(|event| keep_one(&mut event.open, marks)),
        ViewNode::Form { fields, secondary, .. } => {
            keep_fields(fields, marks);
            keep(secondary, marks);
        }
        ViewNode::Table { rows, empty, .. } => {
            for row in rows {
                keep_one(&mut row.open, marks);
                keep(&mut row.actions, marks);
                row.cells
                    .iter_mut()
                    .filter_map(|cell| cell.control.as_mut())
                    .for_each(|field| keep_boxed(&mut field.change, marks));
            }
            keep_empty(empty, marks);
        }
        ViewNode::Notice { actions, .. } | ViewNode::Actions { items: actions, .. } => keep(actions, marks),
        ViewNode::Steps { items } => items.iter_mut().for_each(|step| prune_nodes(&mut step.children, marks)),
        ViewNode::Empty { empty } => keep_one(&mut empty.action, marks),
        _ => {}
    }
}

pub fn prune_nodes(nodes: &mut [ViewNode], marks: bool) {
    nodes.iter_mut().for_each(|node| prune_node(node, marks));
}

/// Retire d'une vue lue les gestes que l'app ne sait pas faire.
pub fn prune_document(view: &mut ViewDocument, marks: bool) {
    keep(&mut view.toolbar, marks);
    prune_nodes(&mut view.body, marks);
}
