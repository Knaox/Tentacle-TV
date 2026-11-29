//! L'audio d'un maître HLS de YouTube : UNE langue, jamais un doublage par IA
//! — portage à l'identique de `apps/backend/src/services/trailers/hlsAudio.ts`
//! (`selectMasterAudio`) et de l'inventaire d'`audioTracks.ts`. YouTube met
//! toutes ses pistes dans le maître, chacune `AUTOSELECT=YES` : chaque lecteur
//! choisirait celle de la langue de l'appareil. On tranche à sa place : ne
//! reste, groupe par groupe, que la piste choisie (`trailer_audio`), marquée
//! par défaut ; doublages automatiques et audiodescription disparaissent, même
//! quand rien d'autre n'est marqué. Module pur.

use super::trailer_audio::{
    AudioAttrs, AudioChoice, AudioContent, AudioTag, audio_tag_of, choose_audio, is_unplayable_audio,
};

/// Ce qu'une extraction dit des pistes de la vidéo (d'après les adresses de ses formats).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AudioInventory {
    /// La langue de l'originale, si YouTube la marque.
    pub original: Option<String>,
    /// Les doublages humains (langues).
    pub dubbed: Vec<String>,
    /// Les doublages automatiques (langues) : jamais joués.
    pub auto_dubbed: Vec<String>,
}

/// L'inventaire d'après les adresses des formats ; `None` si rien n'est marqué.
pub fn audio_inventory(urls: &[&str]) -> Option<AudioInventory> {
    let mut inventory = AudioInventory::default();
    let mut marked = false;
    for url in urls {
        let tag = audio_tag_of(AudioAttrs {
            uri: Some(url),
            ..AudioAttrs::default()
        });
        let Some(lang) = tag.lang.filter(|_| tag.content != AudioContent::Unknown) else {
            continue;
        };
        marked = true;
        match tag.content {
            AudioContent::Original => {
                inventory.original.get_or_insert(lang);
            }
            AudioContent::Dubbed if !inventory.dubbed.contains(&lang) => inventory.dubbed.push(lang),
            AudioContent::DubbedAuto if !inventory.auto_dubbed.contains(&lang) => inventory.auto_dubbed.push(lang),
            _ => {}
        }
    }
    marked.then_some(inventory)
}

/// Les pistes d'un inventaire, pour `choose_audio`.
fn inventory_tags(inventory: Option<&AudioInventory>) -> Vec<AudioTag> {
    let Some(inventory) = inventory else {
        return Vec::new();
    };
    let tag = |content, lang: &String| AudioTag {
        content,
        lang: Some(lang.clone()),
    };
    let original = inventory.original.iter().filter(|lang| !lang.is_empty());
    original
        .map(|lang| tag(AudioContent::Original, lang))
        .chain(inventory.dubbed.iter().map(|lang| tag(AudioContent::Dubbed, lang)))
        .chain(
            inventory
                .auto_dubbed
                .iter()
                .map(|lang| tag(AudioContent::DubbedAuto, lang)),
        )
        .collect()
}

/// Complète une piste que le maître ne marque que par sa langue, d'après l'inventaire.
fn with_inventory(tag: &AudioTag, inventory: Option<&AudioInventory>) -> AudioTag {
    let (Some(lang), Some(inventory)) = (tag.lang.as_ref().filter(|lang| !lang.is_empty()), inventory) else {
        return tag.clone();
    };
    if tag.content != AudioContent::Unknown {
        return tag.clone();
    }
    let content = if inventory.original.as_ref() == Some(lang) {
        AudioContent::Original
    } else if inventory.auto_dubbed.contains(lang) {
        AudioContent::DubbedAuto
    } else if inventory.dubbed.contains(lang) {
        AudioContent::Dubbed
    } else {
        AudioContent::Unknown
    };
    AudioTag {
        content,
        lang: tag.lang.clone(),
    }
}

/// Une piste audio séparée (`#EXT-X-MEDIA:TYPE=AUDIO`) : son groupe, sa ligne, ce qu'elle est.
pub trait Rendition: Clone {
    fn group(&self) -> &str;
    fn tag(&self) -> &AudioTag;
    /// La même, sa ligne marquée comme LA piste du groupe.
    fn made_default(&self) -> Self;
}

/// Une variante : son groupe audio, et sa propre piste quand elle est muxée.
pub trait Variant: Clone {
    fn audio_group(&self) -> Option<&str>;
    fn audio_tag(&self) -> Option<&AudioTag>;
}

/// Remplace la première valeur `,<name>=YES|NO` par `YES`, ou l'ajoute.
fn set_yes(line: &str, name: &str) -> String {
    let prefix = format!(",{name}=");
    for (at, _) in line.match_indices(&prefix) {
        let rest = &line[at + prefix.len()..];
        let length = if rest.starts_with("YES") {
            3
        } else if rest.starts_with("NO") {
            2
        } else {
            continue;
        };
        return format!("{}{prefix}YES{}", &line[..at], &rest[length..]);
    }
    format!("{line}{prefix}YES")
}

/// La ligne `#EXT-X-MEDIA` marquée comme LA piste du groupe (`asDefault`).
pub fn as_default(line: &str) -> String {
    set_yes(&set_yes(line, "DEFAULT"), "AUTOSELECT")
}

fn matches(tag: &AudioTag, choice: &AudioChoice) -> bool {
    tag.content == choice.content && tag.lang.as_deref() == Some(choice.lang.as_str())
}

/// Ce qui reste d'un maître une fois l'audio tranché.
pub struct SelectedAudio<R, V> {
    pub audio: Vec<R>,
    pub variants: Vec<V>,
    pub choice: Option<AudioChoice>,
}

/// Ne garde que l'audio à jouer (`selectMasterAudio`) : les pistes gardées (une
/// par groupe quand un choix existe, marquée par défaut), les variantes dont
/// l'audio existe encore, et le choix. Aucune variante gardée : la vidéo n'a
/// rien de jouable sans doublage automatique.
pub fn select_master_audio<R: Rendition, V: Variant>(
    renditions: &[R],
    variants: &[V],
    wanted: Option<&str>,
    inventory: Option<&AudioInventory>,
) -> SelectedAudio<R, V> {
    let tagged: Vec<(&R, AudioTag)> = renditions
        .iter()
        .map(|rendition| (rendition, with_inventory(rendition.tag(), inventory)))
        .collect();
    let variant_tag = |variant: &V| variant.audio_tag().map(|tag| with_inventory(tag, inventory));
    let known: Vec<AudioTag> = tagged
        .iter()
        .map(|(_, tag)| tag.clone())
        .chain(variants.iter().filter_map(&variant_tag))
        .chain(inventory_tags(inventory))
        .collect();
    let choice = choose_audio(&known, wanted);

    let mut groups: Vec<&str> = Vec::new();
    for rendition in renditions {
        if !groups.contains(&rendition.group()) {
            groups.push(rendition.group());
        }
    }
    let mut audio: Vec<R> = Vec::new();
    for group in &groups {
        let in_group = || {
            tagged
                .iter()
                .filter(|(rendition, tag)| rendition.group() == *group && !is_unplayable_audio(tag))
        };
        let chosen = choice
            .as_ref()
            .and_then(|choice| in_group().find(|(_, tag)| matches(tag, choice)));
        match chosen {
            Some((rendition, _)) => audio.push(rendition.made_default()),
            None => audio.extend(in_group().map(|(rendition, _)| (*rendition).clone())),
        }
    }
    let kept = variants
        .iter()
        .filter(|variant| {
            if let Some(tag) = variant_tag(variant) {
                if is_unplayable_audio(&tag) {
                    return false;
                }
                if let Some(choice) = &choice {
                    let unknown = tag.content == AudioContent::Unknown;
                    if !unknown && !matches(&tag, choice) {
                        return false;
                    }
                    let lang = tag.lang.as_deref().filter(|lang| !lang.is_empty());
                    if unknown && lang.is_some_and(|lang| lang != choice.lang) {
                        return false;
                    }
                }
            }
            // Une variante dont le groupe audio n'a plus de piste jouable ne se lit plus.
            match variant.audio_group().filter(|group| !group.is_empty()) {
                Some(group) => !groups.contains(&group) || audio.iter().any(|kept| kept.group() == group),
                None => true,
            }
        })
        .cloned()
        .collect();
    SelectedAudio {
        audio,
        variants: kept,
        choice,
    }
}
