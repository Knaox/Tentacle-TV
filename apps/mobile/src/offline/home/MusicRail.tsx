import { memo, useCallback, useMemo } from "react";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import type { KeptMusicCollection } from "@tentacle-tv/core/generated/octave/KeptMusicCollection";
import type { OfflineMusicKept } from "@tentacle-tv/core/generated/OfflineMusicKept";
import { Picture, Press, Rail, Section, Txt, useKitSize } from "@/kit";
import { resourceUri } from "../engine/deviceFiles";

const KEPT = { domain: "offline", type: "musicList" } as const;

interface Shown {
  collection: KeptMusicCollection;
  cover: string | null;
}

/** La pochette d'un album ou d'une playlist : celle de son premier titre gardé qui en a une. */
function shownOf({ collections, tracks }: OfflineMusicKept): Shown[] {
  const covers = new Map(tracks.map((track) => [track.trackKey, track.coverRel] as const));
  return collections
    .filter((collection) => collection.kind !== "track")
    .map((collection) => {
      const rel = collection.trackKeys.map((key) => covers.get(key)).find((cover) => cover != null);
      return { collection, cover: rel ? resourceUri(rel) : null };
    });
}

/** « Votre musique » : les albums et les playlists gardés. Un appui mène à l'étagère d'Octave. */
export const MusicRail = memo(function MusicRail() {
  const { t } = useTranslation("offline");
  const router = useRouter();
  const { pad } = useKitSize();
  const kept = useCoreQuery(KEPT, { select: shownOf });
  const width = pad ? 160 : 132;
  const shown = useMemo(() => kept.data ?? [], [kept.data]);
  const render = useCallback(({ collection, cover }: Shown) => (
    <Press label={[collection.title, collection.subtitle].filter(Boolean).join(", ")} onPress={() => router.push("/octave/device")} style={{ width }}>
      <Picture shape="square" source={cover} name={collection.title} icon="music_notes-regular" />
      <Txt kind="card" lines={1} style={{ marginTop: 8 }}>{collection.title}</Txt>
      {collection.subtitle ? <Txt kind="cardNote" tone="ink3" lines={1}>{collection.subtitle}</Txt> : null}
    </Press>
  ), [router, width]);
  if (shown.length === 0) return null;
  return <Section title={t("homeMusic")}><Rail items={shown} keyOf={(one) => one.collection.key} render={render} itemWidth={width} /></Section>;
});
