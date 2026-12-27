import { StyleSheet } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import type { OfflineMusicKept } from "@tentacle-tv/core/generated/OfflineMusicKept";
import { Button, Gutter, Message } from "@/kit";
import { ScreenScroll } from "@/kit/navigation";
import { MusicRail } from "./MusicRail";
import { StatePanel } from "./StatePanel";

const KEPT = { domain: "offline", type: "musicList" } as const;
/** Ce qui s'écoute sans réseau : les titres arrivés en entier. */
const songsOf = ({ tracks }: OfflineMusicKept): number => tracks.filter((track) => track.status === "complete").length;

/** Combien de musiques s'écoutent sur cet appareil ; `null` : pas encore lu. */
export function useKeptSongs(): number | null {
  const { status, data } = useCoreQuery(KEPT, { select: songsOf });
  return status === "loading" ? null : data ?? 0;
}

/**
 * L'accueil hors ligne quand seule la musique est gardée : pourquoi on est hors ligne, ce qu'il y a à écouter, et le
 * chemin vers Octave. Des titres gardés un par un n'ont pas de pochette dans la rangée : le bouton y mène aussi.
 */
export function MusicOnly({ songs }: { songs: number }) {
  const { t } = useTranslation("offline");
  const router = useRouter();
  return (
    <ScreenScroll belowHeader>
      <Gutter style={st.page}>
        <StatePanel />
        <Message title={t("musicOnlyTitle")} text={t("musicOnlyText", { count: songs })} style={st.message}>
          <Button kind="action" wide icon="music_notes-regular" onPress={() => router.push("/octave/device")}>{t("musicOnlyOpen")}</Button>
        </Message>
        <MusicRail />
      </Gutter>
    </ScreenScroll>
  );
}

const st = StyleSheet.create({
  page: { paddingTop: 12 },
  message: { marginTop: 24, marginBottom: 12 },
});
