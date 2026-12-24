//! LES IMAGES de la page : ce qu'elle demande au serveur tant que le disque ne l'a pas, et l'image de sa scène.
use gpui::Context;
use tentacle_client::OfflineListEntry;
use tentacle_gpui_kit::theme::film;

use super::cards;
use super::downloads::DownloadsPage;
use crate::catalog::scene::Picture;
use crate::queue::group;
use crate::queue::pictures::Art;

impl DownloadsPage {
    /// Demande au serveur les images que le disque n'a pas encore, pour ce qui se voit.
    pub(super) fn ask_pictures(
        &self,
        cards: &[group::Card],
        leader: Option<&OfflineListEntry>,
        cx: &mut Context<Self>,
    ) {
        self.queue.update(cx, |queue, cx| {
            if let Some(leader) = leader {
                queue.want(leader, Art::Scene, cx);
                queue.want(leader, Art::Poster, cx);
            }
            for card in cards.iter().take(self.shown("", cards::FIRST)) {
                match card {
                    group::Card::Single(entry) => {
                        queue.want(entry, Art::Wide, cx);
                        if entry.series_name.is_none() {
                            queue.want(entry, Art::Poster, cx);
                        }
                    }
                    group::Card::Series { key, waiting, .. } => {
                        queue.want(&waiting[0], Art::Scene, cx);
                        if self.unfolded.contains(key) {
                            for entry in waiting.iter().take(self.shown(key, cards::FIRST)) {
                                queue.want(entry, Art::Wide, cx);
                            }
                        }
                    }
                }
            }
        });
    }

    /// L'image de la scène ; celle d'avant reste dessous le temps que la nouvelle paraisse.
    pub(super) fn scene_picture(&mut self, entry: &OfflineListEntry, cx: &mut Context<Self>) -> Picture {
        let queue = self.queue.read(cx);
        let (image, poster) = (
            queue.pictures.of(entry, Art::Scene),
            queue.pictures.of(entry, Art::Poster),
        );
        if image.is_some() && self.picture.0 != image {
            self.picture = (image.clone(), self.picture.0.take());
        }
        film::show_any(&[image.as_deref(), poster.as_deref()], cx);
        Picture {
            image,
            before: self.picture.1.clone(),
            poster,
        }
    }
}
