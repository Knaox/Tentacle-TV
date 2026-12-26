//! 1.60 › « L'app prend les couleurs de votre film » : l'accueil, sa scène et ses reprises. Le pointeur en choisit
//! une autre : l'image, le titre, les boutons et la page changent de lumière ensemble.
use gpui::{AnyElement, Div, IntoElement, ParentElement, Styled, div};
use tentacle_gpui_kit::icons::logo;
use tentacle_gpui_kit::theme::{Scope, SkinPalettes};
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::art::{CLEARING, FILMS, Framing, LIGHTHOUSE, VOLCANO, WHALE, picture, picture_cut, ribbon};
use super::faux::{WHITE, alpha, cursor, gesture, headline, line, pill, round, veil, words};
use super::stage::{Motion, Stage, palette_of};

/// Au repos ; le pointeur va au volcan ; le volcan ; il va à la baleine ; la baleine.
pub static STEPS: &[u32] = &[1300, 700, 1900, 700, 2600];

const STRIP: [usize; 4] = [CLEARING, VOLCANO, WHALE, LIGHTHOUSE];
const SEEN: [f32; 4] = [0.34, 0.62, 0.48, 0.2];
const LEFT: f32 = 158.0;
const THUMB: (f32, f32) = (106.0, 60.0);
const STRIDE: f32 = 116.0;
const ROW: f32 = 258.0;

/// La reprise choisie à ce pas.
fn chosen(step: usize) -> usize {
    match step {
        0 | 1 => 0,
        2 | 3 => 1,
        _ => 2,
    }
}

fn name(rank: usize) -> String {
    match rank {
        0 => t!("mueSettings:news.scene.fireflies"),
        1 => t!("mueSettings:news.scene.volcano"),
        _ => t!("mueSettings:news.scene.wave"),
    }
}

pub fn film_colors(stage: &Stage) -> Vec<AnyElement> {
    let skin = stage.skin(|k| FILMS[STRIP[chosen(k)]].skin);
    let step = stage.step();
    let (now, before) = (chosen(step), chosen(step.saturating_sub(1)));
    let turn = stage.arrive(step, 0.0, Motion::Tween);
    let light = theme::reads_light();
    // La scène d'un film est sombre dans les deux thèmes ; la page, dessous, suit l'app.
    let (page, dark) = (palette_of(skin), skin.stage().dark());
    let shade = |a: f32| alpha(dark.surface_0, a);
    let (round_px, corner) = (stage.s(stage.corner()), stage.corner());
    // En clair, l'image finit avant le bas : la page paraît dessous, par un long passage.
    let (low, foot) = if light { (350.0, 0.0) } else { (360.0, corner) };
    let (full, radii) = ((0.0, 0.0, 640.0, low), [corner, corner, foot, foot]);
    // Le sujet se pousse à droite, hors du titre.
    let grown = Framing {
        zoom: 1.16 + 0.05 * (1.0 - turn),
        drift: -0.1,
    };
    let ground = stage.place(0.0, 0.0, 640.0, 360.0).rounded(round_px).bg(page.surface_0);
    let mut out: Vec<AnyElement> = vec![ground.into_any_element()];
    if now != before {
        let rest = Framing { zoom: 1.16, ..grown };
        out.push(picture_cut(stage, STRIP[before], full, radii, rest).into_any_element());
    }
    let arriving = if now == before { 1.0 } else { turn };
    out.push(
        picture_cut(stage, STRIP[now], full, radii, grown)
            .opacity(arriving)
            .into_any_element(),
    );
    out.push(
        stage
            .place(0.0, 0.0, 480.0, low)
            .rounded_tl(round_px)
            .rounded_bl(stage.s(foot))
            .bg(veil(90.0, shade(0.88), shade(0.0)))
            .into_any_element(),
    );
    out.push(
        stage
            .place(0.0, 170.0, 640.0, low - 170.0)
            .rounded_b(stage.s(foot))
            .bg(veil(0.0, shade(0.94), shade(0.0)))
            .into_any_element(),
    );
    if light {
        let shore = veil(0.0, page.surface_0, alpha(page.surface_0, 0.0));
        out.push(stage.place(0.0, 312.0, 640.0, 39.0).bg(shore).into_any_element());
    }
    let ink = dark.text_primary;
    // Le titre qui part s'efface avant que l'autre ne monte.
    let (gone, come) = (1.0 - (turn * 2.0).min(1.0), ((turn - 0.35) / 0.65).clamp(0.0, 1.0));
    if now != before {
        out.push(
            headline(stage, (LEFT, 96.0, 460.0), 66.0, ink, name(before))
                .opacity(gone)
                .into_any_element(),
        );
    }
    let (shown, lift) = if now == before {
        (1.0, 0.0)
    } else {
        (come, 10.0 * (1.0 - come))
    };
    out.push(
        headline(stage, (LEFT, 96.0 + lift, 460.0), 66.0, ink, name(now))
            .opacity(shown)
            .into_any_element(),
    );
    let left = t!(
        "mueDiscover:timeLeft",
        time = t!("mueDiscover:minutes", count = [48, 36, 52][now])
    );
    out.push(words(stage, (LEFT, 170.0, 220.0), 12.0, theme::WEIGHT_650, dark.accent, left).into_any_element());
    out.push(line(stage, LEFT + 92.0, 175.0, 120.0, alpha(ink, 0.34)).into_any_element());
    let label = t!("common:resume");
    out.push(
        pill(
            stage,
            (LEFT, 200.0, 34.0),
            Some(Icon::PlayFill),
            label,
            gesture(skin),
            theme::hex(WHITE),
        )
        .into_any_element(),
    );
    for (rank, glyph) in [Icon::BookmarkSimple, Icon::Heart, Icon::CheckCircle]
        .into_iter()
        .enumerate()
    {
        let x = LEFT + 142.0 + rank as f32 * 42.0;
        out.push(round(stage, x, 200.0, 34.0, glyph, alpha(ink, 0.16), ink).into_any_element());
    }
    for (rank, &film) in STRIP.iter().enumerate() {
        let picked = stage.fade(|k| chosen(k) == rank);
        out.push(thumb(stage, rank, film, picked).into_any_element());
    }
    out.push(column(stage).into_any_element());
    let aim = |rank: usize| (LEFT + rank as f32 * STRIDE + 60.0, ROW + 34.0);
    out.push(cursor(
        stage,
        |k| match k {
            0 => (LEFT + 330.0, 150.0),
            1 | 2 => aim(1),
            _ => aim(2),
        },
        |k| k == 2 || k == 4,
        |k| k > 0 && k < 5,
    ));
    out
}

/// Une reprise : son image, son ruban ; choisie, elle est cerclée de sa couleur vive.
fn thumb(stage: &Stage, rank: usize, film: usize, picked: f32) -> Div {
    let x = LEFT + rank as f32 * STRIDE;
    let (w, h) = THUMB;
    let key = FILMS[film].skin.dark().accent;
    stage
        .place(0.0, 0.0, 640.0, 360.0)
        .child(
            stage
                .place(x - 3.0, ROW - 3.0, w + 6.0, h + 6.0)
                .rounded(stage.s(11.0))
                .border(stage.s(2.0))
                .border_color(alpha(key, picked)),
        )
        .child(picture(stage, film, (x, ROW, w, h), 8.0, Framing::REST))
        .child(ribbon(stage, film, (x, ROW + h + 8.0, w, 3.5), SEEN[rank]))
}

/// La colonne garde le thème de l'utilisateur, quel que soit le film.
fn column(stage: &Stage) -> Div {
    let p = theme::in_scope(Scope::Frame, theme::palette);
    let light = theme::reads_light();
    let row = |rank: usize, glyph: Icon, width: f32| {
        let on = rank == 0;
        let ink = if on { theme::hex(WHITE) } else { p.text_secondary };
        let y = 74.0 + rank as f32 * 27.0;
        div()
            .child(stage.place(10.0, y, 112.0, 23.0).rounded(stage.s(8.0)).bg(if on {
                theme::in_scope(Scope::Frame, || {
                    let (from, to) = theme::action().straight();
                    veil(90.0, from, alpha(to, 0.6))
                })
            } else {
                alpha(p.surface_0, 0.0).into()
            }))
            .child(
                stage
                    .place(18.0, y + 5.5, 12.0, 12.0)
                    .child(icon(glyph, stage.s(12.0), ink)),
            )
            .child(line(
                stage,
                38.0,
                y + 8.5,
                width,
                alpha(ink, if on { 0.9 } else { 0.42 }),
            ))
    };
    let lights = [0xff5f57, 0xfebc2e, 0x28c840]
        .into_iter()
        .enumerate()
        .map(|(rank, color)| {
            stage
                .place(12.0 + rank as f32 * 11.0, 11.0, 7.0, 7.0)
                .rounded(stage.s(4.0))
                .bg(theme::hex(color))
        });
    stage
        .place(12.0, 12.0, 132.0, 336.0)
        .rounded(stage.s(16.0))
        .bg(alpha(
            if light { p.surface_dropdown } else { p.surface_1 },
            if light { 0.9 } else { 0.8 },
        ))
        .border_1()
        .border_color(p.border_subtle)
        .children(lights)
        .child(stage.place(13.0, 32.0, 24.0, 24.0).child(logo(stage.s(24.0))))
        .child(words(
            stage,
            (43.0, 35.0, 86.0),
            13.5,
            theme::WEIGHT_BOLD,
            p.text_primary,
            "Tentacle",
        ))
        .child(row(0, Icon::HouseFill, 40.0))
        .child(row(1, Icon::Sparkle, 50.0))
        .child(row(2, Icon::BookmarkSimple, 44.0))
        .child(row(3, Icon::Heart, 56.0))
        .child(row(4, Icon::FilmSlate, 36.0))
        .child(row(5, Icon::Television, 42.0))
}
