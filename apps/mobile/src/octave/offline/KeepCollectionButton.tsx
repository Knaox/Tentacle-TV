/**
 * Octave (mobile) — garder un album, une playlist ou les titres likés ENTIERS sur ce téléphone, depuis leur tête. Un rond, une
 * seule place qui change d'état : « garder » ; l'anneau qui se remplit (le toucher ouvre « Sur cet appareil ») ; gardé, ou en
 * défaut : un menu (les titres qui manquent, réessayer, retirer), jamais un retrait au premier toucher. Rien sans le droit, rien
 * pour une session de profil, rien sans `offline.music`.
 */
import { memo, useRef, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { Press, RoundButton, useSkin } from "@/kit";
import { Menu } from "@/kit/shell";
import Animated from "react-native-reanimated";
import { useOctaveNav } from "../pages/env/nav";
import { useOfflineSurface } from "./musicOfflineContext";
import { ProgressRing } from "./ProgressRing";
import { useKeepGestures } from "./useKeepGestures";
import { useKeptButton } from "./useKeptButton";

export interface KeepCollectionButtonProps {
  kind: "album" | "playlist";
  /** Comme le bureau : `jf:<id>` d'une playlist de la bibliothèque, l'identifiant d'une d'extension, la clé d'un album. */
  collectionKey: string;
  title: string;
  subtitle?: string | null;
  tracks: readonly MusicTrack[];
  /** Les titres likés : leurs libellés à eux (la collection reste une `playlist`). */
  liked?: boolean;
}

export const KeepCollectionButton = memo(function KeepCollectionButton(props: KeepCollectionButtonProps) {
  const surface = useOfflineSurface();
  if (!surface.visible || props.tracks.length === 0) return null;
  return <KeepButton {...props} />;
});

function KeepButton({ kind, collectionKey, title, subtitle = null, tracks, liked = false }: KeepCollectionButtonProps) {
  const { t } = useTranslation("musicOffline");
  const gestures = useKeepGestures();
  const nav = useOctaveNav();
  const anchor = useRef<View>(null);
  const [open, setOpen] = useState(false);
  const wholeKey = `${kind}:${collectionKey}`;
  const button = useKeptButton(wholeKey, tracks);
  if (!button) return null;
  const { phase, done, total, fraction, keepable, missing } = button;
  const collection = { key: wholeKey, kind, title, subtitle, trackKeys: tracks.map((track) => track.key) };
  const names = liked ? (["keepLiked", "removeLiked"] as const) : kind === "album" ? (["keepAlbum", "removeAlbum"] as const) : (["keepPlaylist", "removePlaylist"] as const);

  if (phase === "none") return keepable ? <RoundButton icon="arrow_line_down-regular" label={t(names[0])} onPress={() => void gestures.keep(tracks, collection)} /> : null;
  if (phase === "progress") return <Ring fraction={fraction} label={t("progress", { done, total })} hint={t("progressOpen")} onPress={nav.device} />;

  const failed = phase === "failed";
  return (
    <>
      <RoundButton ref={anchor} icon={failed ? "warning-bold" : "check_circle-fill"} label={t(failed ? "failed" : "kept")} onPress={() => setOpen(true)} />
      <Menu
        anchor={anchor} visible={open} onClose={() => setOpen(false)} title={t("keptCount", { count: done })}
        items={[
          // Un titre retiré, ou arrivé dans la playlist depuis : la collection n'est plus entière sur l'appareil.
          ...(missing > 0 ? [{ key: "missing", icon: "arrow_line_down-regular" as const, title: t("keepMissing", { count: missing }), onPress: () => void gestures.keep(tracks, collection, true) }] : []),
          ...(failed && keepable ? [{ key: "retry", icon: "arrow_clockwise-bold" as const, title: t("retry"), onPress: () => void gestures.keep(tracks, collection) }] : []),
          // Retirer la collection n'emporte pas ce qu'un autre album, une autre playlist ou un geste retient encore.
          { key: "remove", icon: "trash-regular", danger: true, title: t(names[1]), onPress: () => void gestures.remove({ collection: wholeKey }) },
        ]}
      />
    </>
  );
}

function Ring({ fraction, label, hint, onPress }: { fraction: number; label: string; hint: string; onPress: () => void }) {
  const { styles } = useSkin();
  return (
    <Press label={label} hint={hint} onPress={onPress} style={st.round}>
      <Animated.View style={[StyleSheet.absoluteFill, st.fill, styles.fill.fill2]} />
      <ProgressRing fraction={fraction} size={26} stroke={3} />
    </Press>
  );
}

const st = StyleSheet.create({
  round: { width: 50, height: 50, alignItems: "center", justifyContent: "center" },
  fill: { borderRadius: 25 },
});
