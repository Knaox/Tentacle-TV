//! LA RÉPONSE À UNE FRAPPE : ce qu'on sait déjà (`memory`), à l'image suivante, puis celle du serveur. Une
//! demande à la fois : la saisie qui a changé entre-temps part dès que la réponse arrive, ou à bout de
//! patience ; une réponse en retard d'une lettre sert encore, ses titres répondent à la suivante.
use std::time::Duration;

use gpui::Context;
use tentacle_client::{OmniboxPalette, Refused};
use tentacle_gpui_kit::engine;
use tentacle_gpui_kit::theme::extract;

use super::{Palette, ask_palette, memory, order};

/// Une demande qui traîne ne retient pas la suivante plus longtemps (un serveur lent).
const PATIENCE: Duration = Duration::from_millis(180);

impl Palette {
    /// Une lettre : ce qu'on sait déjà y répond tout de suite, et la demande part.
    pub(super) fn typed(&mut self, cx: &mut Context<Self>) {
        self.answer_from_here(cx);
        if self.asked.is_none() {
            self.fetch(cx);
        } else if self.waiting.is_none() {
            self.waiting = Some(cx.spawn(async move |palette, cx| {
                cx.background_executor().timer(PATIENCE).await;
                let _ = palette.update(cx, |palette, cx| palette.fetch(cx));
            }));
        }
        cx.notify();
    }

    /// La réponse déjà reçue à cette saisie, sinon ce que ses titres connus en disent ; à défaut, ce qui est à
    /// l'écran y reste jusqu'à la réponse.
    pub(super) fn answer_from_here(&mut self, cx: &mut Context<Self>) {
        let query = self.value(cx);
        let memory = memory::memory();
        let memory = memory.borrow();
        if let Some(known) = memory.answer(&query).or_else(|| memory.guess(&query)) {
            self.answered(known, cx);
        }
    }

    /// Demande la palette de la saisie du moment.
    pub(super) fn fetch(&mut self, cx: &mut Context<Self>) {
        self.waiting = None;
        let (query, client) = (self.value(cx), engine::client(cx));
        self.asked = Some(query.clone());
        cx.spawn(async move |palette, cx| {
            let answer = ask_palette(client, query.clone()).await;
            let _ = palette.update(cx, |palette, cx| palette.received(query, answer, cx));
        })
        .detach();
        cx.notify();
    }

    fn received(&mut self, query: String, answer: Result<OmniboxPalette, Refused>, cx: &mut Context<Self>) {
        let now = self.value(cx);
        if let Ok(view) = answer {
            let view = order::arranged(view);
            memory::memory().borrow_mut().learn(&view);
            if query == now {
                self.answered(view, cx);
            } else {
                // En retard d'une lettre : ses titres servent déjà la saisie d'après.
                self.answer_from_here(cx);
            }
        }
        if self.asked.as_ref() == Some(&query) {
            self.asked = None;
            if query != now {
                self.fetch(cx);
            }
        }
        cx.notify();
    }

    pub(super) fn answered(&mut self, view: OmniboxPalette, cx: &mut Context<Self>) {
        // Déjà montrée telle quelle : l'option que le clavier vient de choisir reste.
        if self.shown.as_ref() == Some(&view) {
            return;
        }
        // La même saisie, mieux répondue : l'option choisie à la main garde le choix.
        let held = self.shown.as_ref().filter(|shown| shown.query == view.query);
        let held = held.and_then(|shown| Some(shown.lines.get(usize::try_from(self.active).ok()?)?.path.clone()));
        let kept = held
            .filter(|path| self.active > 0 && path.is_some())
            .and_then(|path| view.lines.iter().position(|line| line.path == path));
        // Une saisie : la première option est active ; la barre vide : aucune.
        let none = view.query.trim().is_empty() || view.options.is_empty();
        self.active = if none { -1 } else { kept.unwrap_or(0) as i64 };
        self.shown = Some(view);
        self.dress(cx);
        cx.notify();
    }

    /// La feuille prend les couleurs du premier résultat (son image est à l'écran : aucune demande de plus).
    fn dress(&mut self, cx: &mut Context<Self>) {
        let hero = self.shown.as_ref().filter(|shown| order::has_hero(shown));
        let url = hero.and_then(|shown| shown.lines.first()?.image_url.clone());
        if self.skin_of == url {
            return;
        }
        self.skin_of = url.clone();
        let Some(url) = url else {
            (self.skin, self.reading) = (None, None);
            return;
        };
        if let Some(skin) = extract::known(&url) {
            (self.skin, self.reading) = (Some(skin), None);
            return;
        }
        let skin = extract::of(&url, cx);
        self.reading = Some(cx.spawn(async move |palette, cx| {
            let skin = skin.await;
            let _ = palette.update(cx, |palette, cx| {
                palette.skin = skin;
                cx.notify();
            });
        }));
    }
}
