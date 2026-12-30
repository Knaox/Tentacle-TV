import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import { TrailerPreviewProvider } from "../../../src/redesign/cards/trailerPreviewPort";
import { PersonView } from "../../../src/redesign/screens/browse/PersonView";
import { detailSkin } from "../../../src/redesignWiring/detail/detailImages";
import type { BenchData } from "../data/benchData";
import { personItems } from "../data/browseModels";
import { benchZone } from "../data/demo/demoZone";
import { cardOf, yearOf } from "../data/models";
import { navOf } from "../data/screenModels";
import type { BenchScene } from "./types";

/**
 * Une personne, sur une vraie filmographie du compte (Keira Knightley) ; un nom
 * très long, le chargement, l'absence de titres, l'erreur. Un genre et une
 * collection ont leurs scènes dans `lettre/`.
 */
type Variant = "ready" | "loading" | "empty" | "error";

function PersonScene({ data, name, of, variant }: { data: BenchData; name: string; of: string; variant: Variant }) {
  const { t } = useTranslation();
  const items = useMemo(() => (variant === "ready" ? personItems(data, of) : []), [data, of, variant]);
  const cards = useMemo(() => items.map((item) => cardOf(data, item, yearOf(item))), [data, items]);
  const zone = useMemo(() => benchZone(data), [data]);
  return (
    <TrailerPreviewProvider zone={zone}>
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
    </TrailerPreviewProvider>
  );
}

const KEIRA = "Keira Knightley";
const personScene = (id: string, label: string, variant: Variant, focusKeys: string[], name = KEIRA): BenchScene => ({
  id: `parcourir/${id}`,
  group: "Parcourir",
  label,
  focusKeys,
  settleMs: 1300,
  images: (data) => personItems(data, KEIRA).slice(0, 8).map((item) => data.image(item.Id, "Primary")).filter((uri): uri is string => !!uri),
  render: (data) => <PersonScene data={data} name={name} of={KEIRA} variant={variant} />,
});

export const BROWSE_SCENES: BenchScene[] = [
  personScene("personne", "Une personne (Keira Knightley)", "ready", ["person:0", "person:2"]),
  personScene("personne-nom-long", "Un nom très long (exemple)", "ready", ["person:1"], "Apichatpong Weerasethakul-Kiattikomol"),
  personScene("personne-chargement", "Une personne, chargement", "loading", []),
  personScene("personne-vide", "Une personne, aucun titre", "empty", ["empty:primary"]),
  personScene("personne-erreur", "Une personne, erreur", "error", ["status:primary"]),
];
