//! Le lecteur « En cours » — `shell/NowPlayingSheet.tsx` (bureau) : par-dessus TOUT, sur l'encre de la page (les
//! jetons du thème, clair compris) ; en tête « ⌄ » (fermer, Échap aussi) et « EN COURS » ; au centre la grande
//! pochette (46 %, 520 px au plus) et, à côté, l'album, le titre en grand, les artistes, le cœur, l'ajout rapide
//! et le menu, d'où vient le titre et sa qualité, la progression, le transport en grand, la transition douce,
//! l'arrêt et le volume. Dessous, l'ambiance marine à la teinte de la pochette (`ocean/`).
//!
//! Il ENTRE en montant (`octaveStageIn` : 24 px, opacité, 320 ms `--ease-drawer`) et, demande de Damien (F-2 :
//! « la fermeture aussi » — CEF le démonte d'un coup), il SORT par le même chemin, plus court. GPUI n'a pas
//! d'échelle d'élément : le `scale(0.985)` de CEF se rend par les marges de la feuille. Une vue à elle : elle
//! seule se redessine au pas de la mer (quinze images par seconde) et seulement si la musique joue.

use std::cell::Cell;
use std::time::Duration;

use gpui::{Context, Entity, IntoElement, Render, Subscription, Window, div, prelude::*, px};
use tentacle_gpui_kit::{device, motion, theme};

use super::ocean::{Ocean, sea};
use super::range::seek_row;
use super::sheet_parts::{chips, head, lower, titles};
use super::transport::transport;
use crate::components::artwork::Artwork;
use crate::data::models::Track;
use crate::player::energy;
use crate::player::runtime::{self, OctavePlayer};
use crate::theme as oc;

/// Le pas de la progression quand la mer ne bouge pas (mouvement réduit).
const SLOW_TICK: Duration = Duration::from_millis(250);
/// La sortie : le chemin de l'entrée, plus court (`--duration-base`).
const CLOSE: Duration = theme::DURATION_BASE;
/// `translateY(24px)` et `scale(0.985)` d'`octaveStageIn`.
const RISE: f32 = 24.0;
const SHRINK: f32 = 0.015;

thread_local! {
    /// L'avancée de la feuille à sa dernière image (0 : fermée, 1 : posée) — la coquille s'en sert pour ne
    /// plus dessiner la page qu'elle couvre.
    static LEVEL: Cell<f32> = const { Cell::new(0.0) };
}

/// La feuille couvre-t-elle toute la page (posée, opaque) ? La coquille ne dessine alors qu'elle : rien de ce
/// qu'on ne voit pas n'est remis en page quinze fois par seconde (`useCoverPages` de CEF).
pub fn covering() -> bool {
    LEVEL.get() >= 1.0
}

/// La feuille se referme encore (sa sortie se joue) : son calque reste là jusqu'au bout.
pub fn leaving() -> bool {
    LEVEL.get() > 0.0
}

pub struct NowPlayingSheet {
    player: Entity<OctavePlayer>,
    ocean: Ocean,
    /// Le titre montré : gardé le temps de la sortie, même si la lecture vient de s'arrêter.
    shown: Option<Track>,
    ticking: bool,
    _player: Subscription,
}

impl NowPlayingSheet {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let player = runtime::get(cx);
        let watch = cx.observe(&player, |sheet, _, cx| {
            sheet.keep_ticking(cx);
            cx.notify();
        });
        let mut sheet = Self {
            player,
            ocean: Ocean::default(),
            shown: None,
            ticking: false,
            _player: watch,
        };
        sheet.keep_ticking(cx);
        sheet
    }

    /// Tant que la lecture court et que la feuille est ouverte, elle se redessine au pas de la mer.
    fn keep_ticking(&mut self, cx: &mut Context<Self>) {
        let player = self.player.read(cx);
        if self.ticking || !player.running() || !player.sheet_open {
            return;
        }
        self.ticking = true;
        cx.spawn(async move |sheet, cx| {
            loop {
                let step = if device::reduced_motion() {
                    SLOW_TICK
                } else {
                    sea::FRAME
                };
                cx.background_executor().timer(step).await;
                let going = sheet
                    .update(cx, |sheet, cx| {
                        cx.notify();
                        let player = sheet.player.read(cx);
                        player.running() && player.sheet_open
                    })
                    .unwrap_or(false);
                if !going {
                    let _ = sheet.update(cx, |sheet, _| sheet.ticking = false);
                    break;
                }
            }
        })
        .detach();
    }
}

/// Fermer la feuille.
pub fn close(cx: &mut gpui::App) {
    if let Some(player) = runtime::existing(cx) {
        player.update(cx, |player, cx| {
            player.sheet_open = false;
            cx.notify();
        });
    }
}

impl Render for NowPlayingSheet {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let player = self.player.read(cx);
        let current = player.snapshot.current.clone();
        let open = player.sheet_open && current.is_some();
        let running = player.running();
        let (position, duration) = (player.position_ms(), player.duration_ms());
        let (volume, muted) = (player.snapshot.volume, player.snapshot.muted);
        let (format, from_device) = (player.snapshot.format.clone(), player.snapshot.from_device);
        if open {
            self.shown = current;
        }
        // L'entrée et la sortie : un niveau 0 → 1 qui repart d'où il en est si l'on change d'avis.
        let level = motion::transition_in_out(
            "octave-sheet",
            open,
            (oc::DURATION_SLOW, CLOSE),
            theme::ease_drawer(),
            window,
            cx,
        );
        LEVEL.set(level);
        let Some(track) = self.shown.clone().filter(|_| open || level > 0.0) else {
            self.shown = None;
            self.ocean.release(cx);
            return div().into_any_element();
        };
        let still = device::reduced_motion();
        let rolling = open && running;
        let drive = if rolling { energy::drive(cx) } else { energy::NEUTRAL };
        let tint = crate::data::tint::of(track.artwork_url.as_deref(), cx);
        let sea = self.ocean.element(tint, rolling, still, drive, window, cx);
        let oc = oc::palette();
        let controls = transport(self.player.read(cx), true);
        // L'œuvre : une colonne de 46 % de la largeur utile (1 152 au plus), la pochette de 520 px au plus.
        let viewport = window.viewport_size();
        let usable = (f32::from(viewport.width) - 96.0).min(1152.0);
        let column = usable * 0.46;
        let side = px(column.clamp(0.0, 520.0));
        let art = div().rounded(oc::RADIUS_ART_LG).shadow(oc::shadow_art_lg()).child(
            Artwork::new("octave-sheet-art", track.artwork_url.as_deref(), side)
                .label(track.title.clone())
                .radius(oc::RADIUS_ART_LG)
                .eager()
                .render(cx),
        );
        let away = 1.0 - level;
        let (inset_x, inset_y) = (
            f32::from(viewport.width) * SHRINK / 2.0 * away,
            f32::from(viewport.height) * SHRINK / 2.0 * away,
        );
        div()
            .id("octave-now-playing")
            .absolute()
            .top(px(RISE * away + inset_y))
            .bottom(px(inset_y - RISE * away))
            .left(px(inset_x))
            .right(px(inset_x))
            .flex()
            .flex_col()
            .bg(oc.ink)
            .px_12()
            .pb_8()
            .pt(px(16.0))
            .opacity(level)
            // Elle n'arrête le pointeur qu'ouverte : en sortant, la page dessous répond déjà.
            .when(open, |sheet| sheet.occlude())
            .child(sea)
            .child(head())
            .child(
                div()
                    .relative()
                    .flex_1()
                    .w_full()
                    .max_w(px(1152.0))
                    .mx_auto()
                    .flex()
                    .items_center()
                    .gap(px(56.0))
                    .py_6()
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .w(px(column.max(0.0)))
                            .justify_center()
                            .child(art),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .min_w_0()
                            .flex_col()
                            .gap_5()
                            .child(titles(&track, cx))
                            .child(chips(&track, format.as_ref(), from_device))
                            .child(seek_row("octave-sheet-seek", position, duration))
                            .child(controls)
                            .child(lower(volume, muted, cx)),
                    ),
            )
            .into_any_element()
    }
}
