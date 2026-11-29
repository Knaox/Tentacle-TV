//! Les bornes BRUTES des passages, avant assainissement, et leur table par type.
//!
//! Portage des types `RawBounds` et `BoundsByType` de `segmentChapters.ts`
//! (shared). Le TypeScript tient la table dans une `Map`, dont l'ordre est
//! celui de l'INSERTION : c'est lui qui départage, au tri final, deux
//! passages au même début. Une table triée le perdrait : d'où ce petit type.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::types::{SegmentSource, SegmentType};

/// Les bornes brutes d'un passage, avant assainissement (`RawBounds`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct RawSegmentBounds {
    pub start_ms: f64,
    pub end_ms: f64,
    pub source: SegmentSource,
}

/// Les bornes retenues, par type (`BoundsByType`). Une LISTE, parce qu'un
/// média peut porter deux génériques : le principal, puis le générique FINAL
/// d'après une scène post-générique (le modèle Plex).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SegmentBoundsByType(Vec<(SegmentType, Vec<RawSegmentBounds>)>);

impl SegmentBoundsByType {
    /// `new Map(entries)` : une clé répétée garde sa première place et sa dernière valeur.
    pub fn from_entries(entries: impl IntoIterator<Item = (SegmentType, Vec<RawSegmentBounds>)>) -> Self {
        let mut bounds = Self::default();
        for (kind, list) in entries {
            bounds.set(kind, list);
        }
        bounds
    }

    pub fn has(&self, kind: SegmentType) -> bool {
        self.get(kind).is_some()
    }

    pub fn get(&self, kind: SegmentType) -> Option<&[RawSegmentBounds]> {
        self.0
            .iter()
            .find(|(known, _)| *known == kind)
            .map(|(_, list)| list.as_slice())
    }

    pub fn get_mut(&mut self, kind: SegmentType) -> Option<&mut Vec<RawSegmentBounds>> {
        self.0
            .iter_mut()
            .find(|(known, _)| *known == kind)
            .map(|(_, list)| list)
    }

    /// Pose une liste : un type déjà là garde SA place (comme une `Map`).
    pub fn set(&mut self, kind: SegmentType, list: Vec<RawSegmentBounds>) {
        match self.get_mut(kind) {
            Some(known) => *known = list,
            None => self.0.push((kind, list)),
        }
    }

    /// Retire un type : reposé ensuite, il reviendrait au BOUT.
    pub fn delete(&mut self, kind: SegmentType) -> bool {
        let before = self.0.len();
        self.0.retain(|(known, _)| *known != kind);
        self.0.len() != before
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Les entrées, dans l'ordre de leur première pose.
    pub fn entries(&self) -> &[(SegmentType, Vec<RawSegmentBounds>)] {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bound(start_ms: f64) -> RawSegmentBounds {
        RawSegmentBounds {
            start_ms,
            end_ms: start_ms + 1.0,
            source: SegmentSource::Jellyfin,
        }
    }

    #[test]
    fn the_table_keeps_the_insertion_order_of_a_javascript_map() {
        let mut bounds = SegmentBoundsByType::default();
        bounds.set(SegmentType::Outro, vec![bound(1.0)]);
        bounds.set(SegmentType::Intro, vec![bound(2.0)]);
        bounds.set(SegmentType::Outro, vec![bound(3.0)]);
        let order: Vec<SegmentType> = bounds.entries().iter().map(|(kind, _)| *kind).collect();
        assert_eq!(order, [SegmentType::Outro, SegmentType::Intro]);
        assert_eq!(bounds.get(SegmentType::Outro), Some([bound(3.0)].as_slice()));
        // Retiré puis reposé : au bout.
        assert!(bounds.delete(SegmentType::Outro));
        assert!(!bounds.delete(SegmentType::Outro));
        bounds.set(SegmentType::Outro, vec![bound(4.0)]);
        let order: Vec<SegmentType> = bounds.entries().iter().map(|(kind, _)| *kind).collect();
        assert_eq!(order, [SegmentType::Intro, SegmentType::Outro]);
        assert_eq!(bounds.len(), 2);
        assert!(!bounds.is_empty());
    }
}
