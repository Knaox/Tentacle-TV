//! Les PIXELS d'une image, réduits à un carré — pour une TEINTE (`useArtworkTint` d'Octave : la
//! pochette dessinée sur un canevas de 24 × 24, étirée). Depuis les octets que le cache garde (une
//! image déjà montrée ne se retélécharge pas), sinon le réseau ; décodée hors du fil de l'interface.
//! Demandée par `octave` (16/11) : aucune requête HTTP dans une zone.
//!
//! ```ignore
//! let task = images::pixels(&artwork_url, 24, cx);
//! cx.spawn(async move |me, cx| if let Some(rgba) = task.await { … }).detach();
//! ```
use gpui::{App, Task};
use image::imageops::FilterType;

use super::slots::Ticket;

/// RGBA droits, `side` × `side` (4 × side² octets) ; `None` si l'image ne se lit pas. Un marqueur
/// de décodage (`#gpui-decode=…`) dans l'adresse est ignoré : ce sont les octets de l'image même.
pub fn pixels(uri: &str, side: u32, cx: &App) -> Task<Option<Vec<u8>>> {
    let loader = super::pipeline(cx).read(cx).loader.clone();
    let url = super::loader::split_decode_cap(uri).0.to_owned();
    cx.background_executor().spawn(async move {
        let bytes = loader.bytes(url).await.ok()?;
        smol::unblock(move || squeeze(&bytes, side)).await
    })
}

/// `pixels` pour un LOT (`theme::extract::stream`) : après ce qui est à l'écran, et sans prendre dans
/// le cache la place des images qu'on regarde.
pub(crate) fn pixels_aside(uri: &str, side: u32, cx: &App) -> Task<Option<Vec<u8>>> {
    let loader = super::pipeline(cx).read(cx).loader.clone();
    let url = super::loader::split_decode_cap(uri).0.to_owned();
    cx.background_executor().spawn(async move {
        let bytes = loader.bytes_aside(url).await.ok()?;
        smol::unblock(move || squeeze(&bytes, side)).await
    })
}

/// Lit une PLANCHE de vignettes pour le ruban de son titre, sans la montrer ni la garder. Rend vrai
/// si elle s'est lue.
pub(crate) fn sheet_aside(uri: &str, cx: &App) -> Task<bool> {
    let loader = super::pipeline(cx).read(cx).loader.clone();
    let url = uri.to_owned();
    cx.background_executor().spawn(async move {
        let Ok(bytes) = loader.bytes_aside(url.clone()).await else {
            return false;
        };
        smol::unblock(move || match image::load_from_memory(&bytes) {
            Ok(sheet) => {
                crate::ribbon::harvest(&url, &sheet.into_rgba8(), None);
                true
            }
            Err(_) => false,
        })
        .await
    })
}

impl super::loader::Loader {
    /// Les octets d'une image qu'on ne montre pas : le cache s'il les a, sinon le réseau, après
    /// l'écran — et ils ne restent pas.
    pub(super) async fn bytes_aside(&self, url: String) -> anyhow::Result<std::sync::Arc<[u8]>> {
        if super::local::path(&url).is_some() || self.encoded.lock().unwrap().get(&url).is_some() {
            return self.bytes_for(url, &Ticket::new(false)).await;
        }
        let gate = self.gates.of(&url);
        let _alone = gate.lock().await;
        let cached = self.encoded.lock().unwrap().get(&url);
        if let Some(bytes) = cached {
            return Ok(bytes);
        }
        let _slot = self.slots.acquire(&Ticket::new(false)).await;
        let bytes: std::sync::Arc<[u8]> = self.fetch(url.clone()).await?.into();
        // … sauf si l'écran la demande au même moment : il les lira là.
        if super::gates::awaited(&gate) {
            self.encoded.lock().unwrap().insert(url, bytes.clone());
        }
        Ok(bytes)
    }
}

/// Décode puis étire l'image à `side` × `side` (le `drawImage(img, 0, 0, 24, 24)` du canevas).
fn squeeze(bytes: &[u8], side: u32) -> Option<Vec<u8>> {
    let side = side.max(1);
    let image = image::load_from_memory(bytes).ok()?;
    Some(
        image
            .resize_exact(side, side, FilterType::Triangle)
            .into_rgba8()
            .into_raw(),
    )
}

#[cfg(test)]
mod tests {
    use super::squeeze;
    use image::{ImageFormat, Rgba, RgbaImage};

    #[test]
    fn une_pochette_unie_garde_sa_teinte_sur_24_par_24() {
        let image = RgbaImage::from_pixel(40, 30, Rgba([200, 40, 90, 255]));
        let mut png = std::io::Cursor::new(Vec::new());
        image.write_to(&mut png, ImageFormat::Png).unwrap();
        let rgba = squeeze(png.get_ref(), 24).expect("lue");
        assert_eq!(rgba.len(), 24 * 24 * 4);
        assert_eq!(&rgba[..4], &[200, 40, 90, 255]);
        assert!(squeeze(b"pas une image", 24).is_none());
    }
}
