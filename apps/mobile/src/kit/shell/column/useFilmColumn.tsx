/** Ce que la colonne montre côté films. Une ligne n'y est que si ce qu'elle ouvre existe ici. */
import { useMemo, type ReactNode } from "react";
import { usePathname, useRouter, type Href } from "expo-router";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import { useStoredUser } from "@/auth/useStoredUser";
import { NotificationBell } from "@/components/NotificationBell";
import { useOfflineActivity } from "@/hooks/offline/useOfflineList";
import { useOfflineVisibility } from "@/hooks/offline/useOfflineVisibility";
import { ConnectivityPill } from "@/offline/ConnectivityPill";
import { DataSaverPill } from "@/offline/DataSaverPill";
import { useConnectivity } from "@/offline/useConnectivity";
import { useDataSaverActive } from "@/offline/useDataSaver";
import { HALL } from "@/watchTogether/session/roomPaths";
import { useRoomSession } from "@/watchTogether/session/roomStore";
import { Icon, type IconName } from "../../icons/Icon";
import { setNextHow } from "../../navigation/nextTransition";
import { ExtensionGlyph, MyFace, type useFilmTabs } from "../useFilmTabs";
import { useAsLastTime } from "../useAsLastTime";
import { isMine } from "../shellRoot";
import { ColumnRow } from "./ColumnRow";
import { useColumnState, type ColumnItem, type ColumnSection } from "./SideColumn";

const glyph = (rest: IconName, on: IconName = rest) => (active: boolean, size: number) => (
  <Icon name={active ? on : rest} size={size} tone={active ? "ink" : "ink2"} />
);

const LIBRARY_ICON: Record<string, (active: boolean, size: number) => ReactNode> = {
  movies: glyph("film_slate-regular", "film_slate-fill"),
  tvshows: glyph("television-regular", "television-fill"),
};
/** La même demande que l'onglet Bibliothèque : une seule réponse, gardée pour l'ouverture. */
const LIBRARIES = { domain: "library", type: "libraries" } as const;
const OTHER_LIBRARY = glyph("film_strip-regular", "film_strip-fill");

/** Une page de la colonne prend la place de la précédente : on ne les empile pas l'une sur l'autre. */
function useOpenPage() {
  const router = useRouter();
  return useMemo(() => (href: Href) => {
    if (router.canDismiss()) router.dismissAll();
    setNextHow("fade");
    router.push(href);
  }, [router]);
}

export function useFilmColumn({ shell, nav, offline }: ReturnType<typeof useFilmTabs>) {
  const { t } = useTranslation("nav");
  const pathname = usePathname();
  const open = useOpenPage();
  const { data: libraries } = useCoreQuery(offline ? null : LIBRARIES);

  const sections = useMemo<ColumnSection[]>(() => {
    const at = (path: string) => pathname === path;
    const tab = (key: string, active: boolean): ColumnItem[] => {
      const found = shell.tabs.find((x) => x.key === key);
      return found ? [{ key, label: found.label, icon: found.icon, on: active, onPress: found.onPress }] : [];
    };
    const page = (key: string, label: string, icon: ColumnItem["icon"], href: string): ColumnItem => ({
      key, label, icon, on: at(href), onPress: () => { if (!at(href)) open(href as Href); },
    });
    const main: ColumnSection = {
      key: "main",
      items: [
        ...(offline ? [] : [{ key: "search", label: shell.searchLabel, icon: glyph("magnifying_glass-regular", "magnifying_glass-fill"), on: at("/search"), onPress: () => { if (!at("/search")) open("/search"); } }]),
        ...tab("index", at("/")),
        ...tab("for-you", at("/for-you")),
        ...(offline ? [] : [
          page("watchlist", t("myList"), glyph("bookmark_simple-regular", "bookmark_simple-fill"), "/watchlist"),
          page("favorites", t("myFavorites"), glyph("heart-regular", "heart-fill"), "/favorites"),
        ]),
      ],
    };
    const shelves: ColumnSection = {
      key: "libraries", title: t("libraries"),
      items: offline ? [] : (libraries ?? []).map((library) => page(
        library.Id, library.Name, LIBRARY_ICON[library.CollectionType?.toLowerCase() ?? ""] ?? OTHER_LIBRARY, `/library/${library.Id}`,
      )),
    };
    const extensions: ColumnSection = {
      key: "extensions", title: t("extensions"),
      items: offline || !nav.ext.visible ? [] : nav.ext.plugins.map((plugin) => ({ plugin, count: nav.countOf(plugin) })).map(({ plugin, count }) => ({
        key: plugin.pluginId, label: plugin.name, count, spokenLabel: count ? `${plugin.name}, ${count}` : undefined,
        // La sienne, celle de son manifeste : colonne repliée, il ne reste qu'elle pour la reconnaître.
        icon: (active, size) => <ExtensionGlyph name={plugin.icon} tone={active ? "ink" : "ink2"} size={size} />,
        on: at("/extensions") && (!nav.ext.multiPlugin || nav.activePluginId === plugin.pluginId),
        onPress: () => nav.openPlugin(plugin),
      })),
    };
    return [main, shelves, extensions].filter((section) => section.items.length > 0);
  }, [pathname, shell, nav, offline, libraries, open, t]);

  const foot = (thin: boolean) => <FilmFoot thin={thin} offline={offline} profile={shell.tabs.find((x) => x.key === "profile")?.onPress} />;
  return { sections, foot, status: useNetworkStatus() };
}

function useNetworkStatus(): ReactNode {
  const { state } = useConnectivity();
  const saver = useDataSaverActive();
  const { thin } = useColumnState();
  if (state === "offline-auto" || state === "offline-manual") return <ConnectivityPill thin={thin} />;
  return saver ? <DataSaverPill thin={thin} /> : null;
}

function FilmFoot({ thin, offline, profile }: { thin: boolean; offline: boolean; profile?: () => void }) {
  const { t } = useTranslation("nav");
  const { t: tw } = useTranslation("watchTogether");
  const { t: tn } = useTranslation("notifications");
  const pathname = usePathname();
  const open = useOpenPage();
  const onDevice = useAsLastTime("onDevice", useOfflineVisibility().visible, offline ? false : undefined);
  const { active } = useOfflineActivity();
  const session = useRoomSession();
  const name = useStoredUser()?.Name ?? "";
  return (
    <>
      {onDevice && !offline ? (
        <ColumnRow thin={thin} label={t("onDevice")} icon={glyph("arrow_line_down-regular")} on={pathname === "/on-device"} busy={active > 0} onPress={() => { if (pathname !== "/on-device") open("/on-device"); }} />
      ) : null}
      {session?.mayJoin && !offline ? (
        <ColumnRow thin={thin} label={tw(session.isInGroup ? "yourGroup" : "watchTogetherAction")} icon={glyph("users_three-regular")} on={pathname === HALL} count={session.invites.length} onPress={() => { if (pathname !== HALL) open(HALL); }} />
      ) : null}
      {offline ? null : (
        <NotificationBell>
          {({ open: show, unread, label }) => (
            <ColumnRow thin={thin} label={tn("title")} spokenLabel={label} icon={glyph("bell-regular", "bell-fill")} count={unread} onPress={show} />
          )}
        </NotificationBell>
      )}
      <ColumnRow thin={thin} label={name || t("me")} spokenLabel={t("me")} icon={(on, size) => <MyFace active={on} size={size + 12} />} on={isMine(pathname)} onPress={() => profile?.()} />
    </>
  );
}
