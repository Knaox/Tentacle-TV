//! Les SUGGESTIONS de la barre pendant la frappe — `search/OctaveSearchBox.tsx` : 90 ms après la dernière lettre,
//! quelques artistes, titres et albums de la bibliothèque (`search`, 6) et les recherches récentes, rangés par
//! la RÈGLE du moteur (`page` › `suggestions`) ; une liste flottante sous le champ (encre de menu opaque, rayon et
//! ombre du menu, `p-1.5`), une rangée de 44 par suggestion (l'icône de sa sorte, le titre · le sous-titre
//! tertiaire ; une récente a son ✕). Les flèches la parcourent (de la saisie au dernier, puis retour), Entrée
//! cherche la suggestion désignée, un clic aussi, Échap la ferme. Aucune recherche complète ne part d'ici.

use std::time::Duration;

use gpui::{AnyElement, Context, SharedString, deferred, div, prelude::*, px};
use serde_json::{Value, json};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::{engine, t, theme};

use super::search::SearchView;
use crate::data::{door, music, search_history};
use crate::theme as oc;

/// `SUGGEST_DEBOUNCE_MS` : le temps de laisser finir une lettre tapée d'un trait.
const DEBOUNCE: Duration = Duration::from_millis(90);
const LIBRARY_LIMIT: i64 = 6;

#[derive(Default)]
pub struct Suggest {
    pub items: Vec<Value>,
    /// La suggestion désignée par les flèches (-1 : la saisie).
    pub active: isize,
    pub open: bool,
    serial: u64,
}

/// La suggestion suivante : de la saisie (-1) au dernier, puis retour à la saisie (`moveActive`).
pub fn move_active(active: isize, count: usize, step: isize) -> isize {
    if count == 0 {
        return -1;
    }
    let (count, next) = (count as isize, active + step);
    if next < -1 {
        count - 1
    } else if next >= count {
        -1
    } else {
        next
    }
}

/// Le texte de la suggestion désignée, s'il y en a une (Entrée la cherche à la place de la saisie).
pub fn chosen(suggest: &Suggest) -> Option<String> {
    let index = usize::try_from(suggest.active).ok()?;
    suggest.items.get(index)?["text"].as_str().map(str::to_owned)
}

/// Ce que Tab met dans la barre : la suggestion désignée par les flèches, sinon la première de la liste montrée ;
/// rien sans liste (Tab garde alors son rôle).
pub fn tab_pick(suggest: &Suggest) -> Option<String> {
    if !suggest.open {
        return None;
    }
    let index = usize::try_from(suggest.active).unwrap_or(0);
    suggest.items.get(index)?["text"].as_str().map(str::to_owned)
}

/// La saisie a changé : la liste s'ouvre, les suggestions suivent après la pause de frappe.
pub fn typed(view: &mut SearchView, draft: String, cx: &mut Context<SearchView>) {
    let suggest = view.suggest_mut();
    suggest.serial += 1;
    suggest.open = true;
    suggest.active = -1;
    let serial = suggest.serial;
    if draft.trim().is_empty() {
        suggest.items.clear();
        cx.notify();
        return;
    }
    let recents = search_history::recents(cx);
    let client = engine::client(cx);
    cx.spawn(async move |this, cx| {
        cx.background_executor().timer(DEBOUNCE).await;
        if this
            .update(cx, |view, _| view.suggest_mut().serial != serial)
            .unwrap_or(true)
        {
            return;
        }
        let found = music::search(client.clone(), draft.clone(), LIBRARY_LIMIT)
            .await
            .unwrap_or_default();
        let first_artist =
            |artists: &[crate::data::models::ArtistRef]| artists.first().map(|artist| artist.name.clone());
        let library: Vec<Value> = found
            .artists
            .iter()
            .map(|artist| json!({ "kind": "artist", "title": artist.name, "subtitle": null }))
            .chain(found.tracks.iter().map(
                |track| json!({ "kind": "track", "title": track.title, "subtitle": first_artist(&track.artists) }),
            ))
            .chain(found.albums.iter().map(
                |album| json!({ "kind": "album", "title": album.title, "subtitle": first_artist(&album.artists) }),
            ))
            .collect();
        let ask =
            json!({ "type": "page", "op": "suggestions", "draft": draft, "recents": recents, "library": library });
        let told = door::ask(&client, ask).await.ok();
        let _ = this.update(cx, |view, cx| {
            let suggest = view.suggest_mut();
            if suggest.serial == serial {
                suggest.items = told
                    .and_then(|told| told["suggestions"].as_array().cloned())
                    .unwrap_or_default();
                cx.notify();
            }
        });
    })
    .detach();
}

fn glyph(kind: &str) -> Icon {
    match kind {
        "recent" => Icon::Clock,
        "artist" => Icon::User,
        "album" => Icon::Disc,
        _ => Icon::MusicNote,
    }
}

/// La liste flottante, ou rien.
pub fn list(suggest: &Suggest, focused: bool, cx: &mut Context<SearchView>) -> Option<AnyElement> {
    if !(suggest.open && focused) || suggest.items.is_empty() {
        return None;
    }
    let oc = oc::palette();
    let p = theme::palette();
    let rows = suggest.items.iter().enumerate().map(|(index, item)| {
        let kind = item["kind"].as_str().unwrap_or("track").to_owned();
        let text = item["text"].as_str().unwrap_or_default().to_owned();
        let title = item["title"].as_str().unwrap_or_default().to_owned();
        let subtitle = item["subtitle"].as_str().map(str::to_owned);
        let active = suggest.active == index as isize;
        let (run, forget) = (text.clone(), text.clone());
        div()
            .id(SharedString::from(format!("octave-suggestion-{index}")))
            .flex()
            .min_h(px(44.0))
            .items_center()
            .gap_3()
            .rounded(oc::RADIUS_NAV)
            .px_3()
            .py(px(6.0))
            .text_sm()
            .cursor_pointer()
            .when(active, |row| row.bg(oc.selected))
            .on_hover(cx.listener(move |view, hovered: &bool, _, cx| {
                if *hovered {
                    view.suggest_mut().active = index as isize;
                    cx.notify();
                }
            }))
            .child(icon(glyph(&kind), px(16.0), p.text_tertiary))
            .child(
                // Une ligne : le titre puis « · sous-titre », coupés ensemble au bord (`truncate` du web).
                div()
                    .min_w_0()
                    .flex_1()
                    .flex()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .child(div().flex_shrink_0().text_color(p.text_primary).child(title))
                    .children(subtitle.map(|subtitle| {
                        div()
                            .min_w_0()
                            .truncate()
                            .text_color(p.text_tertiary)
                            .child(format!("\u{a0}· {subtitle}"))
                    })),
            )
            .when(kind == "recent", |row| {
                row.child(
                    div()
                        .id(SharedString::from(format!("octave-suggestion-{index}-forget")))
                        .size_8()
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .tooltip(tentacle_gpui_kit::components::tip(t!(
                            "music:search.forget",
                            query = forget.clone()
                        )))
                        .child(icon(Icon::X, px(14.0), p.text_quaternary))
                        .on_click(move |_, _, cx| {
                            cx.stop_propagation();
                            search_history::forget(&forget, cx);
                        }),
                )
            })
            .on_click(move |_, _, cx| super::search_home::search(&run, cx))
    });
    // Par-dessus la page (peinte APRÈS elle : `deferred`), sous le champ, à sa largeur.
    let panel = div()
        .w_full()
        .p(px(6.0))
        .rounded(theme::RADIUS_XL)
        .bg(oc.ink_menu)
        .shadow(oc::shadow_menu())
        .occlude()
        .children(rows);
    Some(
        div()
            .absolute()
            .left_0()
            .right_0()
            .top_full()
            .mt_2()
            .child(deferred(panel).with_priority(1))
            .into_any_element(),
    )
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{Suggest, tab_pick};

    fn listed(active: isize, open: bool) -> Suggest {
        Suggest {
            items: vec![
                json!({ "text": "Imagine Dragons" }),
                json!({ "text": "Imagine John Lennon" }),
            ],
            active,
            open,
            ..Suggest::default()
        }
    }

    #[test]
    fn tab_prend_la_suggestion_designee_sinon_la_premiere() {
        assert_eq!(tab_pick(&listed(-1, true)).as_deref(), Some("Imagine Dragons"));
        assert_eq!(tab_pick(&listed(1, true)).as_deref(), Some("Imagine John Lennon"));
        // Liste fermée (Échap) ou vide : Tab garde son rôle.
        assert_eq!(tab_pick(&listed(-1, false)), None);
        assert_eq!(tab_pick(&Suggest::default()), None);
    }
}
