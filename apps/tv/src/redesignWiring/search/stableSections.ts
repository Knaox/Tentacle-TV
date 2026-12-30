import { stabilizeList, type StableList } from "@tentacle-tv/tv-core";
import type { CardModel } from "../../redesign/cards/cardTypes";
import type { SearchSectionModel } from "../../redesign/screens/search/searchViewModel";
import { sameCard } from "../cards/sameCard";

/**
 * Les rangées d'une frappe, en reprenant tout ce qui n'a pas changé depuis la
 * précédente (tv-core `stabilizeList`) : la carte d'un titre déjà montré
 * garde son OBJET (`sameCard`), une rangée dont aucune carte n'a bougé garde
 * son TABLEAU, le meilleur résultat inchangé garde son modèle. Les rangées et
 * les cartes sont mémoïsées : sans cela, chaque réponse (des objets neufs)
 * redessinait toutes les cartes de la colonne. Rien de visible ne change :
 * seule l'identité des modèles.
 */

export interface StableSectionsMemory {
  /** Les cartes de chaque rangée, par clé de rangée. */
  cards: Map<string, StableList<CardModel>>;
  /** Les rangées déjà montrées, par clé. */
  sections: Map<string, SearchSectionModel>;
}

export function createStableSectionsMemory(): StableSectionsMemory {
  return { cards: new Map(), sections: new Map() };
}

const cardKey = (card: CardModel) => card.id;

/** Deux petits modèles plats de mêmes valeurs. */
function sameRecord<T extends object>(a: T, b: T): boolean {
  const other = b as Record<string, unknown>;
  const entries = Object.entries(a);
  return entries.length === Object.keys(other).length && entries.every(([key, field]) => other[key] === field);
}

const sameRecords = <T extends object>(a: readonly T[], b: readonly T[]): boolean => a.length === b.length && a.every((value, i) => sameRecord(value, b[i]));

/** Une section sans cartes (les deux grandes lignes, les personnes, les pastilles) inchangée. */
function sameSection(old: SearchSectionModel | undefined, section: SearchSectionModel): boolean {
  if (old?.key === "top" && section.key === "top") return sameRecord(old.top, section.top);
  if (old?.key === "person" && section.key === "person") return sameRecord(old.person, section.person);
  if (old?.key === "people" && section.key === "people") return old.title === section.title && old.count === section.count && sameRecords(old.people, section.people);
  if (old?.key === "facets" && section.key === "facets") return old.title === section.title && sameRecords(old.facets, section.facets);
  return false;
}

/** Le compte d'une rangée de cartes ; les épisodes n'en disent pas. */
const countOf = (section: SearchSectionModel) => ("count" in section ? section.count : undefined);

/** Rend `next` où chaque modèle inchangé est remplacé par son précédent ; met la mémoire à jour. */
export function stabilizeSections(memory: StableSectionsMemory, next: readonly SearchSectionModel[]): SearchSectionModel[] {
  const cards = new Map<string, StableList<CardModel>>();
  const sections = new Map<string, SearchSectionModel>();
  const out = next.map((section): SearchSectionModel => {
    const old = memory.sections.get(section.key);
    let kept = section;
    if ("cards" in section) {
      const list = stabilizeList(memory.cards.get(section.key), section.cards, cardKey, sameCard);
      cards.set(section.key, list);
      const same = old !== undefined && "cards" in old && old.cards === list.items && old.title === section.title && countOf(old) === countOf(section);
      kept = same ? old : { ...section, cards: list.items as CardModel[] };
    } else if (old !== undefined && sameSection(old, section)) {
      kept = old;
    }
    sections.set(section.key, kept);
    return kept;
  });
  memory.cards = cards;
  memory.sections = sections;
  return out;
}
