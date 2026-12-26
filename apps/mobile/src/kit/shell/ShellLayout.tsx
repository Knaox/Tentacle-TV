/**
 * La coquille, autour de la pile : la barre du bas sur téléphone, la colonne sur tablette, et ce qui
 * flotte au-dessus de tout (feuilles, avis). Elle lit l'écran regardé dans l'état de la pile et rien
 * d'autre : ouvrir un film depuis une notification la met au bon endroit comme un appui.
 */
import { useEffect, useMemo, type ReactElement, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { usePathname } from "expo-router";
import { ExtensionPicker } from "@/components/extensions/ExtensionPicker";
import type { MotionStackOptions, MotionStackState } from "../navigation/motionTypes";
import { setPictureOrigin } from "../components/origin";
import { Origin } from "../navigation/Origin";
import { SkinProvider, useKitSize } from "../theme";
import { TabBar } from "./bar/TabBar";
import { SideColumn } from "./column/SideColumn";
import { useFilmColumn } from "./column/useFilmColumn";
import { SheetHost } from "./sheet/SheetHost";
import { setShell, useShell } from "./shellStore";
import { ToastLane } from "./ToastLane";
import { useFilmTabs } from "./useFilmTabs";
import { useShellInsets } from "./useShellInsets";

// Toute image du kit qui dit de quelle fiche elle est l'affiche en devient le départ.
setPictureOrigin(Origin);

interface ShellLayoutProps {
  state: MotionStackState;
  descriptors: Record<string, { options: object }>;
  children: ReactNode;
}

/** L'onglet de la coquille des films, même quand une page le recouvre. */
function filmTabOf(state: MotionStackState): string {
  const root = state.routes[0];
  const nested = root.state;
  if (root.name !== "(tabs)" || !nested) return "index";
  return nested.routes[nested.index ?? 0]?.name ?? "index";
}

export function ShellLayout({ state, descriptors, children }: ShellLayoutProps): ReactElement {
  const top = state.routes[state.index] ?? state.routes[0];
  const options = (descriptors[top.key]?.options ?? {}) as MotionStackOptions;
  const chrome = options.chrome ?? "bar";
  const music = state.routes[0].name === "octave";
  const pathname = usePathname();
  const insets = useShellInsets();

  // Un nouvel écran arrive toujours avec sa barre dépliée, et la colonne refermée.
  useEffect(() => { setShell({ folded: false, columnOpen: false }); }, [pathname]);

  return (
    <View style={st.fill}>
      {children}
      <SkinProvider>
        {music
          ? <MusicChrome gone={chrome === "none"} />
          : <FilmChrome current={filmTabOf(state)} stacked={state.index > 0} chrome={chrome} />}
        <SheetHost />
        <ToastLane left={insets.left} />
      </SkinProvider>
    </View>
  );
}

function FilmChrome({ current, stacked, chrome }: { current: string; stacked: boolean; chrome: "bar" | "search" | "none" }) {
  const { pad } = useKitSize();
  const films = useFilmTabs(current, stacked);
  const { nav, offline, shell } = films;
  // Quitter la recherche, c'est repartir d'un champ vide.
  useEffect(() => { if (chrome !== "search" && !stacked) setShell({ query: "" }); }, [chrome, stacked]);
  return (
    <>
      {nav.pickerOpen && nav.ext.multiPlugin && !offline ? (
        <ExtensionPicker plugins={nav.ext.plugins} activePluginId={nav.activePluginId} sideNav={pad} onSelect={nav.openPlugin} onClose={nav.closePicker} />
      ) : null}
      {pad ? <FilmColumn films={films} gone={chrome === "none"} /> : <TabBar shell={shell} searching={chrome === "search"} gone={chrome === "none"} />}
    </>
  );
}

function FilmColumn({ films, gone }: { films: ReturnType<typeof useFilmTabs>; gone: boolean }) {
  const column = useFilmColumn(films);
  return <SideColumn mode="films" gone={gone} {...column} />;
}

/** Octave dit lui-même ses onglets : ce qu'un compte y voit dépend de ses droits (`octave/shell`). */
function MusicChrome({ gone }: { gone: boolean }) {
  const { pad } = useKitSize();
  const music = useShell((s) => s.music);
  const column = useMemo(() => music?.column, [music]);
  if (!music) return null;
  const away = gone || music.covered;
  if (pad && column) return <SideColumn mode="music" gone={away} sections={column.sections} foot={column.foot} />;
  return <TabBar shell={music.tabs} searching={false} gone={away} />;
}

const st = StyleSheet.create({ fill: { flex: 1 } });
