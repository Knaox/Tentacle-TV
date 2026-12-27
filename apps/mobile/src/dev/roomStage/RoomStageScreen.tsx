/** Les états de la soirée, posés dans le magasin : `/dev/room?state=hall`. Développement seulement. */
import { useEffect } from "react";
import { LogBox, View } from "react-native";
import { useLocalSearchParams } from "expo-router";
import { ChatSheet } from "@/watchTogether/chat/ChatSheet";
import { AffinityScreen } from "@/watchTogether/affinity/AffinityScreen";
import { HallScreen } from "@/watchTogether/hall/HallScreen";
import { InboxSheet } from "@/watchTogether/invite/InboxSheet";
import { SkinProvider, GRAPHITE } from "@/kit";
import { RoomFrame, RoomLayers, useFilmPlace, type RoomChrome } from "@/watchTogether/player";
import { usePlayerLayout } from "@/player/screen/screenTokens";
import { showRoom } from "@/watchTogether/session/roomStore";
import { useState } from "react";
import { Image } from "expo-image";
import { roomState, FILM_PICTURE } from "./roomStates";

LogBox.ignoreAllLogs();

export function RoomStageScreen() {
  const { state = "hall" } = useLocalSearchParams<{ state?: string }>();
  const views = roomState(state);
  showRoomOnce(views);
  useEffect(() => {
    // Le moteur redit la sienne : celle-ci tient.
    const timer = setInterval(() => showRoom(views), 400);
    return () => clearInterval(timer);
  }, [views]);
  if (state.startsWith("film")) return <SkinProvider face={GRAPHITE} mode="dark"><Film state={state} /></SkinProvider>;
  if (views.affinity?.open) return <AffinityScreen />;
  return (
    <>
      <HallScreen />
      {state === "chat" || state === "quiet" ? <SkinProvider><ChatSheet visible onClose={noop} /></SkinProvider> : null}
      {state === "inbox" ? <SkinProvider><InboxSheet visible invites={views.session?.invites ?? []} onClose={noop} /></SkinProvider> : null}
    </>
  );
}

let shown: object | null = null;
function showRoomOnce(views: ReturnType<typeof roomState>): void {
  if (shown === views) return;
  shown = views;
  showRoom(views);
}

function Film({ state }: { state: string }) {
  const [open, setOpen] = useState(state !== "film");
  const [tab, setTab] = useState<RoomChrome["tab"]>(state === "filmPeople" ? "people" : "chat");
  const chrome: RoomChrome = { active: true, open, close: () => setOpen(false), tab, setTab, tool: null };
  const layout = usePlayerLayout(useFilmPlace(open));
  return (
    <RoomFrame chrome={chrome}>
      <View style={{ flex: 1, backgroundColor: "#000" }}>
        <Image source={FILM_PICTURE} style={{ flex: 1 }} contentFit="contain" />
        <RoomLayers chrome={chrome} layout={layout} controls={false} />
      </View>
    </RoomFrame>
  );
}

const noop = () => undefined;
