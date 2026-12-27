import type { ComponentType } from "react";

import type { SkinMode } from "../../theme";
import type { Passage } from "../passages/Passage";
import { ColorsPage } from "./ColorsPage";
import { ExtremesPage } from "./ExtremesPage";
import { FilmPage } from "./FilmPage";
import { ForYouPage } from "./ForYouPage";
import { GlassPage } from "./GlassPage";
import { HomePage } from "./HomePage";
import { LibraryPage } from "./LibraryPage";
import { ListPage } from "./ListPage";
import { LoginPage } from "./LoginPage";
import { PiecesPage } from "./PiecesPage";
import { SettingsPage } from "./SettingsPage";
import { StatesPage } from "./StatesPage";
import { TypePage } from "./TypePage";

export interface PageProps {
  skin: string;
  mode: SkinMode;
  onSkin: (id: string) => void;
  /** Une image difficile (`hard.ts`), à la place du film de la page. */
  film?: string;
  /** Le passage de l'image à la page, à comparer. */
  passage?: Passage;
}

interface GalleryPageSpec {
  name: string;
  Page: ComponentType<PageProps>;
  /** Commence par une image, sous la barre d'état. */
  scene?: boolean;
  /** `false` : une page sans barre ni colonne (« Entrer »). */
  shell?: boolean;
}

export type PageKey =
  | "pieces" | "textes" | "accueil" | "pour-vous" | "fiche" | "bibliotheque" | "liste" | "reglages" | "couleurs" | "connexion" | "etats" | "extremes" | "verre";

export const PAGES: Record<PageKey, GalleryPageSpec> = {
  pieces: { name: "Pièces", Page: PiecesPage },
  textes: { name: "Textes", Page: TypePage },
  accueil: { name: "Accueil", Page: HomePage, scene: true },
  "pour-vous": { name: "Pour vous", Page: ForYouPage, scene: true },
  fiche: { name: "Fiche", Page: FilmPage, scene: true },
  bibliotheque: { name: "Bibliothèque", Page: LibraryPage },
  liste: { name: "Ma liste", Page: ListPage },
  reglages: { name: "Réglages", Page: SettingsPage },
  couleurs: { name: "Vos couleurs", Page: ColorsPage },
  connexion: { name: "Connexion", Page: LoginPage, shell: false },
  etats: { name: "États", Page: StatesPage },
  extremes: { name: "Cas extrêmes", Page: ExtremesPage },
  verre: { name: "Verre", Page: GlassPage },
};

export const PAGE_KEYS = Object.keys(PAGES) as PageKey[];
