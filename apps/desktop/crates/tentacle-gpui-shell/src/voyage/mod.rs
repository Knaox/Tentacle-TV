//! LE VOYAGE d'une page à l'autre : rien n'apparaît, rien ne disparaît. La carte cliquée grandit jusqu'à devenir la
//! page ; « Lire » ouvre son image à toute la fenêtre, où le film prend le relais ; au retour, l'image se replie dans la
//! page, ou dans sa carte, à sa place dans la rangée.
//!
//! Une page y a l'un de trois RÔLES (`Role`), et une place : sa carte, sa scène, ou la fenêtre. Un CADRE va de la place
//! de l'une à celle de l'autre ; chaque page se montre d'après lui :
//! - **les cartes**, par une caméra qui s'approche de la carte autant que le cadre grandit : ses voisines s'écartent et
//!   sortent de la fenêtre (`geometry::around`) ;
//! - **la page** d'un titre, DANS le cadre : sa scène le couvre (`geometry::inside`) ;
//! - **le film**, telle quelle : il a toute la fenêtre.
//!
//! Entre les cartes et la page se peint le cadre lui-même : son ombre, la grande image, ses coins.
//!
//! Ce qui le rend léger : les pages ne sont jamais redessinées, leurs vues en cache se rejouent à une autre échelle et à
//! une autre opacité (`kit::motion::plane`). Une image ne coûte que cette copie.
//!
//! Ce qui le rend réactif : le cadre part à l'image du clic, que la page d'arrivée soit prête ou non. Prête (la porte
//! d'arrivée, `navigate.rs`), elle paraît où qu'en soit le cadre. Elle prend les clics dès sa première image, à sa place
//! finale. Un retour en plein vol retourne tout : cadre et fondus repartent d'où ils sont, avec leur vitesse.
mod fade;
mod geometry;
mod layers;
mod log;
mod moving;
mod root;
mod sail;
mod state;

pub(crate) use layers::Pages;
pub(crate) use log::Log;
pub(crate) use sail::Origins;
pub(crate) use state::Voyage;

use tentacle_gpui_kit::arrival::{Picture, Strip};

use fade::Fader;
use geometry::Frame;

/// Ce qu'une page est dans un voyage. L'ordre est celui où elles se voient, du dessous au dessus.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Role {
    Cards,
    Title,
    Film,
}

/// Une page du voyage : son rôle, sa place (sa carte, sa scène, la fenêtre), ce qu'on en voit.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Layer {
    pub role: Role,
    pub place: Frame,
    pub fade: Fader,
}

impl Layer {
    pub fn new(role: Role, place: Frame, opacity: f32) -> Self {
        Self {
            role,
            place,
            fade: Fader::at(opacity),
        }
    }
}

/// Une navigation, telle que la racine la voit.
pub(crate) struct Leg<'a> {
    pub from: &'a str,
    pub to: &'a str,
    /// La visite quittée, la visite où l'on arrive.
    pub visits: (u64, u64),
    /// Les visites encore dans l'historique.
    pub alive: Vec<u64>,
    /// La grande image de la page quittée.
    pub left: Option<Picture>,
    /// Le ruban de son titre.
    pub strip: Option<Strip>,
}
