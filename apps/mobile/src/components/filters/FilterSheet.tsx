/**
 * « TRIER ET FILTRER » : tout au même endroit, pour une bibliothèque comme pour une liste. Chaque geste s'applique
 * aussitôt ; le pied dit combien de titres on va voir. Un réglage à beaucoup de choix ouvre sa page dans la même feuille.
 */
import { memo, useCallback, useEffect, useState, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { PlatformOption } from "@tentacle-tv/core/generated/PlatformOption";
import type { WallLanguages } from "@tentacle-tv/core/generated/WallLanguages";
import { Button, Chip, Gutter, Lines, Row, Segmented, SwitchRow, Title, Txt } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";
import { AudioPage, PlatformsPage, RatingPage, SubtitlesPage, YearsPage } from "./FilterPages";
import { useFilterWords } from "./useFilterWords";
import type { Browse } from "./useBrowse";
import { useCounts } from "@/hooks/useCounts";

export interface FilterSheetProps {
  visible: boolean;
  onClose: () => void;
  browse: Browse;
  genres: readonly { id: string; name: string }[];
  platforms: readonly PlatformOption[];
  /** `null` : ce Jellyfin ne sait pas filtrer par langue. */
  languages?: WallLanguages | null;
  /** « Visionnage » et « Seulement mes favoris » : là où ils ont un sens. */
  status?: boolean;
  favorites?: boolean;
  /** Sous le titre de la feuille : ce que la bibliothèque compte. */
  about?: string;
  /** En tête, avant le tri : le champ qui cherche ici. */
  search?: ReactNode;
  /** Ce qu'une liste filtre en plus (type, présence), sous le tri. */
  extra?: ReactNode;
  /** Les titres qu'on va voir ; `null` : on ne sait pas encore. */
  count: number | null;
}

type Page = "audio" | "subtitles" | "platforms" | "years" | "rating";
const PAGES = { audio: AudioPage, subtitles: SubtitlesPage, platforms: PlatformsPage, years: YearsPage, rating: RatingPage };

export const FilterSheet = memo(function FilterSheet(props: FilterSheetProps) {
  const { t } = useTranslation("common");
  return (
    <Sheet visible={props.visible} onClose={props.onClose} label={t("sortAndFilter")}>
      <Contents {...props} />
    </Sheet>
  );
});

function Contents({ visible, onClose, browse, genres, platforms, languages, status, favorites, about, search, extra, count }: FilterSheetProps) {
  const { t } = useTranslation(["common", "library", "mue"]);
  const { counted } = useCounts();
  const [page, setPage] = useState<Page | null>(null);
  const back = useCallback(() => setPage(null), []);
  useEffect(() => { if (!visible) setPage(null); }, [visible]);
  const { state, sorts, apply, sort } = browse;
  const words = useFilterWords(state, platforms, languages);
  if (!state) return null;
  if (page) {
    const Open = PAGES[page];
    return <SheetScroll><Open state={state} apply={apply} platforms={platforms} languages={languages ?? null} onBack={back} /></SheetScroll>;
  }
  return (
    <>
    <SheetScroll contentContainerStyle={st.content}>
      <Title size="card">{t("common:sortAndFilter")}</Title>
      {about ? <Txt tone="ink2" num style={st.about}>{about}</Txt> : null}
      {search}
      <Group title={t("common:sortBy")}>
        {sorts.map((one) => {
          const on = one.by === state.sortBy;
          const icon = on ? (state.sortOrder === "Descending" ? "sort_descending-regular" : "sort_ascending-regular") : one.by === "Color" ? "palette-fill" : undefined;
          return <Chip key={one.by} on={on} icon={icon} onPress={() => sort(one)}>{t(one.label)}</Chip>;
        })}
      </Group>
      {extra}
      {status ? (
        <Block title={t("library:watchStatus")}>
          <Segmented
            label={t("library:watchStatus")} value={state.statusFilter || "all"}
            onChange={(key) => apply({ kind: "setStatusFilter", value: key === "all" ? null : key })}
            options={[{ key: "all", label: t("common:allFilter") }, { key: "IsUnplayed", label: t("common:unwatched") }, { key: "IsResumable", label: t("common:inProgress") }]}
          />
        </Block>
      ) : null}
      {genres.length > 0 ? (
        <Group title={t("common:genres")}>
          {genres.map((genre) => (
            <Chip key={genre.id} on={state.genreIds.includes(genre.id)} onPress={() => apply({ kind: "toggleGenre", id: genre.id })}>{genre.name}</Chip>
          ))}
        </Group>
      ) : null}
      <View style={st.panel}>
        <Lines>
          {languages?.audio.length ? <Row title={t("common:filterAudioLanguage")} value={words.audio} onPress={() => setPage("audio")} /> : null}
          {languages?.subtitle.length ? <Row title={t("common:filterSubtitleLanguage")} value={words.subtitles} onPress={() => setPage("subtitles")} /> : null}
          {platforms.length > 0 ? <Row title={t("common:platforms")} value={words.platforms} onPress={() => setPage("platforms")} /> : null}
          <Row title={t("common:sortYear")} value={words.years} onPress={() => setPage("years")} />
          <Row title={t("common:ratingMin")} value={words.rating} onPress={() => setPage("rating")} />
          {favorites ? <SwitchRow title={t("library:onlyFavorites")} on={state.isFavorite} onChange={(value) => apply({ kind: "setIsFavorite", value })} /> : null}
        </Lines>
      </View>
    </SheetScroll>
    {/* Le pied reste sous le pouce, si longs que soient les genres. */}
    <Gutter style={st.foot}>
      <Button onPress={() => apply({ kind: "reset" }, { kind: "setSortBy", value: state.sortBy }, { kind: "setSortOrder", value: state.sortOrder })}>{t("common:resetFilters")}</Button>
      <Button kind="action" busy={count === null} onPress={onClose} style={st.grow}>
        {count === null ? t("common:sortAndFilter") : t("common:showResultsCount", counted(count))}
      </Button>
    </Gutter>
    </>
  );
}

/** Un réglage et ses choix. */
export function Block({ title, children }: { title: string; children: ReactNode }) {
  return (
    <View style={st.block}>
      <Txt kind="note" tone="ink3" style={st.name}>{title}</Txt>
      {children}
    </View>
  );
}

function Group({ title, children }: { title: string; children: ReactNode }) {
  return <Block title={title}><View style={st.chips}>{children}</View></Block>;
}

const st = StyleSheet.create({
  about: { marginTop: 6 },
  block: { marginTop: 20 },
  name: { marginBottom: 8 },
  chips: { flexDirection: "row", flexWrap: "wrap", gap: 8 },
  panel: { marginTop: 22 },
  content: { paddingBottom: 10 },
  foot: { flexDirection: "row", gap: 10, paddingTop: 10, paddingBottom: 8 },
  grow: { flex: 1 },
});
