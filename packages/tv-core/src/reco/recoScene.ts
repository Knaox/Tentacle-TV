import { HERO_MAX_ITEMS } from "../hero/heroShown";
import { TV_RECO_HERO_ROWS, tvRecoIdentity, tvRecoInLibrary, type TvRecoItemLike, type TvRecoPageLike } from "./recoShelves";

/**
 * La SCÈNE de « Pour vous » (« Mue TV », 30/12) : cinq suggestions, chacune avec
 * son pourcentage et sa raison. Notre meilleure d'abord, puis les suivantes dans
 * l'ordre du moteur : la rangée « Pour vous », celles de la bibliothèque, puis les
 * autres. Des titres de la BIBLIOTHÈQUE seulement — OK mène à une fiche.
 *
 * Un titre sans image large passe après ceux qui en ont une : la scène est une
 * image. Stable pour une même page : rien ne tourne sous les yeux.
 *
 * Module pur.
 */
export function tvRecoScene<T extends TvRecoItemLike & { backdropPath?: string | null }>(page: TvRecoPageLike<T> | undefined, max: number = HERO_MAX_ITEMS): T[] {
  if (!page) return [];
  const first = TV_RECO_HERO_ROWS.flatMap((key) => page.rows.filter((row) => row.key === key));
  const rows = [...first, ...page.rows.filter((row) => !first.includes(row))];
  const seen = new Set<string>();
  const wide: T[] = [];
  const bare: T[] = [];
  for (const row of rows) {
    for (const item of row.items) {
      if (!tvRecoInLibrary(item)) continue;
      const identity = tvRecoIdentity(item);
      if (seen.has(identity)) continue;
      seen.add(identity);
      // `null` : le serveur dit qu'il n'y en a pas ; absent, il n'en dit rien.
      (item.backdropPath === null ? bare : wide).push(item);
    }
    if (wide.length >= max) break;
  }
  return [...wide, ...bare].slice(0, max);
}

/**
 * « 94 % pour vous, parce que vous avez aimé Tears of Steel » : la correspondance
 * et la raison, en une phrase (artefact, `WHY`). L'une peut manquer : un serveur
 * d'avant ne donne pas le pourcentage, le moteur ne s'engage pas toujours sur une
 * raison. Un sigle en tête garde sa majuscule.
 */
export function tvRecoLead(match: string | null, reason: string | null): string | undefined {
  if (!match || !reason) return match ?? reason ?? undefined;
  const acronym = /^\p{Lu}[\p{Lu}\d]/u.test(reason);
  return `${match}, ${acronym ? reason : reason.charAt(0).toLowerCase() + reason.slice(1)}`;
}
