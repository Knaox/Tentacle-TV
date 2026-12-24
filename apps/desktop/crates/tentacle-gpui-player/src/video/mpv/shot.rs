//! Bancs : l'image que mpv REND, relue en mémoire (`screenshot-raw`) — pour comparer ce que montre
//! le décodage matériel à ce que décode le logiciel au même instant (une image perdue se compte ;
//! une image FAUSSE ne se voit que là). Synchrone : l'app ne la demande que d'un autre fil, au moment de
//! quitter le film (`frame_aside`) — c'est cette image qui se replie dans la page.
//!
//! `video` : l'image de la vidéo à sa définition, rendue par la sortie (`gpu-next` relit la trame
//! du décodeur par le même chemin que l'écran), sans sous-titres ni habillage.

use std::ffi::{CString, c_char};

use super::core::MpvCore;
use super::ffi;

/// Une image en mémoire, 4 octets par pixel (B, G, R, rien), `stride` octets par ligne.
pub struct Shot {
    pub width: usize,
    pub height: usize,
    pub stride: usize,
    pub data: Vec<u8>,
}

impl Shot {
    /// L'écart à une autre image de même taille : (écart moyen par composante, sur 255 ; part des
    /// pixels dont une composante s'écarte de plus de `tolerance`). `None` si les tailles diffèrent.
    pub fn distance(&self, other: &Shot, tolerance: u8) -> Option<(f64, f64)> {
        if (self.width, self.height) != (other.width, other.height) || self.width == 0 {
            return None;
        }
        let (mut total, mut wrong) = (0_u64, 0_u64);
        for y in 0..self.height {
            let (a, b) = (&self.data[y * self.stride..], &other.data[y * other.stride..]);
            for x in 0..self.width {
                let worst = (0..3).map(|c| a[x * 4 + c].abs_diff(b[x * 4 + c])).max().unwrap_or(0);
                total += (0..3)
                    .map(|c| u64::from(a[x * 4 + c].abs_diff(b[x * 4 + c])))
                    .sum::<u64>();
                wrong += u64::from(worst > tolerance);
            }
        }
        let pixels = (self.width * self.height) as f64;
        Some((total as f64 / (pixels * 3.0), wrong as f64 / pixels))
    }
}

/// `screenshot-raw <what>` (`video`, `window`, `subtitles`). `None` : libmpv sans ces fonctions,
/// aucune image à l'écran, ou refus de mpv.
pub fn screenshot_raw(core: &MpvCore, what: &str) -> Option<Shot> {
    shoot(core.handle(), what)
}

fn shoot(handle: *mut ffi::mpv_handle, what: &str) -> Option<Shot> {
    let api = ffi::api().ok()?;
    let (command_node, free_node_contents) = (api.command_node?, api.free_node_contents?);
    let words: Vec<CString> = ["screenshot-raw", what, "bgr0"]
        .iter()
        .filter_map(|word| CString::new(*word).ok())
        .collect();
    let mut values: Vec<ffi::mpv_node> = words
        .iter()
        .map(|word| ffi::mpv_node {
            u: ffi::mpv_node_u {
                string: word.as_ptr() as *mut c_char,
            },
            format: ffi::MPV_FORMAT_STRING,
        })
        .collect();
    let mut list = ffi::mpv_node_list {
        num: values.len() as i32,
        values: values.as_mut_ptr(),
        keys: std::ptr::null_mut(),
    };
    let mut args = ffi::mpv_node {
        u: ffi::mpv_node_u { list: &mut list },
        format: ffi::MPV_FORMAT_NODE_ARRAY,
    };
    let mut result = ffi::mpv_node {
        u: ffi::mpv_node_u { int64: 0 },
        format: ffi::MPV_FORMAT_NONE,
    };
    // SAFETY : signatures de `client.h` ; `args` (et ses chaînes) vit pendant l'appel, mpv ne le
    // modifie pas ; `result` est rempli par mpv et rendu par `mpv_free_node_contents`.
    unsafe {
        if command_node(handle, &mut args, &mut result) < 0 {
            return None;
        }
        let shot = read(&result);
        free_node_contents(&mut result);
        shot
    }
}

/// La carte rendue par `screenshot-raw` : `w`, `h`, `stride`, `format`, `data`.
///
/// # Safety
/// `node` est un `mpv_node` valide, encore tenu par mpv.
unsafe fn read(node: &ffi::mpv_node) -> Option<Shot> {
    if node.format != ffi::MPV_FORMAT_NODE_MAP {
        return None;
    }
    let (mut width, mut height, mut stride, mut data) = (0, 0, 0, None);
    // SAFETY : une carte de mpv — `num` clés et `num` valeurs.
    unsafe {
        let list = &*node.u.list;
        for i in 0..list.num.max(0) as usize {
            let key = std::ffi::CStr::from_ptr(*list.keys.add(i)).to_bytes();
            let value = &*list.values.add(i);
            match (key, value.format) {
                (b"w", ffi::MPV_FORMAT_INT64) => width = value.u.int64.max(0) as usize,
                (b"h", ffi::MPV_FORMAT_INT64) => height = value.u.int64.max(0) as usize,
                (b"stride", ffi::MPV_FORMAT_INT64) => stride = value.u.int64.max(0) as usize,
                (b"data", ffi::MPV_FORMAT_BYTE_ARRAY) => {
                    let bytes = &*(value.u.ba as *const ffi::mpv_byte_array);
                    data = Some(std::slice::from_raw_parts(bytes.data as *const u8, bytes.size).to_vec());
                }
                _ => {}
            }
        }
    }
    let data = data?;
    (width > 0 && stride >= width * 4 && data.len() >= stride * height).then_some(Shot {
        width,
        height,
        stride,
        data,
    })
}

impl Shot {
    /// L'image au plus large de `most` pixels, opaque, sans bourrage : prête à devenir une texture. Réduite d'un facteur
    /// entier, à la moyenne : elle ne se voit que le temps d'un mouvement.
    pub fn small(&self, most: usize) -> (u32, u32, Vec<u8>) {
        let step = self.width.div_ceil(most.max(1)).max(1);
        let (width, height) = (self.width / step, self.height / step);
        let mut pixels = Vec::with_capacity(width * height * 4);
        let count = (step * step) as u32;
        for y in 0..height {
            for x in 0..width {
                let mut sums = [0_u32; 3];
                for row in 0..step {
                    let line = (y * step + row) * self.stride + x * step * 4;
                    for pixel in self.data[line..line + step * 4].as_chunks::<4>().0 {
                        for (sum, part) in sums.iter_mut().zip(pixel) {
                            *sum += u32::from(*part);
                        }
                    }
                }
                pixels.extend(sums.map(|sum| (sum / count) as u8));
                pixels.push(255);
            }
        }
        (width as u32, height as u32, pixels)
    }
}

impl crate::video::Player {
    /// L'image à l'écran, à demander d'un AUTRE fil : mpv la rend en quelques dizaines de millisecondes.
    pub fn frame_aside(&self) -> Option<impl FnOnce() -> Option<Shot> + Send + use<>> {
        let core = self.inner.core.as_ref()?.aside();
        Some(move || core.run(|handle| shoot(handle, "video")))
    }

    /// Bancs : l'image que mpv rend à cet instant (`video` : la vidéo seule, à sa définition).
    pub fn mpv_screenshot(&self, what: &str) -> Option<Shot> {
        self.inner.core.as_ref().and_then(|core| screenshot_raw(core, what))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_big_frame_is_averaged_down_and_opaque() {
        let mut shot = flat(100);
        shot.data[0] = 200;
        let (width, height, pixels) = shot.small(2);
        assert_eq!((width, height, pixels.len()), (2, 1, 8));
        assert_eq!(pixels[..4], [125, 100, 100, 255]);
        assert_eq!(shot.small(4).0, 4);
    }

    fn flat(value: u8) -> Shot {
        Shot {
            width: 4,
            height: 2,
            stride: 16,
            data: vec![value; 32],
        }
    }

    #[test]
    fn the_distance_counts_how_far_and_how_many() {
        let (clean, mut broken) = (flat(100), flat(100));
        assert_eq!(clean.distance(&flat(100), 16), Some((0.0, 0.0)));
        // Deux pixels sur huit, une composante chacun, 90 d'écart.
        broken.data[0] = 190;
        broken.data[20] = 10;
        let (mean, wrong) = clean.distance(&broken, 16).expect("même taille");
        assert!((mean - 180.0 / 24.0).abs() < 1e-9);
        assert!((wrong - 0.25).abs() < 1e-9);
        // Une autre taille ne se compare pas.
        let other = Shot { width: 2, ..flat(0) };
        assert_eq!(clean.distance(&other, 16), None);
    }
}
