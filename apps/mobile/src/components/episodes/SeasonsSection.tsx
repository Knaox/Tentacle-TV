import { memo, useCallback, useMemo, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreGesture, useCoreQuery } from "@tentacle-tv/api-client";
import type { LibraryFicheCard } from "@tentacle-tv/core/generated/LibraryFicheCard";
import { Bone, Chips, EmptyLine, Grid, Section, TextLink, ToggleButton, useKitSize } from "@/kit";
import { toast } from "@/kit/shell";
import { useKeepSeason } from "@/title/useKeepSeason";
import { EpisodeCard } from "./EpisodeCard";
import { episodeRanges, openingRange } from "./episodeRanges";

interface SeasonsSectionProps {
  seriesId: string;
  seriesName: string;
  /** La saison où s'ouvrir : celle d'un épisode, ou d'une carte des derniers ajouts. Absente : le moteur la désigne. */
  openSeasonId?: string | null;
  /** L'épisode mis en valeur : celui qu'on reprendra, ou celui dont c'est la fiche. */
  currentId: string | null;
}

const seasonsOf = (seriesId: string) => ({ domain: "library", type: "ficheRow", row: { kind: "seasons", seriesId } }) as const;
const episodesOf = (seriesId: string, seasonId: string) => ({ domain: "library", type: "ficheRow", row: { kind: "episodes", seriesId, seasonId } }) as const;

/**
 * SAISONS ET ÉPISODES. Le moteur désigne la saison à ouvrir (celle de l'épisode à reprendre) ; une saison de trois cents
 * épisodes se montre par tranches de vingt, ouverte sur la bonne.
 */
export const SeasonsSection = memo(function SeasonsSection({ seriesId, seriesName, openSeasonId, currentId }: SeasonsSectionProps) {
  const { t } = useTranslation("titleMobile");
  const seasons = useCoreQuery(seasonsOf(seriesId));
  const [picked, setPicked] = useState<string | null>(null);
  const list = seasons.data ?? [];
  const wanted = picked ?? openSeasonId;
  const season = list.find((one) => one.id === wanted) ?? list.find((one) => one.selected) ?? list[0];
  if (seasons.status === "loading") return <Section title={t("season")}><WaitingEpisodes /></Section>;
  if (!season) return seasons.data ? <Section title={t("season")}><EmptyLine title={t("noEpisode")} /></Section> : null;
  return (
    <Section title={season.name} aside={<SeasonTools seriesId={seriesId} seriesName={seriesName} season={season} />}>
      {list.length > 1 ? (
        <View style={st.chips}>
          <Chips
            label={t("season")} value={season.id} onChange={setPicked}
            options={list.map((one) => ({ key: one.id, label: one.name, ...(one.watched ? { icon: "check-bold" as const } : {}) }))}
          />
        </View>
      ) : null}
      <Episodes key={season.id} seriesId={seriesId} seasonId={season.id} currentId={currentId} />
    </Section>
  );
});

function Episodes({ seriesId, seasonId, currentId }: { seriesId: string; seasonId: string; currentId: string | null }) {
  const { t } = useTranslation("titleMobile");
  const { pad, wide } = useKitSize();
  const { data, status } = useCoreQuery(episodesOf(seriesId, seasonId));
  const [picked, setPicked] = useState<string | null>(null);
  const ranges = useMemo(() => episodeRanges(data?.length ?? 0), [data?.length]);
  // L'épisode à reprendre change en regardant : la tranche ouverte, elle, ne bouge pas sous le doigt.
  // eslint-disable-next-line react-hooks/exhaustive-deps
  const opening = useMemo(() => openingRange(data ?? [], ranges, currentId), [ranges, currentId !== null]);
  const render = useCallback((card: LibraryFicheCard) => <EpisodeCard card={card} current={card.id === currentId} />, [currentId]);
  if (status === "loading") return <WaitingEpisodes />;
  if (!data || data.length === 0) return <EmptyLine title={t("noEpisode")} />;
  const range = ranges.find((one) => one.key === (picked ?? opening)) ?? ranges[0]!;
  const numberAt = (index: number) => data[index]?.indexNumber ?? index + 1;
  return (
    <>
      {ranges.length > 1 ? (
        <View style={st.chips}>
          <Chips
            value={range.key} onChange={setPicked}
            options={ranges.map(({ key, start, end }) => ({ key, label: t("episodeRange", { from: numberAt(start), to: numberAt(end - 1) }) }))}
          />
        </View>
      ) : null}
      <Grid key={range.key} items={data.slice(range.start, range.end)} keyOf={keyOf} render={render} columns={1} min={wide ? 260 : pad ? 300 : 0} gap={20} rowGap={24} />
    </>
  );
}

const keyOf = (card: LibraryFicheCard) => card.id;

/** Garder la saison, et la dire vue d'un geste. */
function SeasonTools({ seriesId, seriesName, season }: { seriesId: string; seriesName: string; season: LibraryFicheCard }) {
  const { t } = useTranslation("titleMobile");
  const keep = useKeepSeason(seriesId, season.id, seriesName);
  const mark = useCoreGesture({
    ask: (on: boolean) => ({ domain: "library", type: "setUserData", toggle: "played", itemId: season.id, on }) as const,
    show: (on, cache) => {
      const flip = (card: LibraryFicheCard) => ({ ...card, watched: on, progressPercent: 0, remainingMinutes: null });
      cache.patch(seasonsOf(seriesId), (shown) => shown.map((one) => (one.id === season.id ? flip(one) : one)));
      cache.patch(episodesOf(seriesId, season.id), (shown) => shown.map(flip));
    },
    refused: () => toast({ text: t("gestureFailed"), icon: "warning_circle-bold" }),
  });
  return (
    <View style={st.tools}>
      {keep ? <TextLink onPress={keep}>{t("keepSeason")}</TextLink> : null}
      <ToggleButton kind="quiet" size={40} icon="check_circle" on={season.watched} label={season.watched ? t("unmarkSeason") : t("markSeason")} onChange={(on) => void mark.run(on)} />
    </View>
  );
}

function WaitingEpisodes() {
  const { pad } = useKitSize();
  return (
    <View style={pad ? st.waitPad : st.wait}>
      {(pad ? [0, 1, 2] : [0, 1]).map((rank) => <View key={rank} style={st.waitCell}><Bone height={pad ? 160 : 200} radius={16} rank={rank} /><Bone height={14} width="60%" radius={7} rank={rank} style={st.waitName} /></View>)}
    </View>
  );
}

const st = StyleSheet.create({
  chips: { marginBottom: 16 },
  tools: { flexDirection: "row", alignItems: "center", gap: 6, marginRight: -8 },
  wait: { gap: 24 },
  waitPad: { flexDirection: "row", gap: 20 },
  waitCell: { flex: 1 },
  waitName: { marginTop: 12 },
});
