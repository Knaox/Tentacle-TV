//! La MATRICE du QR code d'une connexion rapide : le moteur l'encode une fois,
//! chaque plateforme ne fait que dessiner des carrés noirs sur un fond blanc
//! (un seul encodeur, pas un par écran — `CONCEPTION.md` § 4.9).
//!
//! L'encodeur est `qrcodegen` (Project Nayuki, MIT, aucune dépendance) : la
//! référence publique de la norme, en Rust pur, wasm compris. Correction
//! d'erreur MOYENNE (15 %) : le lien d'une connexion rapide (~110 signes) tient
//! en 41 à 45 modules, lisible à trois mètres sur une TV dès 360 px.
//!
//! ⚠️ Les noms de ce fichier traversent la porte : ils ne se renomment pas.

use qrcodegen::{QrCode, QrCodeEcc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Marge blanche (en modules) que la norme exige autour de la matrice : l'écran
/// la DESSINE, elle n'est pas dans `rows`.
pub const RAPID_QR_QUIET_ZONE: u16 = 4;

/// Un QR code prêt à dessiner, noir sur blanc quel que soit le thème.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RapidQr {
    /// Modules de côté (21 à 177), marge non comprise.
    pub size: u16,
    /// Les lignes, de haut en bas ; chacune a `size` signes, `1` = module noir,
    /// `0` = blanc. Autour, une marge blanche de `RAPID_QR_QUIET_ZONE` modules.
    pub rows: Vec<String>,
    /// La marge blanche à dessiner autour, en modules (`RAPID_QR_QUIET_ZONE`).
    #[serde(default = "quiet_zone")]
    pub quiet_zone: u16,
}

fn quiet_zone() -> u16 {
    RAPID_QR_QUIET_ZONE
}

impl RapidQr {
    /// Le module (colonne `x`, ligne `y`) est-il noir ? Hors de la matrice : blanc.
    pub fn dark(&self, x: usize, y: usize) -> bool {
        self.rows
            .get(y)
            .and_then(|row| row.as_bytes().get(x))
            .is_some_and(|module| *module == b'1')
    }
}

/// Encode un texte (le lien d'une connexion rapide). `None` : trop long pour un
/// QR code — l'écran montre alors le code seul, toujours suffisant.
pub fn encode(text: &str) -> Option<RapidQr> {
    let code = QrCode::encode_text(text, QrCodeEcc::Medium).ok()?;
    let size = code.size();
    let rows = (0..size)
        .map(|y| {
            (0..size)
                .map(|x| if code.get_module(x, y) { '1' } else { '0' })
                .collect()
        })
        .collect();
    Some(RapidQr {
        size: u16::try_from(size).ok()?,
        rows,
        quiet_zone: RAPID_QR_QUIET_ZONE,
    })
}
