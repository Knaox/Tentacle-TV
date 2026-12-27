/**
 * LE CADRE d'une page d'Octave : sa peau (celle de sa pochette, ou celle du profil), son fond, et ce que la coquille doit savoir
 * d'elle. Ce qui défile est à la page : `MusicScroll` pour peu de contenu, `MusicList` pour une longue liste.
 */
import { memo, type ReactElement, type ReactNode } from "react";
import { Platform, StyleSheet, type FlatListProps, type RefreshControlProps } from "react-native";
import Animated from "react-native-reanimated";
import { SkinProvider, useGutters, useSkin, type SkinFace } from "@/kit";
import { PullGuard } from "@/kit/navigation/PullGuard";
import { useSceneEdge } from "@/kit/navigation/useSceneEdge";
import { usePageHeadRoom, useShellInsets } from "@/kit/shell";
import { clipsOffscreenCells } from "../../layout/listClipping";
import type { OctavePageScroll } from "../../layout/useOctavePageScroll";
import { usePageMetrics } from "./pageStyle";

export function MusicPage({ face, children }: { face?: SkinFace; children: ReactNode }) {
  return <SkinProvider face={face}><Ground />{children}</SkinProvider>;
}

const Ground = memo(function Ground() {
  const { styles } = useSkin();
  // Aucune image en haut : l'heure et l'en-tête restent à l'encre de la page.
  useSceneEdge();
  return <Animated.View pointerEvents="none" style={[StyleSheet.absoluteFill, styles.fill.bg]} />;
});

/** Où commence le contenu : sous l'en-tête d'une racine (`root`), ou sous le retour d'une page empilée. */
export function usePageRoom(root: boolean): { paddingTop: number; paddingBottom: number; paddingLeft: number; paddingRight: number } {
  const stacked = usePageHeadRoom();
  const { top } = useShellInsets();
  const { bottomInset } = usePageMetrics();
  const { left, right } = useGutters();
  return { paddingTop: root ? top : stacked, paddingBottom: bottomInset, paddingLeft: left, paddingRight: right };
}

interface ScrollProps {
  page: OctavePageScroll;
  root?: boolean;
  refreshControl?: ReactElement<RefreshControlProps>;
  children: ReactNode;
}

export function MusicScroll({ page, root = false, refreshControl, children }: ScrollProps) {
  return (
    <PullGuard>
      <Animated.ScrollView
        ref={page.ref} {...page.scrollProps} refreshControl={refreshControl}
        showsVerticalScrollIndicator={false} keyboardShouldPersistTaps="handled" keyboardDismissMode="on-drag"
        contentContainerStyle={usePageRoom(root)}
      >
        {children}
      </Animated.ScrollView>
    </PullGuard>
  );
}

type ListProps<T> = Omit<FlatListProps<T>, "onScroll" | "contentContainerStyle" | "scrollEventThrottle"> & {
  page: OctavePageScroll;
  root?: boolean;
  /** Une barre de plus au-dessus du bas (la sélection). */
  extraBottom?: number;
};

/** Une longue liste : ne monte que ce qui se voit. Ses rangées vivent entre les marges de la page. */
export function MusicList<T>({ page, root = false, extraBottom = 0, ...list }: ListProps<T>) {
  const room = usePageRoom(root);
  return (
    <PullGuard>
      <Animated.FlatList
        initialNumToRender={12} windowSize={9} removeClippedSubviews={clipsOffscreenCells(Platform.OS)}
        showsVerticalScrollIndicator={false} keyboardShouldPersistTaps="handled" keyboardDismissMode="on-drag"
        {...(list as object as Record<string, unknown>)}
        data={list.data} renderItem={list.renderItem}
        ref={page.ref as never} {...page.scrollProps}
        contentContainerStyle={{ ...room, paddingBottom: room.paddingBottom + extraBottom }}
      />
    </PullGuard>
  );
}
