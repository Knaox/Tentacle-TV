import { useCallback, useMemo, useRef } from "react";
import { useTranslation } from "react-i18next";
import { useIsFocused } from "@react-navigation/native";
import { useJellyfinClient, useMyTitles, useSeasons, useTitleGaps } from "@tentacle-tv/api-client";
import { MY_TITLE_STATE_KEYS, seriesTitleKey, type MediaItem, type TitleKey } from "@tentacle-tv/shared";
import { gapTabPress, isAdvancing, seasonTitle } from "@tentacle-tv/tv-core";
import type { MissingSeasonTabModel } from "../../redesign/screens/detail/detailTypes";
import { detailSkin } from "../detail/detailImages";
import { showNotice } from "../overlays/transientNotice";
import { useLiveRefresh } from "./liveRequests";
import { useAppActive } from "./useAppActive";
import type { TitleRequests } from "./useTitleRequests";

/**
 * Les saisons MANQUANTES d'une série, sur sa fiche (garde ouverte) : au bout
 * des pastilles, une par saison que l'extension connaît et que la bibliothèque
 * n'a pas (`titles.gaps`) — un « + » quand elle se demande, son état quand elle
 * l'est déjà.
 *
 * OK sur un « + » ouvre le volet des saisons sur elle, déjà cochée
 * (`openSeasons`) : on y ajoute les autres, puis on demande. OK sur une saison
 * déjà demandée : son état, et l'invite à la suivre sur le téléphone.
 *
 * Une question pour la fiche, et rien pour une série complète : l'extension
 * répond de sa mémoire. Les saisons de la bibliothèque sont celles de la bande
 * (`useSeasons`, même clé, aucune requête de plus) ; tant qu'elles ne sont pas
 * lues, aucune pastille — jamais une saison qu'on a, offerte un instant.
 */

export interface SeriesGapTabs {
  /** Les saisons manquantes ; absent : rien à demander (ou garde fermée). */
  missing: MissingSeasonTabModel[] | undefined;
  /** OK sur l'une d'elles. */
  onRequestSeason: (number: number) => void;
}

const NO_KEYS: TitleKey[] = [];

export function useSeriesGapTabs(requests: TitleRequests | null, item: MediaItem | undefined): SeriesGapTabs {
  const { t } = useTranslation();
  const client = useJellyfinClient();
  const gate = requests?.gate ?? null;
  const series = item?.Type === "Series" ? item : undefined;
  const key = series ? seriesTitleKey(series) : null;
  const keys = useMemo(() => (key ? [key] : NO_KEYS), [key]);
  const open = gate !== null && gate.provider.seasonsPath !== null && key !== null;
  const gaps = useTitleGaps(gate?.provider ?? null, keys, gate?.lang ?? "fr", { enabled: open });
  const { data: seasons } = useSeasons(open ? series?.Id : undefined);
  const { titles: mine } = useMyTitles(gate?.provider ?? null, gate?.lang ?? "fr", { enabled: open });
  const own = key ? mine?.find((title) => title.key === key) : undefined;
  const screenFocused = useIsFocused();
  const appActive = useAppActive();
  const visible = open && screenFocused && appActive;
  useLiveRefresh(gate, visible && own !== undefined && isAdvancing(own.state));

  const missing = useMemo<MissingSeasonTabModel[] | undefined>(() => {
    const list = key && gaps ? gaps.get(key) : undefined;
    if (!list || !seasons) return undefined;
    // Toute saison qui a déjà son onglet — même sans fichier — n'en a pas un second.
    const tabs = new Set(seasons.map((season) => season.IndexNumber).filter((n): n is number => typeof n === "number"));
    const out = list
      .filter((season) => !tabs.has(season.number))
      .map((season): MissingSeasonTabModel => {
        const covered = own !== undefined && (own.seasons === null || own.seasons.includes(season.number));
        const ownLabel = own ? t(MY_TITLE_STATE_KEYS[own.state]) : "";
        return {
          number: season.number,
          label: seasonTitle(t, season.number, season.name),
          requestable: season.requestable && !covered,
          status: covered ? ownLabel : season.requestable ? t("requests:seasonToRequest") : season.badge?.label ?? "",
        };
      });
    return out.length > 0 ? out : undefined;
  }, [key, gaps, seasons, own, t]);

  const latest = useRef(missing);
  latest.current = missing;
  const openSeasons = requests?.openSeasons;
  const onRequestSeason = useCallback((number: number) => {
    const tab = latest.current?.find((season) => season.number === number);
    if (!tab || !openSeasons || !series || !key) return;
    if (gapTabPress(tab) === "noticeState") {
      showNotice({ kind: "info", title: tab.status || t("requests:statePending"), text: t("requests:followOnPhone") });
      return;
    }
    // L'affiche de la bibliothèque : celle que montrent aussitôt les demandes du compte.
    const tag = series.ImageTags?.Primary;
    const imageUrl = tag ? client.getImageUrl(series.Id, "Primary", { width: 342, quality: 85, tag }) : null;
    openSeasons({ key, title: series.Name ?? "", year: series.ProductionYear ?? null, imageUrl }, { seriesId: series.Id, focus: number, skin: detailSkin(series) });
  }, [openSeasons, series, key, client, t]);

  return { missing, onRequestSeason };
}
