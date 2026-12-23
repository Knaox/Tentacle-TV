//! LE LOGO de l'ouverture : les pièces du dessin de `brand/`, chacune en triangles, dans leur repère — construites une
//! fois, à la première image. Rien n'est retouché : tracés, couleurs et dégradés viennent de `score.rs`.
use super::figure::{Figure, Ink};
use super::outline::{self, Mesh};
use super::score;
use super::track::{Affine, Circle};

pub(super) struct Logo {
    pub back_arms: [Figure; 2],
    pub head: Vec<Figure>,
    pub frame: Figure,
    pub glass: Figure,
    pub eyes: [Vec<Figure>; 2],
    pub face: Vec<Figure>,
    pub ring: Figure,
    pub play: Figure,
    pub star: Figure,
    pub star_pink: Figure,
    pub hat: Vec<Figure>,
    pub front_arms: [Vec<Figure>; 2],
}

fn disc(circle: &Circle, color: u32) -> Figure {
    Figure {
        mesh: outline::fan((circle.x, circle.y), &outline::round(circle)),
        ink: Ink::Flat(color),
    }
}

fn flat(mesh: Mesh, color: u32) -> Figure {
    Figure {
        mesh,
        ink: Ink::Flat(color),
    }
}

impl Logo {
    pub(super) fn new() -> Self {
        let here = Affine::IDENTITY;
        let arm = |path: &str| Figure {
            mesh: outline::filled(path, here),
            ink: Ink::blend(&score::ARM_FILL),
        };
        let eye = |index: usize| {
            vec![
                disc(&score::EYE_WHITES[index], 0xFFFF_FFFF),
                disc(&score::EYE_PUPILS[index], score::INK),
                disc(&score::EYE_GLINTS[index], 0xFFFF_FFFF),
            ]
        };
        let front = |index: usize| {
            let mut pieces = vec![arm(score::FRONT_ARM_PATHS[index])];
            // Une forme par ventouse : elles ne se touchent pas.
            pieces.extend(score::SUCKERS[index].iter().map(|cup| disc(cup, score::SUCKER)));
            pieces
        };
        let ring = |radius: f32| {
            outline::round(&Circle {
                x: score::PLAY.0,
                y: score::PLAY.1,
                rx: radius,
                ry: radius,
            })
        };
        let star = |color: u32| flat(outline::filled(score::SPARKLE_PATH, here), color);
        Self {
            back_arms: score::BACK_ARM_PATHS.map(arm),
            head: vec![
                Figure {
                    mesh: outline::filled(score::HEAD_PATH, here),
                    ink: Ink::blend(&score::HEAD_FILL),
                },
                Figure {
                    mesh: outline::filled(score::SHINE_PATH, here),
                    ink: Ink::blend(&score::SHINE_FILL),
                },
            ],
            frame: Figure {
                mesh: outline::band(&outline::rounded(score::INNER), &outline::rounded(score::OUTER)),
                ink: Ink::blend(&score::LIVERY_FILL),
            },
            glass: Figure {
                mesh: outline::fan(score::TARGET, &outline::rounded(score::INNER)),
                ink: Ink::blend(&score::GLASS_FILL),
            },
            eyes: [eye(0), eye(1)],
            face: score::CHEEKS
                .iter()
                .map(|cheek| disc(cheek, score::CHEEK))
                .chain([flat(outline::stroked(score::SMILE_PATH, 3.2, here), score::INK)])
                .collect(),
            // Un cercle de rayon 26 autour du bouton, au trait de 2,5 (`RingSvg` du mobile).
            ring: Figure {
                mesh: outline::band(&ring(26.0 - 1.25), &ring(26.0 + 1.25)),
                ink: Ink::blend(&score::PLAY_FILL),
            },
            play: Figure {
                mesh: outline::plump(score::PLAY_PATH, 10.0),
                ink: Ink::blend(&score::PLAY_FILL),
            },
            star: star(0xFFFF_FFFF),
            star_pink: star(score::ACCENT_LIGHT),
            hat: hat(),
            front_arms: [front(0), front(1)],
        }
    }
}

/// Le chapeau, son ruban et son pavillon, écrits dans un repère à part.
fn hat() -> Vec<Figure> {
    let place = Affine::shift(score::HAT_AT.0, score::HAT_AT.1)
        .then(Affine::turn(score::HAT_TURN))
        .then(Affine::scale(score::HAT_SCALE, score::HAT_SCALE))
        .then(Affine::shift(-score::HAT_FROM.0, -score::HAT_FROM.1));
    let hole = |x: f32| {
        let (x, y) = place.apply((x, 39.0));
        let radius = 3.2 * score::HAT_SCALE;
        disc(
            &Circle {
                x,
                y,
                rx: radius,
                ry: radius,
            },
            score::SKULL_EYES,
        )
    };
    vec![
        Figure {
            mesh: outline::filled(score::HAT_PATH, place),
            ink: Ink::blend_in(&score::HAT_FILL, place),
        },
        Figure {
            mesh: outline::stroked(score::HAT_BAND_PATH, 6.0, place),
            ink: Ink::blend_in(&score::LIVERY_FILL, place),
        },
        flat(outline::filled(score::SKULL_PATH, place), score::SKULL),
        hole(115.0),
        hole(125.0),
    ]
}
