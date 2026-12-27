/**
 * CE QUI N'EST PAS DANS LA BIBLIOTHÈQUE : ce que les extensions connaissent d'autre, une section chacune, sous le nom
 * qu'elle a choisi. Le moteur dit s'il y en a une, ce qu'elle trouve, et quand repasser ; en connexion directe, ou sans
 * extension, il n'y a rien : ni place, ni erreur.
 */
import { memo, useCallback, useMemo, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { useCoreFeature, useCoreQuery } from "@tentacle-tv/api-client";
import type { ExtBadge } from "@tentacle-tv/core/generated/ExtBadge";
import type { ExtSearchItem } from "@tentacle-tv/core/generated/ExtSearchItem";
import type { ExtSearchResult } from "@tentacle-tv/core/generated/ExtSearchResult";
import { ExternalActionSheet, type ExternalSheetTarget } from "@/components/external/ExternalActionSheet";
import { Grid, PosterCard, Rail, Section, Spinner, Tag, Txt, useKitSize, type TagTone } from "@/kit";
import type { Seed } from "@/extensionViews/act/seeds";
import { originOfHref } from "@/extensionViews/pages/openExtension";
import { openExtensionPage } from "./openExtensionPage";
import type { Beyond } from "./useBeyond";

const TONE: Record<ExtBadge["tone"], TagTone> = { neutral: "plain", info: "key", success: "ok", warning: "warn" };

/** `grid` : dans la suite d'une grille de la bibliothèque ; sinon une rangée. */
export const BeyondSections = memo(function BeyondSections({ beyond, grid = false }: { beyond: Beyond; grid?: boolean }) {
  const { t } = useTranslation("search");
  if (beyond.results.length === 0) {
    return beyond.pending ? (
      <View style={st.searching}><Spinner size={18} tone="ink3" /><Txt kind="note" tone="ink3">{t("externalSearching")}</Txt></View>
    ) : null;
  }
  return <>{beyond.results.map((result) => <BeyondSection key={result.provider.pluginId} result={result} grid={grid} />)}</>;
});

function BeyondSection({ result, grid }: { result: ExtSearchResult; grid: boolean }) {
  const { t, i18n } = useTranslation("search");
  const router = useRouter();
  const { pad } = useKitSize();
  const [held, setHeld] = useState<ExternalSheetTarget | null>(null);
  const titles = useCoreFeature("extensions.titles");
  const keys = useMemo(() => result.items.flatMap((item) => (item.key ? [item.key] : [])), [result.items]);
  // Une question pour toute la section : où en est chaque titre.
  const states = useCoreQuery(titles && keys.length > 0 ? { domain: "extensions", type: "titleStates", keys, lang: i18n.language.slice(0, 2) } : null);
  const { pluginId, label, source } = result.provider;
  const open = useCallback((href: string, seed?: Seed) => openExtensionPage(router, pluginId, href, seed), [router, pluginId]);
  const card = useCallback((item: ExtSearchItem, width?: number) => {
    const badge = (item.key ? states.data?.[item.key]?.badge : null) ?? item.badge;
    const title = item.tmdbId ? { mediaType: item.kind === "movie" ? "movie" as const : "tv" as const, tmdbId: item.tmdbId } : null;
    return (
      <View>
        <PosterCard
          width={width} title={item.title} note={item.year ? String(item.year) : undefined} spoken={badge?.label} picture={item.imageUrl} origin={originOfHref(pluginId, item.href)}
          onPress={() => open(item.href, { title: item.title, image: item.imageUrl, note: item.year ? String(item.year) : null })}
          onLongPress={titles && title ? () => setHeld({ title, name: item.title, year: item.year, imageUrl: item.imageUrl }) : undefined}
        />
        {badge ? <View style={st.badge} pointerEvents="none"><Tag tone={TONE[badge.tone]}>{badge.label}</Tag></View> : null}
      </View>
    );
  }, [states.data, titles, open, pluginId]);
  const { moreHref } = result;
  return (
    <Section
      title={label} note={t("externalBy", { name: source })}
      more={moreHref ? t("seeAll") : undefined} onMore={moreHref ? () => open(moreHref) : undefined}
    >
      {grid
        ? <Grid items={result.items} keyOf={(item) => item.id} columns={3} min={130} rowGap={18} render={(item, cell) => card(item, cell)} />
        : <Rail items={result.items} keyOf={(item) => item.id} itemWidth={pad ? 150 : 122} render={(item) => card(item)} />}
      <ExternalActionSheet target={held} variant="poster" onClose={() => setHeld(null)} openHref={open} />
    </Section>
  );
}

const st = StyleSheet.create({
  searching: { flexDirection: "row", alignItems: "center", gap: 10, marginTop: 32 },
  // Un état du titre, sur son affiche : son étiquette a son propre fond.
  badge: { position: "absolute", left: 7, top: 7, right: 7, flexDirection: "row" },
});
