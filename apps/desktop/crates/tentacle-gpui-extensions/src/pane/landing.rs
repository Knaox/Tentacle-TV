//! LA VUE ARRIVE dans une feuille déjà ouverte. Ce qu'on y lisait ne s'éteint ni ne bouge ; seul le NEUF paraît, en
//! fondu, pendant que les places vides s'effacent.
use std::time::{Duration, Instant};

use gpui::{Context, Div, Pixels, Window, div, prelude::*, px};
use tentacle_client::{ViewDocument, ViewImage, ViewNode, ViewTextStyle};
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::{device, motion};

use super::Pane;
use super::render::SHEET_PAD;
use crate::waiting::{SECTION_GAP, WORDS_KEY};
use crate::{look, media, summaries};

/// Le résumé connu ne remplace l'attente qu'après ce temps : la vue, d'ordinaire, est là avant lui.
pub(super) const TELL_AFTER: Duration = Duration::from_millis(350);
/// Le fondu de ce qui prend la place d'une attente.
pub(crate) const ARRIVAL: Duration = Duration::from_millis(180);
/// Ce qui sépare la suite d'une fiche de sa scène.
const REST_TOP: Pixels = px(8.0);

/// La vue est là : depuis quand, et le résumé qu'on lisait à cet instant.
#[derive(Clone)]
pub struct Landed {
    at: Instant,
    told: Option<String>,
}

/// Le rang, dans cette section, du texte qu'on lisait déjà ; il n'y est qu'à la place que l'attente lui a donnée : au
/// plus une ligne avant lui. PUR, testé.
fn told_at(section: &ViewNode, told: &str) -> Option<usize> {
    let ViewNode::Section {
        title: Some(_),
        subtitle: None,
        collapsed: None,
        actions,
        children,
        icon: None,
        look: None,
    } = section
    else {
        return None;
    };
    let is_told = |node: &ViewNode| matches!(node, ViewNode::Text { text, style: ViewTextStyle::Body, .. } if text.trim() == told.trim());
    let rank = children.iter().position(is_told)?;
    let line = |node: &ViewNode| {
        matches!(
            node,
            ViewNode::Text {
                style: ViewTextStyle::Caption,
                ..
            }
        )
    };
    (actions.is_empty() && rank <= 1 && children[..rank].iter().all(line)).then_some(rank)
}

impl Pane {
    /// L'affiche d'une fiche. Semée, celle de la carte reste dessous : la vue la redit souvent dans une autre taille, et la
    /// place ne s'éteint pas le temps de la lire.
    pub(crate) fn hero_poster(
        &self,
        key: &str,
        image: &ViewImage,
        shown: gpui::Size<Pixels>,
        cx: &mut Context<Self>,
    ) -> Vec<ImageBox> {
        let card = self.ui.card.as_ref().and_then(|seed| match seed.doc.body.first() {
            Some(ViewNode::Header { image, .. }) => image.as_ref(),
            _ => None,
        });
        let Some(card) = card else {
            return vec![media::image_box(look::id(key, "poster"), image, shown, cx)];
        };
        let mut faces = vec![media::image_box(look::id(key, "poster-card"), card, shown, cx)];
        if image.url != card.url {
            let face = media::image_box(look::id(key, "poster"), image, shown, cx);
            faces.push(face.placeholder(Placeholder::None));
        }
        faces
    }

    /// Le résumé que la feuille semée montre à cet instant.
    fn told(&self, at: Instant, cx: &Context<Self>) -> Option<String> {
        let subject = self.ui.card.as_ref().and_then(|card| card.subject.as_deref());
        let late = at.duration_since(self.born) >= TELL_AFTER;
        summaries::of(subject, cx).filter(|_| late)
    }

    /// Tout ce qui suit la scène d'une fiche.
    pub(super) fn sheet_rest(&mut self, doc: &ViewDocument, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let rest = div()
            .relative()
            .w_full()
            .px(px(SHEET_PAD))
            .pt(REST_TOP)
            .pb(px(SHEET_PAD))
            .flex()
            .flex_col()
            .gap(px(28.0));
        if self.is_seeded() {
            return rest.child(match self.failed.clone() {
                Some(code) => self.failed_view(&code, cx),
                None => {
                    let told = self.told(Instant::now(), cx);
                    self.sheet_wait(told.as_deref(), true, cx)
                }
            });
        }
        if !self.ui.sown {
            return rest.children(self.nodes(&doc.body, "n", 1, window, cx));
        }
        let landed = match &self.ui.landed {
            Some(landed) => landed.clone(),
            None => {
                let at = Instant::now();
                let told = self.told(at, cx);
                self.ui.landed.insert(Landed { at, told }).clone()
            }
        };
        let told = landed.told.as_deref();
        let known = told
            .zip(doc.body.get(1))
            .and_then(|(told, section)| Some((section, told_at(section, told)?)));
        let known = known.map(|(section, rank)| self.told_section(section, rank, window, cx));
        let from = 1 + usize::from(known.is_some());
        let new = self.nodes(&doc.body, "n", from, window, cx);
        let new = new.into_iter().enumerate().map(|(index, block)| {
            let block = div().w_full().child(block);
            motion::fade_in(("ext-land", index + from), block, ARRIVAL)
        });
        let leaving = self.leaving(&landed, known.is_none(), window, cx);
        rest.children(known).children(new).children(leaving)
    }

    /// La section du résumé qu'on lisait : il reste tel quel, à la même hauteur ; son titre et ses voisins paraissent. Sans
    /// accroche au-dessus de lui, la ligne que l'attente lui gardait reste vide.
    fn told_section(&mut self, section: &ViewNode, rank: usize, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let ViewNode::Section { title, children, .. } = section else {
            return div();
        };
        let (key, words) = ("n.1", format!("n.1.{rank}"));
        // Déplié pendant l'attente, il le reste.
        if self.ui.unclamped.remove(WORDS_KEY) {
            self.ui.unclamped.insert(words.clone());
        }
        let empty = (rank == 0).then(|| self.lead_line(cx));
        let head = self.section_node(
            key,
            title.as_deref(),
            None,
            None,
            None,
            &[],
            &children[..rank],
            window,
            cx,
        );
        let told = self.node(&children[rank], &words, window, cx);
        let after = self.nodes(children, key, rank + 1, window, cx);
        let after = div().w_full().flex().flex_col().gap(SECTION_GAP).children(after);
        let more = children.len() > rank + 1;
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(SECTION_GAP)
            .children(empty)
            .child(motion::fade_in("ext-land-head", head, ARRIVAL))
            .child(told)
            .children(more.then(|| motion::fade_in("ext-land-after", after, ARRIVAL)))
    }

    /// Les places vides s'effacent à mesure que le neuf paraît ; `words` : le résumé s'efface avec elles (la vue en dit un
    /// autre), sinon il est resté à sa place et ne se dessine pas deux fois.
    fn leaving(&mut self, landed: &Landed, words: bool, window: &mut Window, cx: &mut Context<Self>) -> Option<Div> {
        let along = landed.at.elapsed().as_secs_f32() / ARRIVAL.as_secs_f32();
        if along >= 1.0 || device::reduced_motion() {
            return None;
        }
        window.request_animation_frame();
        let wait = self.sheet_wait(landed.told.as_deref(), words, cx);
        let place = div().absolute().top_0().left_0().right_0();
        Some(place.px(px(SHEET_PAD)).pt(REST_TOP).opacity(1.0 - along).child(wait))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn section(children: serde_json::Value) -> ViewNode {
        serde_json::from_value(
            json!({ "kind": "section", "title": "Synopsis", "subtitle": null, "collapsed": null,
            "actions": [], "icon": null, "children": children }),
        )
        .expect("une section")
    }

    fn text(text: &str, style: &str) -> serde_json::Value {
        json!({ "kind": "text", "text": text, "style": style, "tone": "neutral", "clamp": null })
    }

    #[test]
    fn what_was_being_read_keeps_its_place_only_where_the_wait_put_it() {
        let words = text("Un résumé.", "body");
        let line = text("« Une accroche »", "caption");
        assert_eq!(told_at(&section(json!([words])), "Un résumé. "), Some(0));
        assert_eq!(told_at(&section(json!([line, words])), "Un résumé."), Some(1));
        assert_eq!(told_at(&section(json!([line, line, words])), "Un résumé."), None);
        assert_eq!(told_at(&section(json!([words])), "Un autre."), None);
        let other = json!({ "kind": "divider" });
        assert_eq!(told_at(&section(json!([other, words])), "Un résumé."), None);
        assert_eq!(
            told_at(&serde_json::from_value(other).expect("un filet"), "Un résumé."),
            None
        );
    }
}
