//! 1.60 › « Combien de temps avez-vous ? » : la glissière et les affiches. On tire, l'heure de fin suit, et
//! seuls les titres qui tiennent dans la soirée restent allumés.
use gpui::{AnyElement, Div, IntoElement, ParentElement, Styled};
use tentacle_gpui_kit::{t, theme};

use super::art::{FILMS, Framing, SAIL, picture};
use super::faux::{alpha, cursor, headline, words};
use super::stage::{Motion, Stage, palette_of};

/// Une heure ; la main prend la poignée ; elle tire jusqu'au bout ; tout est allumé ; elle revient à deux heures.
pub static STEPS: &[u32] = &[900, 700, 1700, 1100, 1700, 2000];

/// La soirée commence à 21 h.
const START: i64 = 21 * 60;
/// Le bout de la glissière (3 h 50), et son début.
const RANGE: (f32, f32) = (30.0, 230.0);
/// Les durées, de la plus courte à la plus longue, et le film de chacune.
const TITLES: [(i64, usize); 12] = [
    (42, 7),
    (58, 11),
    (84, 5),
    (92, 3),
    (98, 6),
    (107, 9),
    (116, 1),
    (128, 10),
    (139, 8),
    (152, 0),
    (171, 4),
    (214, 2),
];
const TRACK: (f32, f32, f32) = (206.0, 68.0, 246.0);
const PANEL: (f32, f32, f32, f32) = (24.0, 22.0, 592.0, 92.0);

fn chosen(step: usize) -> f32 {
    match step {
        0 | 1 => 60.0,
        2 | 3 => RANGE.1,
        _ => 120.0,
    }
}

/// La place du temps `minutes` sur la piste (0 à 1). PUR.
fn share(minutes: f32) -> f32 {
    ((minutes - RANGE.0) / (RANGE.1 - RANGE.0)).clamp(0.0, 1.0)
}

/// « 1 h 40 », « 45 min ».
fn duration(minutes: i64) -> String {
    match minutes / 60 {
        0 => t!("mueDiscover:minutes", count = minutes),
        hours => t!(
            "mueDiscover:hours",
            hours = hours,
            minutes = format!("{:02}", minutes % 60)
        ),
    }
}

/// La lumière d'une affiche de `length` minutes quand on en a `have` : elle s'allume comme la main passe. PUR.
fn lit(length: i64, have: f32) -> f32 {
    ((have - length as f32) / 5.0 + 1.0).clamp(0.0, 1.0)
}

pub fn evening_time(stage: &Stage) -> Vec<AnyElement> {
    let p = palette_of(FILMS[SAIL].skin);
    let have = stage.value(Motion::Glide, chosen);
    // La glissière va de cinq en cinq.
    let minutes = (have / 5.0).round() as i64 * 5;
    let all = minutes as f32 >= RANGE.1;
    let ground = stage
        .place(0.0, 0.0, 640.0, 360.0)
        .rounded(stage.s(stage.corner()))
        .bg(p.surface_0);
    let mut out: Vec<AnyElement> = vec![ground.into_any_element()];
    let (x, y, w, h) = PANEL;
    let panel = stage.place(x, y, w, h).rounded(stage.s(14.0)).bg(p.surface_1);
    out.push(panel.into_any_element());
    let big = headline(
        stage,
        (x + 20.0, y + 24.0, 146.0),
        40.0,
        p.text_primary,
        duration(minutes),
    );
    out.push(big.into_any_element());
    out.push(track(stage, &p, share(have)).into_any_element());
    let count = TITLES.iter().filter(|(length, _)| *length <= minutes).count();
    let (hour, minute) = ((START + minutes) / 60 % 24, (START + minutes) % 60);
    let time = t!("mueDiscover:hours", hours = hour, minutes = format!("{minute:02}"));
    let end = if all {
        t!("mueDiscover:timeWhole")
    } else {
        t!("mueDiscover:timeEnd", time = time)
    };
    let side = (478.0, 124.0);
    for (top, weight, color, text) in [
        (50.0, theme::WEIGHT_650, p.text_primary, end),
        (
            68.0,
            theme::WEIGHT_MEDIUM,
            p.text_tertiary,
            t!("mueDiscover:timeCount", count = count),
        ),
    ] {
        out.push(
            words(stage, (side.0, top, side.1), 11.5, weight, color, text)
                .text_right()
                .into_any_element(),
        );
    }
    for (rank, &(length, film)) in TITLES.iter().enumerate() {
        let (column, row) = ((rank % 6) as f32, (rank / 6) as f32);
        let (w, h) = (88.0, 130.0);
        let at = (24.0 + column * 100.8, 134.0 + row * 164.0, w, h);
        let light = lit(length, have);
        let card = picture(stage, film, at, 8.0, Framing::REST).opacity(0.2 + 0.8 * light);
        out.push(card.into_any_element());
        let ink = alpha(p.text_secondary, 0.4 + 0.6 * light);
        let label = words(
            stage,
            (at.0, at.1 + h + 6.0, w),
            10.0,
            theme::WEIGHT_SEMIBOLD,
            ink,
            duration(length),
        );
        out.push(label.into_any_element());
    }
    let knob = |step: usize| (TRACK.0 + TRACK.2 * share(chosen(step)) + 1.0, TRACK.1 + 3.0);
    // La main tient la poignée : elle va du même pas qu'elle.
    let hand = (TRACK.0 + TRACK.2 * share(have) + 1.0, TRACK.1 + 3.0);
    let holds = stage.step() >= 2;
    out.push(cursor(
        stage,
        |k| match k {
            0 => (330.0, 210.0),
            _ if holds => hand,
            k => knob(k),
        },
        |k| k == 2 || k == 4,
        |k| k > 0,
    ));
    out
}

fn track(stage: &Stage, p: &theme::Palette, at: f32) -> Div {
    let (x, y, w) = TRACK;
    let knob = 15.0;
    stage
        .place(x, y, w, 5.0)
        .rounded(stage.s(2.5))
        .bg(p.gauge_track)
        .child(stage.place(0.0, 0.0, w * at, 5.0).rounded(stage.s(2.5)).bg(p.accent))
        .child(
            stage
                .place(w * at - knob / 2.0, 2.5 - knob / 2.0, knob, knob)
                .rounded(stage.s(knob / 2.0))
                .bg(theme::hex(0xffffff))
                // En clair, le blanc sur la crème se perdrait.
                .border_1()
                .border_color(p.border_strong)
                .shadow(theme::box_shadow(theme::shadows().elev_1)),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_titles_run_from_short_to_long_and_each_film_comes_once() {
        assert!(TITLES.windows(2).all(|pair| pair[0].0 < pair[1].0));
        let mut films: Vec<usize> = TITLES.iter().map(|title| title.1).collect();
        films.sort_unstable();
        assert_eq!(films, (0..FILMS.len()).collect::<Vec<_>>());
    }

    #[test]
    fn a_title_that_fits_is_lit_and_one_that_does_not_is_out() {
        assert_eq!((lit(98, 98.0), lit(98, 90.0), lit(98, 200.0)), (1.0, 0.0, 1.0));
        assert_eq!((share(30.0), share(230.0), share(500.0)), (0.0, 1.0, 1.0));
    }
}
