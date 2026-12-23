//! Les PLANCHES de vignettes du titre lu, gardées DÉCODÉES tant que les COMMANDES sont à l'écran
//! (H-24) : la vignette de la barre paraît sans case grise autour de l'instant lu ou visé. CEF ne
//! charge qu'au survol (la planche visée et ses deux voisines, `useTrickplay.ts`) mais le cache de
//! Chromium les garde ; ici, le cache des images n'en garde que ce que son budget hors service
//! permet : chaque planche quittée serait évincée puis redécodée.
//!
//! - à l'ouverture de la lecture, l'adresse de chaque planche est demandée au MOTEUR
//!   (`trickplayFrame` à la première case de chacune : la règle reste la sienne) ;
//! - à chaque rendu de la scène, COMMANDES VISIBLES, les planches sont demandées au cache
//!   (`images::keep`) : chargées aussitôt, jamais évincées tant qu'elles le restent ;
//! - mémoire BORNÉE : `BUDGET`, soit la planche de l'instant lu (ou survolé) et ses deux voisines ;
//!   les autres se chargent au survol, comme la référence.
//!
//! Avant le 3 déc. 2026, 150 Mio de planches étaient tenus pendant TOUTE la lecture, commandes
//! effacées comprises (et 30 s après la sortie, le temps que le cache les oublie) : relevé dans
//! l'app sur un film de 37 planches, 145 Mio de pixels — la moitié de ce qu'une lecture ajoutait à
//! la mémoire du processus hors mpv. Sous Linux à l'échelle 2, une planche en 16:9 pesait 59 Mio
//! (décodée plus grande que sa source : `trickplay.rs`, `decode_factor`).
use gpui::{Context, Window};
use tentacle_gpui_kit::{images, ribbon};

use super::PlayerStage;
use super::trickplay::shown;
use crate::chrome::peek::sheet_layout;
use crate::session::engine::trickplay_frame;
use crate::video::mpv::trace;

/// Les pixels des planches gardées, au plus : TROIS planches de 100 cases à leur taille de décodage
/// (2 400 × 1 350 : 12,4 Mio chacune) — l'instant visé et 16 min de part et d'autre, à une vignette
/// toutes les 10 s.
const BUDGET: usize = 48 * 1024 * 1024;

impl PlayerStage {
    /// Au rendu : les planches du titre lu, demandées une fois au moteur, puis tenues en service.
    pub(super) fn keep_trick_sheets(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        super::trickplay::note_window_scale(window.scale_factor());
        let Some(playing) = &self.playing else { return };
        let (watch, client) = {
            let session = playing.session.read(cx);
            (session.watch.clone(), session.client())
        };
        let Some(Ok(watch)) = watch else { return };
        let Some(selection) = watch.trickplay.clone() else {
            return;
        };
        let key = format!("{}|{}|{}", watch.item_id, selection.media_source_id, selection.width);
        let info = selection.info;
        let per_sheet = info.tile_width * info.tile_height;
        if per_sheet <= 0.0 || info.interval <= 0.0 {
            return;
        }
        if self.chrome.trick_sheets.as_ref().is_none_or(|(kept, _)| *kept != key) {
            // La grille, dite AVANT qu'une planche se décode : chacune donne alors ses couleurs au ruban.
            let grid = ribbon::Grid {
                columns: info.tile_width as u32,
                rows: info.tile_height as u32,
                count: info.thumbnail_count.max(0.0) as u32,
            };
            ribbon::expect(&watch.item_id, grid);
            // Une seule demande par titre : la clé est posée avant les réponses.
            self.chrome.trick_sheets = Some((key.clone(), Vec::new()));
            let count = (info.thumbnail_count / per_sheet).ceil().max(0.0) as usize;
            let item = watch.item_id.clone();
            cx.spawn(async move |this, cx| {
                let mut sheets = Vec::with_capacity(count);
                for sheet in 0..count {
                    let at = sheet as f64 * per_sheet * info.interval;
                    if let Some(frame) = trickplay_frame(&client, &item, selection.clone(), at)
                        .await
                        .and_then(shown)
                    {
                        sheets.push(frame);
                    }
                }
                let _ = this.update(cx, |stage, cx| {
                    if stage.chrome.trick_sheets.as_ref().is_some_and(|(kept, _)| *kept == key) {
                        trace::line("trick", || serde_json::json!({ "sheets": sheets.len() }));
                        stage.chrome.trick_sheets = Some((key, sheets));
                        cx.notify();
                    }
                });
            })
            .detach();
            return;
        }
        let Some((_, sheets)) = &self.chrome.trick_sheets else {
            return;
        };
        if sheets.is_empty() {
            return;
        }
        // Le centre : l'instant survolé, sinon l'instant lu.
        let state = playing.player.read(cx).state();
        let duration = state.duration_seconds.unwrap_or(0.0);
        let hovered = self.chrome.hover.or(self.chrome.scrub.map(|(fraction, _)| fraction));
        // Commandes effacées (on regarde le film) : rien n'est tenu — les planches quittent la
        // mémoire, et reviennent du cache disque des images dès que les commandes reparaissent.
        if hovered.is_none() && !self.chrome.presence.mounted(std::time::Instant::now()) {
            return;
        }
        let seconds = hovered.map_or(state.position_seconds.unwrap_or(0.0), |fraction| {
            f64::from(fraction) * duration
        });
        let centre = (seconds * 1000.0 / (per_sheet * info.interval)).floor().max(0.0) as usize;
        let mut order: Vec<usize> = (0..sheets.len()).collect();
        order.sort_by_key(|sheet| sheet.abs_diff(centre));
        let sheets = sheets.clone();
        let mut kept = 0;
        for sheet in order {
            let frame = &sheets[sheet];
            let (cell, columns, rows) = sheet_layout(frame);
            let display = gpui::size(cell.width * columns, cell.height * rows);
            // Pas encore décodée : comptée à sa taille attendue (le budget tient dès le départ).
            let expected = {
                let scale = window.scale_factor();
                let (w, h) = (f32::from(display.width) * scale, f32::from(display.height) * scale);
                (w.ceil() * h.ceil() * 4.0) as usize
            };
            if kept + expected > BUDGET {
                break;
            }
            let decoded = images::keep(&frame.url, display, true, window, cx);
            if decoded.is_some() {
                self.harvested(sheet, cx);
            }
            kept += decoded.unwrap_or(expected);
        }
    }
}
