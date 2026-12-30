import { createContext, useCallback, useContext, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import type { TFunction } from "i18next";
import { previewZoneShown } from "@tentacle-tv/tv-core";
import type { CardModel } from "../../../src/redesign/cards/cardTypes";
import { NEUTRAL_PALETTE, type ArtworkPalette } from "../../../src/redesign/color/artworkPalette";
import { useForcedFocusKey } from "../../../src/redesign/focus/focusPreview";
import {
  TrailerPreviewProvider, usePreviewZoneCard, usePreviewZoneState, usePreviewZoneStore, type PreviewZoneRenderer,
} from "../../../src/redesign/cards/trailerPreviewPort";
import { PreviewZoneView } from "../../../src/redesign/previewZone/PreviewZoneView";
import { zoneModelOfCard, type PreviewZoneDetails } from "../../../src/redesign/previewZone/zoneModel";
import { factsOf, plainText } from "../../../src/redesignWiring/detail/detailModels";
import { BrowseView } from "../../../src/redesign/screens/browse/BrowseView";
import { PersonView } from "../../../src/redesign/screens/browse/PersonView";
import { detailSkin } from "../../../src/redesignWiring/detail/detailImages";
import type { BenchData } from "../data/benchData";
import { genreBrowse, personItems, studioBrowse, type BrowseModel } from "../data/browseModels";
import { cardOf, yearOf } from "../data/models";
import { navOf } from "../data/screenModels";
import type { BenchScene } from "./types";

/**
 * Parcourir : une personne (Keira Knightley), un genre et un studio du vrai
 * catalogue — puis chargement, vide, erreur.
 */

/**
 * La zone d'aperçu de la page, sans vidéo : la règle et la vue de l'app
 * (`PreviewZoneView`), sur la carte focalisée — la première avant tout focus —
 * et ses détails tirés de l'instantané. Sans elle, le haut de la page restait
 * vide au banc.
 */
const DetailsContext = createContext<(id: string) => PreviewZoneDetails | null>(() => null);

const ZoneWithoutVideo: PreviewZoneRenderer = ({ fallback = null }) => {
  const store = usePreviewZoneStore();
  return store ? <ZoneBody fallback={fallback} store={store} /> : null;
};

function ZoneBody({ fallback, store }: { fallback: CardModel | null; store: NonNullable<ReturnType<typeof usePreviewZoneStore>> }) {
  const state = usePreviewZoneState(store);
  const last = usePreviewZoneCard(store);
  const detailsOf = useContext(DetailsContext);
  const shown = previewZoneShown(state, { hasHero: false, fallbackId: fallback?.id ?? null });
  const card = shown?.kind === "card" ? (last?.id === shown.id ? last : fallback) : null;
  return <PreviewZoneView model={card ? zoneModelOfCard(card, detailsOf(card.id)) : null} heroRoom={false} video={null} videoShown={false} remote={null} />;
}

/** « Genre : Science-Fiction » : ce que l'app écrit au-dessus de chaque titre. */
function noteOf(model: BrowseModel, t: TFunction): string {
  return t(`search:match_${model.kind}`, { value: model.name });
}

type Build = (data: BenchData, t: TFunction) => BrowseModel;
type Variant = "ready" | "loading" | "empty" | "error";

function BrowseScene({ data, build, variant }: { data: BenchData; build: Build; variant: Variant }) {
  const { t, i18n } = useTranslation();
  const model = useMemo(() => build(data, t), [build, data, t]);
  const cards = useMemo(() => {
    const focusNote = noteOf(model, t);
    return model.items.map((item) => ({ ...cardOf(data, item, yearOf(item)), focusNote }));
  }, [data, model, t]);
  const detailsOf = useCallback((id: string): PreviewZoneDetails | null => {
    const item = data.item(id);
    return item ? { meta: factsOf({ item, t, locale: i18n.language }), synopsis: plainText(item.Overview) } : null;
  }, [data, t, i18n.language]);
  const [focusedPalette, setFocusedPalette] = useState<ArtworkPalette | null>(null);
  const forced = useForcedFocusKey();
  const forcedCard = forced?.startsWith("grid:") ? cards[Number(forced.slice(5))] : undefined;
  const onFocusCard = useCallback((card: CardModel) => card.palette && setFocusedPalette(card.palette), []);

  return (
    <DetailsContext.Provider value={detailsOf}>
      <TrailerPreviewProvider zone={ZoneWithoutVideo}>
        <BrowseView
          nav={navOf(data, "Search")}
          kind={model.kind}
          kicker={model.kicker}
          name={model.name}
          meta={model.meta}
          cards={variant === "ready" ? cards : []}
          palette={forcedCard?.palette ?? focusedPalette ?? cards[0]?.palette ?? NEUTRAL_PALETTE}
          loading={variant === "loading"}
          empty={
            variant === "empty" || (variant === "ready" && cards.length === 0)
              ? { title: t("common:noResultsLibrary") }
              : null
          }
          status={
            variant === "error"
              ? {
                  kind: "error",
                  title: t("common:contentErrorTitle"),
                  message: t("common:contentErrorMessage"),
                  primary: { label: t("common:retry"), icon: "refresh" },
                }
              : null
          }
          onFocusCard={onFocusCard}
        />
      </TrailerPreviewProvider>
    </DetailsContext.Provider>
  );
}

/** Une vraie filmographie ; vide, en chargement, en erreur. */
function PersonScene({ data, name, variant }: { data: BenchData; name: string; variant: Variant }) {
  const { t } = useTranslation();
  const items = useMemo(() => (variant === "ready" ? personItems(data, name) : []), [data, name, variant]);
  const cards = useMemo(() => items.map((item) => cardOf(data, item, yearOf(item))), [data, items]);
  return (
    <PersonView
      nav={navOf(data, "")}
      name={name}
      summary={variant === "ready" ? t("tvDetail:personTitles", { role: t("media:roleActor"), count: items.length }) : undefined}
      rowTitle={t("tvDetail:oldestFirst")}
      cards={cards}
      skin={detailSkin(items[0])}
      loading={variant === "loading"}
      empty={variant === "empty" ? { message: t("media:personLibraryEmpty"), actionLabel: t("nav:search") } : null}
      status={variant === "error" ? { kind: "error", title: t("media:personLoadError"), message: t("common:contentErrorMessage"), primary: { label: t("common:retry"), icon: "refresh" } } : null}
    />
  );
}

const personScene = (id: string, label: string, name: string, variant: Variant, focusKeys: string[]): BenchScene => ({
  id: `parcourir/${id}`,
  group: "Parcourir",
  label,
  focusKeys,
  settleMs: 1300,
  images: (data) => personItems(data, name).slice(0, 8).map((item) => data.image(item.Id, "Primary")).filter((uri): uri is string => !!uri),
  render: (data) => <PersonScene data={data} name={name} variant={variant} />,
});

const sciFi: Build = (data, t) => genreBrowse(data, t, "movies", "Science-Fiction");
const hbo: Build = (data, t) => studioBrowse(data, t, "series", "HBO");
const western: Build = (data, t) => genreBrowse(data, t, "movies", "Western");

function images(build: Build) {
  return (data: BenchData) => {
    const model = build(data, ((key: string) => key) as unknown as TFunction);
    return model.items.slice(0, 12).map((item) => data.image(item.Id, "Primary")).filter(
      (uri): uri is string => !!uri,
    );
  };
}

const G = "Parcourir";
const scene = (id: string, label: string, build: Build, variant: Variant, focusKeys: string[]): BenchScene => ({
  id: `parcourir/${id}`,
  group: G,
  label,
  focusKeys,
  settleMs: 1300,
  images: images(build),
  render: (data) => <BrowseScene data={data} build={build} variant={variant} />,
});

export const BROWSE_SCENES: BenchScene[] = [
  personScene("personne", "Une personne (Keira Knightley)", "Keira Knightley", "ready", ["person:0", "person:2"]),
  personScene("personne-nom-long", "Un nom très long (exemple)", "Apichatpong Weerasethakul", "ready", []),
  personScene("personne-chargement", "Une personne, chargement", "Keira Knightley", "loading", []),
  personScene("personne-vide", "Une personne, aucun titre", "Keira Knightley", "empty", ["empty:primary"]),
  personScene("personne-erreur", "Une personne, erreur", "Keira Knightley", "error", ["status:primary"]),
  scene("genre", "Genre (Science-Fiction, Films)", sciFi, "ready", ["grid:0", "browse:back"]),
  scene("studio", "Studio (HBO, Séries)", hbo, "ready", ["grid:2"]),
  scene("vide", "Vide (exemple : Western, Films)", western, "empty", ["browse:back"]),
];
