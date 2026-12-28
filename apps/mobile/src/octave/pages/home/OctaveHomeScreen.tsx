/**
 * Octave mobile — l'ACCUEIL, le même que le bureau : le mot d'accueil, ce qu'on vient d'écouter, vos playlists favorites, les mixes du jour et
 * les albums du moment, les ambiances, puis les étagères. Une requête (l'accueil du cœur, gardée en cache), tirer pour rafraîchir ;
 * l'attente a la forme de la page, un accueil vide dit quoi faire.
 */
import { useCallback, useState } from "react";
import { RefreshControl } from "react-native";
import { useTranslation } from "react-i18next";
import { useMusicHome } from "@tentacle-tv/api-client";
import { isHomeEmpty } from "@tentacle-tv/shared/octave";
import { Button, useSettledColor } from "@/kit";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { useOctavePageScroll } from "../../layout/useOctavePageScroll";
import { useOfflineSurface } from "../../offline/musicOfflineContext";
import { OctaveDeviceScreen } from "../../offline/OctaveDeviceScreen";
import { AlbumWarmupProvider, useAlbumWarmupPage } from "../env/albumWarmupScope";
import { useOctaveNav } from "../env/nav";
import { MusicHead } from "../ui/MusicHead";
import { MusicPage, MusicScroll } from "../ui/MusicPage";
import { ShelfSkeleton } from "../ui/Shelf";
import { EmptyState, ErrorState } from "../ui/ViewStates";
import { FavoritePlaylistsShelf } from "./FavoritePlaylistsShelf";
import { HomeGreeting } from "./HomeGreeting";
import { ForYouTop, HomeShelves } from "./HomeSections";
import { MoodsGrid } from "./MoodsGrid";
import { QuickPicks } from "./QuickPicks";

/** Hors ligne, l'accueil est la musique GARDÉE sur cet appareil, la seule qu'il sait servir. Hors de la portée (un profil) : il le dit. */
export function OctaveHomeScreen() {
  return useOfflineMode() ? <OfflineHome /> : <OnlineHome />;
}

const NO_PARAMS = {};

function OfflineHome() {
  const { t } = useTranslation("musicOffline");
  const surface = useOfflineSurface();
  const page = useOctavePageScroll();
  if (surface.visible) return <OctaveDeviceScreen params={NO_PARAMS} asHome />;
  return (
    <MusicPage>
      <MusicScroll page={page} root><EmptyState icon="wifi_slash-regular" title={t("home.noSurfaceTitle")} hint={t("home.noSurfaceHint")} /></MusicScroll>
      <MusicHead page={page} title={t("home.title")} />
    </MusicPage>
  );
}

function OnlineHome() {
  const { t } = useTranslation("music");
  const warm = useAlbumWarmupPage();
  const page = useOctavePageScroll(warm.motion);
  const nav = useOctaveNav();
  const home = useMusicHome();
  const { data, refetch } = home;
  const reload = useCallback(() => refetch(), [refetch]);
  return (
    <AlbumWarmupProvider scope={warm.scope}>
      <MusicPage>
        <Refreshing onRefresh={reload}>
          {(refreshControl) => (
            <MusicScroll page={page} root refreshControl={refreshControl}>
              <HomeGreeting lastArtist={data?.recentlyPlayed[0]?.artists[0]?.name ?? null} />
              {home.isError && !data ? <ErrorState onRetry={() => void refetch()} /> : null}
              {home.isPending ? <><ShelfSkeleton /><ShelfSkeleton /></> : null}
              {data && isHomeEmpty(data) ? (
                <EmptyState icon="music_notes-regular" title={t("views.homeEmptyTitle")} hint={t("views.homeEmptyHint")} action={<Button kind="action" icon="magnifying_glass-regular" onPress={() => nav.search()}>{t("views.findMusic")}</Button>} />
              ) : null}
              {data && data.recentlyPlayed.length > 0 ? <QuickPicks tracks={data.recentlyPlayed} /> : null}
              <FavoritePlaylistsShelf />
              {data ? <ForYouTop home={data} /> : null}
              <MoodsGrid title={t("moods.shelf")} />
              {data ? <HomeShelves home={data} /> : null}
            </MusicScroll>
          )}
        </Refreshing>
        <MusicHead page={page} title={t("nav.home")} />
      </MusicPage>
    </AlbumWarmupProvider>
  );
}

/** Tirer pour rafraîchir, à la couleur de la page. */
function Refreshing({ onRefresh, children }: { onRefresh: () => Promise<unknown>; children: (control: React.ReactElement<React.ComponentProps<typeof RefreshControl>>) => React.ReactElement }) {
  const tint = useSettledColor("key");
  const [on, setOn] = useState(false);
  const run = useCallback(() => {
    setOn(true);
    void onRefresh().catch(() => undefined).finally(() => setOn(false));
  }, [onRefresh]);
  return children(<RefreshControl refreshing={on} onRefresh={run} tintColor={tint} colors={[tint]} />);
}
