/**
 * Les onglets côté films, dits par l'app et non par une liste figée : une page d'extension à montrer, et
 * l'onglet des extensions paraît (un plugin : son nom) ; aucune (connexion directe, serveur sans extension),
 * et il n'en reste que quatre ; hors ligne, deux.
 */
import { useCallback, useMemo } from "react";
import { useRouter, type Href } from "expo-router";
import { Feather } from "@expo/vector-icons";
import { useTranslation } from "react-i18next";
import { profilePhotoUrl } from "@/auth/storedUser";
import { useStoredUser } from "@/auth/useStoredUser";
import { useExtensionNav } from "@/components/extensions/useExtensionNav";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { useJellyfinBase } from "@/session/useAppSession";
import { Face } from "../components/Face";
import { Icon, type IconName } from "../icons/Icon";
import { useSkin } from "../theme";
import { setNextHow } from "../navigation/nextTransition";
import { tabAgain } from "./shellStore";
import type { ShellTab, ShellTabs } from "./shellTypes";

export const FILM_ROOTS = { index: "/", "for-you": "/for-you", libraries: "/libraries", extensions: "/extensions", profile: "/profile" } as const;
export type FilmTab = keyof typeof FILM_ROOTS;

const glyph = (rest: IconName, on: IconName) => (active: boolean, size: number, lit: "key" | "ink" = "key") => (
  <Icon name={active ? on : rest} size={size} tone={active ? lit : "ink2"} />
);

/** Aller à une racine : ce qui était empilé dessus fond, il ne se range pas dans une carte d'un autre onglet. */
export function useGoToRoot(): (href: Href) => void {
  const router = useRouter();
  return useCallback((href: Href) => {
    if (router.canDismiss()) {
      setNextHow("fade");
      router.dismissAll();
    }
    router.navigate(href);
  }, [router]);
}

/** `current` : l'onglet de la coquille ; `stacked` : une page est ouverte par-dessus. */
export function useFilmTabs(current: string, stacked: boolean) {
  const { t } = useTranslation("nav");
  const { t: to } = useTranslation("offline");
  const { t: ts } = useTranslation("search");
  const router = useRouter();
  const go = useGoToRoot();
  const offline = useOfflineMode();
  const nav = useExtensionNav();
  const { visible: hasExtensions, multiPlugin } = nav.ext;
  const { label: extensionLabel, icon: extensionIcon, count: extensionCount, listeners } = nav;

  const press = useCallback((key: FilmTab) => {
    if (key === "extensions" && multiPlugin) {
      listeners.tabPress({ preventDefault: () => undefined });
      return;
    }
    if (key === current && !stacked) tabAgain();
    else go(FILM_ROOTS[key] as Href);
  }, [current, stacked, go, multiPlugin, listeners]);

  const tabs = useMemo<ShellTab[]>(() => {
    const all: (ShellTab | null)[] = [
      {
        key: "index", label: offline ? to("tabOnDevice") : t("home"), onPress: () => press("index"),
        icon: offline ? glyph("device_mobile-regular", "device_mobile-regular") : glyph("house-regular", "house-fill"),
      },
      offline ? null : { key: "for-you", label: t("forYou"), icon: glyph("sparkle-regular", "sparkle-fill"), onPress: () => press("for-you") },
      offline ? null : { key: "libraries", label: t("library"), icon: glyph("film_strip-regular", "film_strip-fill"), onPress: () => press("libraries") },
      offline || !hasExtensions ? null : {
        key: "extensions", label: extensionLabel, borrowed: !multiPlugin, count: extensionCount, onPress: () => press("extensions"), onLongPress: listeners.tabLongPress, opens: multiPlugin,
        icon: multiPlugin
          ? glyph("puzzle_piece-regular", "puzzle_piece-fill")
          : (active, size, lit = "key") => <ExtensionGlyph name={extensionIcon} tone={active ? lit : "ink2"} size={size} />,
      },
      { key: "profile", label: t("me"), face: true, icon: (active) => <MyFace active={active} size={FACE} gap={0} />, onPress: () => press("profile") },
    ];
    return all.filter((tab): tab is ShellTab => tab !== null);
  }, [offline, t, to, hasExtensions, extensionLabel, extensionIcon, extensionCount, multiPlugin, listeners, press]);

  const openSearch = useCallback(() => router.push("/search"), [router]);
  const shell = useMemo<ShellTabs>(() => ({
    // Hors ligne, rien à chercher ailleurs qu'ici : l'accueil de l'appareil a son champ.
    tabs, active: current, openSearch: offline ? undefined : openSearch, searchLabel: t("search"), searchHint: ts("launcher"),
  }), [tabs, current, offline, openSearch, t, ts]);
  return { shell, nav, offline };
}

/** L'icône que l'extension a choisie : celle de son manifeste. */
export function ExtensionGlyph({ name, tone, size }: { name: keyof typeof Feather.glyphMap; tone: "key" | "ink" | "ink2"; size: number }) {
  const { color } = useSkin();
  return <Feather name={name} size={size - 1} color={color(tone)} />;
}

/** Dans la barre : aussi grand que son mot le permet, le liseré au plus près. À 24, avec son écart, il paraissait écrasé par les icônes. */
const FACE = 28;

/** Mon visage : celui du profil en cours. */
export function MyFace({ active, size = 24, gap }: { active: boolean; size?: number; gap?: number }) {
  const jellyfinBase = useJellyfinBase();
  const user = useStoredUser();
  const photo = user ? profilePhotoUrl(jellyfinBase, user.Id, user.PrimaryImageTag) : null;
  return <Face picture={photo} name={user?.Name ?? ""} size={size} selected={active} gap={gap} />;
}
