//! Les témoins éphémères — les cas de `playbackFlashState.test.ts` : chacun est un badge qui
//! s'est réellement affiché là où il n'avait rien à faire.

use super::flash::{FLASH_EXPIRY_MS, FlashInput, FlashKind, FlashState, arm, decide_flash, skip_accumulate};

const T0: f64 = 1_000_000.0;

/// Un état observé : `(paused, muted, inert, heure, armer avant)`.
#[derive(Clone, Copy, Default)]
struct Seen {
    paused: bool,
    muted: bool,
    inert: bool,
    at: Option<f64>,
    arm: bool,
}

fn paused(paused: bool) -> Seen {
    Seen {
        paused,
        ..Seen::default()
    }
}

/// Rejoue une suite d'états et rend les badges annoncés.
fn replay(states: &[Seen], start: FlashState) -> (Vec<FlashKind>, FlashState) {
    let mut state = start;
    let mut badges = Vec::new();
    for seen in states {
        let now = seen.at.unwrap_or(T0);
        if seen.arm {
            state = arm(state, now);
        }
        let step = decide_flash(
            state,
            FlashInput {
                paused: seen.paused,
                muted: seen.muted,
                inert: seen.inert,
                now,
            },
        );
        state = step.state;
        badges.extend(step.kind);
    }
    (badges, state)
}

fn started() -> FlashState {
    replay(&[paused(true), paused(false)], FlashState::default()).1
}

#[test]
fn nothing_is_announced_when_a_film_opens_then_toggles_are() {
    assert!(
        replay(&[paused(true), paused(false)], FlashState::default())
            .0
            .is_empty()
    );
    let (badges, _) = replay(
        &[paused(true), paused(false), paused(true), paused(false)],
        FlashState::default(),
    );
    assert_eq!(badges, [FlashKind::Pause, FlashKind::Play]);
}

#[test]
fn a_scrub_announces_neither_its_pause_nor_its_resume() {
    let armed = |paused: bool| Seen {
        paused,
        arm: true,
        ..Seen::default()
    };
    assert!(replay(&[armed(true), armed(false)], started()).0.is_empty());
    // La pause que l'utilisateur demande juste après passe.
    let (badges, _) = replay(&[armed(true), armed(false), paused(true)], started());
    assert_eq!(badges, [FlashKind::Pause]);
    // Un armement ne consomme qu'UNE bascule.
    assert_eq!(replay(&[armed(true), paused(false)], started()).0, [FlashKind::Play]);
}

#[test]
fn an_arm_expires_when_nothing_consumes_it() {
    let at = |paused: bool, arm: bool, at: f64| Seen {
        paused,
        arm,
        at: Some(at),
        ..Seen::default()
    };
    // Armé, `paused` ne bouge pas ; l'utilisateur met en pause bien plus tard : son geste s'annonce.
    let late = [at(false, true, T0), at(true, false, T0 + FLASH_EXPIRY_MS + 1.0)];
    assert_eq!(replay(&late, started()).0, [FlashKind::Pause]);
    // Dans la fenêtre de validité, la bascule est celle du lecteur : elle reste muette.
    let fresh = [at(false, true, T0), at(true, false, T0 + FLASH_EXPIRY_MS - 1.0)];
    assert!(replay(&fresh, started()).0.is_empty());
}

#[test]
fn a_source_reload_is_silent_and_work_resumes_after() {
    let inert = |paused: bool, inert: bool| Seen {
        paused,
        inert,
        ..Seen::default()
    };
    let reload = [inert(true, true), inert(false, true), inert(false, false)];
    assert!(replay(&reload, started()).0.is_empty());
    let after = [
        inert(true, true),
        inert(false, true),
        inert(false, false),
        inert(true, false),
    ];
    assert_eq!(replay(&after, started()).0, [FlashKind::Pause]);
}

#[test]
fn sound_is_announced_and_pause_wins_when_both_change() {
    let sound = |paused: bool, muted: bool| Seen {
        paused,
        muted,
        ..Seen::default()
    };
    let (badges, _) = replay(&[sound(false, true), sound(false, false)], started());
    assert_eq!(badges, [FlashKind::Mute, FlashKind::Unmute]);
    assert_eq!(replay(&[sound(true, true)], started()).0, [FlashKind::Pause]);
}

#[test]
fn skips_in_the_same_direction_add_up() {
    assert_eq!(skip_accumulate(0.0, 30.0), 30.0);
    assert_eq!(skip_accumulate(30.0, 30.0), 60.0);
    assert_eq!(skip_accumulate(-10.0, -10.0), -20.0);
    assert_eq!(
        skip_accumulate(60.0, -10.0),
        -10.0,
        "un saut dans l'autre sens repart de lui"
    );
}
