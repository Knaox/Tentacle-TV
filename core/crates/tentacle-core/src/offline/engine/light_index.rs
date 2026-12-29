//! L'INDEX D'UN FICHIER ALLÉGÉ : ce que ses boîtes MP4 disent de lui, et les deux retouches qui en font un fichier
//! lisible. Trois défauts mesurés, tous payés :
//!
//! 1. un fichier arrive parfois SANS `moov` : le transcodage progressif de Jellyfin écrit son index en dernier, et la
//!    réponse s'est achevée avant. Rien sur l'appareil ne le répare : il se reprend, et il faut le savoir avant de tenter
//!    un remux qui échouerait trois fois ;
//! 2. en copiant du HEVC, ffmpeg nomme son entrée `hev1`. AVFoundation ne l'ouvre que sous `hvc1` : la piste existe, le
//!    son sort, l'image reste NOIRE, sans la moindre erreur. Quand le `hvcC` porte déjà les jeux de paramètres, renommer
//!    ces quatre octets suffit (c'est `ffmpeg -tag:v hvc1`) ;
//! 3. un remux vers un `.mp4` ABANDONNE EN SILENCE une piste audio que le conteneur refuse : le fichier passe pour
//!    valide, et il est muet. Compter les pistes des deux côtés suffit à s'en apercevoir.
//!
//! Quelques lectures d'en-têtes, jamais le fichier entier : un titre pèse des centaines de mégaoctets.

use super::end::FinalizeVerdict;
use super::files::FileStore;
use crate::offline::direct::fmp4::{BoxSpan, boxes, child};

/// Un index reste petit ; au-delà, on ne cherche pas à comprendre.
const MAX_MOOV_BYTES: u64 = 64 << 20;
/// L'en-tête et les champs fixes d'une entrée d'échantillon visuelle : ses boîtes viennent après.
const VISUAL_ENTRY_BYTES: usize = 78;

/// Ce que son index permet d'en faire.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightIndex {
    /// Aucun : le fichier est amputé, rien ici ne le sauvera.
    Missing,
    /// Des échantillons rangés par morceaux (`mvex`) : à remuxer.
    Fragmented,
    /// Il se lit tel quel. Le récrire recopierait 500 Mo pour rien, et demanderait le double de place.
    Whole,
}

/// Le `moov` d'un fichier, et sa place dans lui.
struct Moov {
    at: u64,
    bytes: Vec<u8>,
}

impl Moov {
    fn all(&self) -> BoxSpan {
        BoxSpan {
            kind: *b"moov",
            start: 0,
            end: self.bytes.len(),
        }
    }

    fn tracks(&self) -> impl Iterator<Item = BoxSpan> {
        boxes(&self.bytes, 0, self.bytes.len())
            .into_iter()
            .filter(|found| &found.kind == b"trak")
    }

    fn audio_tracks(&self) -> usize {
        let sounds = |track: &BoxSpan| {
            let media = child(&self.bytes, track, b"mdia")?;
            let handler = child(&self.bytes, &media, b"hdlr")?;
            // Version et drapeaux (4), `pre_defined` (4), puis le genre de la piste.
            Some(self.bytes.get(handler.start + 8..handler.start + 12)? == b"soun")
        };
        self.tracks().filter(|track| sounds(track) == Some(true)).count()
    }

    /// Où se lit le genre de chaque entrée `hev1` qui peut devenir `hvc1`, dans le fichier.
    fn renamable_hevc(&self) -> Vec<u64> {
        let entries = |track: &BoxSpan| {
            let media = child(&self.bytes, track, b"mdia")?;
            let information = child(&self.bytes, &media, b"minf")?;
            let table = child(&self.bytes, &information, b"stbl")?;
            let samples = child(&self.bytes, &table, b"stsd")?;
            // Version et drapeaux (4), puis le nombre d'entrées (4).
            Some(boxes(&self.bytes, samples.start + 8, samples.end))
        };
        let renamable = |entry: &BoxSpan| &entry.kind == b"hev1" && self.has_parameter_sets(entry);
        let entries = self.tracks().filter_map(|track| entries(&track)).flatten();
        // Le genre d'une boîte précède son contenu de quatre octets (ses tailles tiennent toujours sur 32 bits ici).
        entries
            .filter(renamable)
            .map(|entry| self.at + entry.start as u64 - 4)
            .collect()
    }

    /// Le `hvcC` de cette entrée porte-t-il VPS, SPS et PPS ? `hvc1` les exige hors des échantillons.
    fn has_parameter_sets(&self, entry: &BoxSpan) -> bool {
        let inside = BoxSpan {
            start: entry.start + VISUAL_ENTRY_BYTES,
            ..*entry
        };
        let kinds = || {
            let config = child(&self.bytes, &inside, b"hvcC")?;
            let data = &self.bytes[config.start..config.end];
            let short = |at: usize| Some(usize::from(u16::from_be_bytes([*data.get(at)?, *data.get(at + 1)?])));
            // `numOfArrays` clôt l'en-tête fixe.
            let (mut at, mut kinds) = (23, Vec::new());
            for _ in 0..*data.get(22)? {
                kinds.push(data.get(at)? & 0x3F);
                let units = short(at + 1)?;
                at += 3;
                for _ in 0..units {
                    at += 2 + short(at)?;
                }
            }
            Some(kinds)
        };
        // 32 : VPS, 33 : SPS, 34 : PPS.
        kinds().is_some_and(|kinds| [32, 33, 34].iter().all(|wanted| kinds.contains(wanted)))
    }
}

/// Le `moov`, trouvé par les seuls en-têtes des boîtes de premier niveau.
fn moov_of(files: &dyn FileStore, target: &str) -> Option<Moov> {
    let size = u64::try_from(files.size(target)?).ok()?;
    let mut at: u64 = 0;
    while at + 8 <= size {
        let header = files.read_at(target, at, 16).ok()?;
        let narrow = u32::from_be_bytes(header.get(..4)?.try_into().ok()?);
        let (skipped, whole) = match narrow {
            1 => (16, u64::from_be_bytes(header.get(8..16)?.try_into().ok()?)),
            0 => (8, size - at),
            narrow => (8, u64::from(narrow)),
        };
        // Une boîte qui déborde : le fichier est coupé là.
        let next = at.checked_add(whole).filter(|next| *next <= size && whole >= skipped)?;
        if header.get(4..8)? == b"moov" {
            let length = whole - skipped;
            if length == 0 || length > MAX_MOOV_BYTES {
                return None;
            }
            let bytes = files
                .read_at(target, at + skipped, usize::try_from(length).ok()?)
                .ok()?;
            return (bytes.len() as u64 == length).then_some(Moov {
                at: at + skipped,
                bytes,
            });
        }
        at = next;
    }
    None
}

pub fn read(files: &dyn FileStore, target: &str) -> LightIndex {
    match moov_of(files, target) {
        None => LightIndex::Missing,
        Some(moov) if child(&moov.bytes, &moov.all(), b"mvex").is_some() => LightIndex::Fragmented,
        Some(_) => LightIndex::Whole,
    }
}

/// `hev1` devient `hvc1` là où il le peut ; vrai si le fichier a changé.
pub fn promote_hevc(files: &dyn FileStore, target: &str) -> bool {
    let places = moov_of(files, target)
        .map(|moov| moov.renamable_hevc())
        .unwrap_or_default();
    !places.is_empty() && places.iter().all(|at| files.write_at(target, *at, b"hvc1").is_ok())
}

/// Où la plateforme écrit le fichier remuxé, à côté de l'original.
pub fn remuxed_path(target: &str) -> String {
    format!("{target}.finalizing")
}

/// Le remux est écrit : il se juge, puis prend la place de l'original, d'un seul geste. Refusé, il s'en va et l'original
/// reste intact.
pub fn adopt_remuxed(files: &dyn FileStore, target: &str) -> FinalizeVerdict {
    let remuxed = remuxed_path(target);
    let refuse = |verdict| {
        let _ = files.remove(&remuxed);
        verdict
    };
    let (Some(before), Some(after)) = (moov_of(files, target), moov_of(files, &remuxed)) else {
        return refuse(FinalizeVerdict::Failed);
    };
    // Une source sans aucune piste audio n'a rien perdu.
    if before.audio_tracks() > 0 && after.audio_tracks() == 0 {
        return refuse(FinalizeVerdict::NoAudio);
    }
    promote_hevc(files, &remuxed);
    match files.rename(&remuxed, target) {
        Ok(()) => FinalizeVerdict::Ok,
        Err(_) => refuse(FinalizeVerdict::Failed),
    }
}

#[cfg(test)]
#[path = "light_index_tests.rs"]
pub(crate) mod tests;
