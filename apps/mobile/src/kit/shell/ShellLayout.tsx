/**
 * La coquille, autour de la pile : la barre du bas sur téléphone, la colonne sur tablette, et ce qui
 * flotte au-dessus de tout (feuilles, avis). Elle lit l'écran regardé dans l'état de la pile et rien
 * d'autre : ouvrir un film depuis une notification la met au bon endroit comme un appui.
 */
import { useEffect, useMemo, type ReactElement, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { usePathname } from "expo-router";
import { wakeGlass } from "../../../modules/glass-sense";
import { ExtensionPicker } from "@/components/extensions/ExtensionPicker";
import type { MotionStackOptions, MotionStackState } from "../navigation/motionTypes";
import { SkinProvider, useKitSize } from "../theme";
import { TabBar } from "./bar/TabBar";
import { SideColumn } from "./column/SideColumn";
import { useFilmColumn } from "./column/useFilmColumn";
import { SheetHost } from "./sheet/SheetHost";
import { shellRootOf } from "./shellRoot";
import { setShell, useShell } from "./shellStore";
import { PagesUnder } from "./PagesUnder";
import { ToastLane } from "./ToastLane";
import { useKeptColumn } from "./useAsLastTime";
import { useFilmTabs } from "./useFilmTabs";
import { useShellInsets } from "./useShellInsets";

interface ShellLayoutProps {
  state: MotionStackState;
  descriptors: Record<string, { options: object }>;
  children: ReactNode;
}

export function ShellLayout({ state, descriptors, children }: ShellLayoutProps): ReactElement {
  const top = state.routes[state.index] ?? state.routes[0];
  const options = (descriptors[top.key]?.options ?? {}) as MotionStackOptions;
  const chrome = options.chrome ?? "bar";
  const root = shellRootOf(state);
  const pathname = usePathname();
  useKeptColumn();
  const insets = useShellInsets();

  // Un nouvel écran arrive toujours avec sa barre dépliée, et la colonne refermée.
  useEffect(() => {
    setShell({ folded: false, columnOpen: false });
    wakeGlass();
  }, [pathname]);

  return (
    <View style={st.fill}>
      <PagesUnder sheets>{children}</PagesUnder>
      <SkinProvider place="frame">
        <PagesUnder sheets>
          {root.mode === "music"
            ? <MusicChrome gone={chrome === "none"} />
            : <FilmChrome current={root.tab} stacked={root.stacked} chrome={chrome} />}
        </PagesUnder>
        <SheetHost />
        {root.mode === "music" ? <MusicFrame><ToastLane left={insets.left} /></MusicFrame> : <ToastLane left={insets.left} />}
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
  return (
    <MusicFrame>
      {pad && column
        ? <SideColumn mode="music" gone={gone} sections={column.sections} foot={column.foot} />
        : <TabBar shell={music.tabs} searching={music.tabs.searching ?? false} music gone={gone} />}
    </MusicFrame>
  );
}

/** Ce qui flotte sur les pages d'Octave porte son apparence, qui peut n'être pas celle de l'app. */
function MusicFrame({ children }: { children: ReactNode }) {
  const Appearance = useShell((s) => s.music?.Appearance);
  return Appearance ? <Appearance><SkinProvider place="frame">{children}</SkinProvider></Appearance> : children;
}

const st = StyleSheet.create({ fill: { flex: 1 } });
