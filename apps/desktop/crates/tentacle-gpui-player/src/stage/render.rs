//! L'ARBRE de la scène : la place de la vidéo, bord à bord, la surface cliquable, l'écran de chargement
//! jusqu'à la première image, puis l'habillage (`dressing.rs`).

use std::time::Instant;

use gpui::{
    Context, DispatchPhase, Entity, InteractiveElement, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, ParentElement, Pixels, Render, ScrollEvent, Size, StatefulInteractiveElement, Styled, WeakEntity,
    Window, canvas, div,
};
use tentacle_core::playback::recovery::PlaybackOrigin;

use super::settings_read::definition_of;
use super::{PlayerStage, cursor, lights};
use crate::chrome::View;
use crate::contract::SubtitleChoice;
use crate::session::WatchSession;
use crate::video::{Player, video_slot};

impl PlayerStage {
    /// L'état du lecteur et de la séance, lu une fois pour l'image.
    fn view(&self, area: Size<Pixels>, fullscreen: bool, cx: &Context<Self>) -> Option<View> {
        let playing = self.playing.as_ref()?;
        let player = playing.player.read(cx);
        let state = player.state();
        let session = playing.session.read(cx);
        let watch = session.watch.as_ref().and_then(|watch| watch.as_ref().ok());
        let duration = state
            .duration_seconds
            .or(watch.and_then(|watch| watch.runtime_seconds))
            .unwrap_or(0.0);
        let position = state.position_seconds.unwrap_or(0.0);
        let buffered = state
            .buffered
            .iter()
            .find(|range| range.start <= position && position <= range.end)
            .map_or(0.0, |range| {
                if duration > 0.0 {
                    (range.end / duration) as f32
                } else {
                    0.0
                }
            });
        Some(View {
            size: area,
            local: self.origin(cx) == PlaybackOrigin::Device,
            paused: state.paused,
            position,
            duration,
            buffered,
            volume: state.volume,
            muted: state.muted,
            fullscreen,
            has_previous: watch.is_some_and(|watch| watch.previous_episode.is_some()),
            has_next: watch.is_some_and(|watch| watch.next_episode.is_some()),
            has_tracks: match session.local {
                Some(ref source) => !state.audio_tracks.is_empty() || !source.subtitle_files.is_empty(),
                None => watch.is_some_and(|watch| !watch.audio_tracks.is_empty() || !watch.subtitle_tracks.is_empty()),
            },
            has_quality: session.local.is_some() || !session.ladder.is_empty(),
            definition: definition_of(session, state),
            has_episodes: watch.is_some_and(|watch| watch.series_id.is_some()),
            subtitles_on: match session.local {
                Some(_) => state.current_subtitle != SubtitleChoice::Off,
                None => session.subtitle.is_some(),
            },
            pip: player.supports_pip(),
            rate: state.rate,
        })
    }
}

/// Le pointeur de TOUTE la fenêtre : un geste réveille les commandes et un glisser se suit même
/// au-dessus d'une forme qui prend les clics (une capsule, la barre) ou hors de la sienne — les
/// écoutes d'un élément, elles, se taisent sous une forme qui occulte.
fn pointer_watch(stage: WeakEntity<PlayerStage>) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |_, (), window, _| {
            let on_move = stage.clone();
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture {
                    let _ = on_move.update(cx, |stage, cx| stage.on_mouse_move(event, window, cx));
                }
            });
            // Un appui, la molette : un geste, même souris immobile — les commandes ne s'effacent pas sous qui clique
            // dix fois la même flèche. Et une présence, celle-ci en phase BULLE : l'encart arrête les siens.
            let on_down = stage.clone();
            window.on_mouse_event(move |_: &MouseDownEvent, phase, _, cx| {
                let _ = on_down.update(cx, |stage, cx| stage.on_gesture(phase, cx));
            });
            let on_wheel = stage.clone();
            window.on_mouse_event(move |_: &ScrollEvent, phase, _, cx| {
                let _ = on_wheel.update(cx, |stage, cx| stage.on_gesture(phase, cx));
            });
            let on_up = stage.clone();
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture && event.button == MouseButton::Left {
                    let _ = on_up.update(cx, |stage, cx| stage.on_mouse_up(event, window, cx));
                }
            });
        },
    )
    .absolute()
    .size_full()
}

impl Render for PlayerStage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(playing) = &self.playing else {
            return div();
        };
        let now = Instant::now();
        let fullscreen = window.is_fullscreen();
        // Bord à bord : la vidéo prend toute la fenêtre, les feux de macOS se posent dessus.
        let area = window.viewport_size();
        let (player, session): (Entity<Player>, Entity<WatchSession>) =
            (playing.player.clone(), playing.session.clone());
        let Some(view) = self.view(area, fullscreen, cx) else {
            return div();
        };
        let started = player.read(cx).state().started;
        // L'image grandit encore jusqu'ici, dans sa petite fenêtre : les commandes l'attendent.
        let away = player.read(cx).state().pip_active;
        #[cfg(feature = "bench")]
        super::frame_cost::note(self.chrome.presence.mounted(now));
        self.follow_film(cx);
        self.keep_trick_sheets(window, cx);
        if !self.chrome.presence.settled(now) {
            window.request_animation_frame();
        }
        if std::mem::take(&mut self.fullscreen_due) && !fullscreen {
            window.toggle_fullscreen();
        }
        if std::mem::take(&mut self.cursor_hide_pending) && window.is_window_active() {
            cursor::hide_until_moved(cx);
        }
        // Sous Linux l'image en vol passe AU-DESSUS de cette page, déjà là : sans ce noir, on verrait le bureau autour.
        let night = (cfg!(target_os = "linux") && away).then(|| div().absolute().inset_0().bg(gpui::rgb(0x0000_0000)));
        let mut content = div()
            .relative()
            .size_full()
            .children(night)
            .child(div().absolute().inset_0().child(video_slot(player)))
            .child(
                div()
                    .id("player-surface")
                    .absolute()
                    .inset_0()
                    .on_click(cx.listener(Self::on_surface_click)),
            );
        content = content.children(self.witness_layers(started, now, window));
        let held = self.held_picture(cx).is_some();
        let veil = self.veil(started, area, window, cx);
        self.follow_stall(veil.is_some() && held, now, window, cx);
        // Les feux s'effacent avec les commandes ; l'attente et une panne les montrent toujours.
        let mut lit = 1.0;
        let problem = self.problem_layer(&view, &session, window, cx);
        let broken = problem.is_some();
        if let Some(problem) = problem {
            // L'échec remplace l'attente : son écran, ses gestes (ou l'attente de son diagnostic).
            content = content.child(problem);
        } else if let Some(look) = veil.filter(|look| look.covers() && !held) {
            // L'attente : opaque tant que la première image n'est pas là. Ensuite la scène ne
            // peint plus de fond : la vidéo paraît dessous.
            content = content.child(self.loading_layer(&view, &session, look, window, cx).occlude());
        } else {
            // Le même titre se rouvre : sa dernière image reste, sous les commandes.
            if let Some(look) = veil.filter(|_| held) {
                content = content.children(self.held_layer(look, area, cx));
            }
            if !away {
                content = content.children(self.lone_bar(&view, now, cx));
            }
            lit = self.chrome.presence.level(now, 0);
            if self.chrome.presence.mounted(now) && !away {
                content = content.child(self.chrome_layer(&view, now, window, cx));
            }
            // Elle se fond sur le film, sans retenir un geste : les commandes sont déjà là, dessous.
            if let Some(look) = veil.filter(|_| !held) {
                let still = look.still;
                content = content.child(self.loading_layer(&view, &session, look, window, cx).opacity(still));
            }
        }
        // La barre, elle, ne se fond pas avec l'image : elle devient celle du film.
        if !held && !broken {
            content = content.children(self.landing_bar(&view, now, window, cx));
        }
        lights::show(window, lit);
        content = content.children(self.overlay_layers(started, now, window, cx));
        // La poignée de la fenêtre par-dessus tout : l'affiche de fin et les pannes se déplacent aussi.
        content = content.children(lights::grip(window));
        #[cfg(feature = "bench")]
        let content = content.child(lights::probe());
        div()
            .size_full()
            .relative()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .child(pointer_watch(cx.entity().downgrade()))
            .child(content)
    }
}
