//! Le DÉPART d'une image : demandée par une boîte, ou préparée d'avance (`warm`) ; et son arrivée, dite à
//! toutes les vues qui l'attendent. Sorti de `pipeline.rs`.
use std::sync::Arc;
use std::time::Instant;

use gpui::{App, RenderImage, Window};
use smallvec::SmallVec;

use super::pipeline::{Entry, ImagePipeline, Slot};
use super::slots::Ticket;
use super::types::key_of;

impl ImagePipeline {
    pub(super) fn start(&mut self, key: u64, uri: String, window: &mut Window, cx: &mut App) {
        self.loads += 1;
        if self.via_img {
            self.img_loads += 1;
        }
        let failures = self.entries.get(&key).map_or(0, |entry| entry.failures);
        let mut entry = match super::first_screen::take(key) {
            Some(image) => {
                self.seen.insert(key);
                self.arrived(image, true)
            }
            None => self.run(key, uri, cx),
        };
        entry.failures = failures;
        entry.uses.push((self.owner, self.tour));
        entry.shown = (!self.offscreen).then_some((self.owner, self.tour));
        entry.waiting.push(window.current_view());
        self.entries.insert(key, entry);
    }

    /// Charge une image D'AVANCE, sans la montrer : elle ira au cache disque décodée ; demandée avant d'être
    /// là, elle est rejointe. Rien si elle est connue, ou déjà sur le disque.
    pub fn warm(&mut self, uri: String, cx: &mut App) {
        let key = key_of(&uri);
        if self.entries.contains_key(&key) || super::spill::holds(&uri) {
            return;
        }
        self.loads += 1;
        self.offscreen = true;
        let entry = self.run(key, uri, cx);
        self.offscreen = false;
        self.entries.insert(key, entry);
    }

    /// Lance le chargement ; rend l'entrée à ranger (à personne encore).
    fn run(&mut self, key: u64, uri: String, cx: &mut App) -> Entry {
        let this = self.this.clone();
        // « En vol » pour le banc, du départ jusqu'à l'image prête à dessiner
        // (récupération ET décodage : une seule garde).
        let busy = crate::activity::track();
        let mut entry = self.waiting_entry(!self.seen.contains(&key));
        // Hors de l'écran (à l'approche seulement) : après les images qu'on voit (`slots.rs`).
        entry.ticket = Ticket::new(!self.offscreen);
        let load = cx
            .background_executor()
            .spawn(self.loader.clone().load(uri, entry.ticket.clone()));
        entry.task = Some(cx.spawn(async move |cx| {
            let result = load.await;
            let mut waiting = SmallVec::new();
            let _ = this.update(cx, |this, _cx| {
                if let Some(entry) = this.entries.get_mut(&key) {
                    waiting = std::mem::take(&mut entry.waiting);
                    match result {
                        Ok(image) => {
                            entry.slot = Slot::Ready(image);
                            entry.loaded_at = Some(Instant::now());
                            // Préparée d'avance, elle n'a encore été montrée à personne : son sursis part d'ici.
                            if entry.uses.is_empty() {
                                entry.used_at = Instant::now();
                            } else {
                                this.seen.insert(key);
                            }
                        }
                        Err(err) => {
                            log::warn!("image : {err:#}");
                            entry.slot = Slot::Failed {
                                at: Instant::now(),
                                wake: false,
                                settled: err.downcast_ref::<super::diagnose::Unsupported>().is_some(),
                            };
                            entry.failures += 1;
                        }
                    }
                }
                // Fin d'une rafale : le tas rendra les tampons de décodage, au prochain passage de la purge.
                if !this.entries.values().any(|entry| matches!(entry.slot, Slot::Loading)) {
                    this.freed = true;
                }
            });
            drop(busy);
            cx.update(|cx| {
                for view in waiting {
                    cx.notify(view);
                }
            });
        }));
        entry
    }

    /// L'entrée d'une image déjà là, à personne encore.
    pub(super) fn arrived(&self, image: Arc<RenderImage>, fade: bool) -> Entry {
        Entry {
            slot: Slot::Ready(image),
            loaded_at: Some(Instant::now()),
            ..self.waiting_entry(fade)
        }
    }

    /// L'entrée d'une image qui charge, à personne encore. `fade` : elle paraîtra en fondu.
    fn waiting_entry(&self, fade: bool) -> Entry {
        Entry {
            slot: Slot::Loading,
            uses: SmallVec::new(),
            used_at: Instant::now(),
            seq: self.loads,
            loaded_at: None,
            fade,
            painted: false,
            ghost: false,
            failures: 0,
            shown: None,
            waiting: SmallVec::new(),
            ticket: Default::default(),
            task: None,
        }
    }
}
