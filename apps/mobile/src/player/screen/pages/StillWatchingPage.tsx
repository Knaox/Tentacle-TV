import { memo } from "react";
import { Pressable, StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { PlayerPresence } from "@tentacle-tv/core/generated/PlayerPresence";
import { Button, GiantTitle, Txt } from "@/kit";
import type { PlayerSession } from "../../session/playerSession";
import { DarkButton } from "../chrome/DarkButton";
import type { PlayerLayout } from "../screenTokens";
import { Backdrop } from "./Backdrop";
import { CenterPage } from "./CenterPage";

/** « Vous regardez encore ? », et ce qui suit sans réponse : la lecture en pause, qui attend. Le décor du film derrière, assombri. */
export const StillWatchingPage = memo(function StillWatchingPage({ presence, session, layout, image }: { presence: PlayerPresence; session: PlayerSession; layout: PlayerLayout; image: string | null }) {
  const { t } = useTranslation("player");
  if (presence.kind === "quiet") return null;
  const asking = presence.kind === "asking";
  return (
    <View accessibilityViewIsModal style={StyleSheet.absoluteFill}>
      <Backdrop image={image} />
      {/* Toucher l'écran ailleurs, c'est être là. */}
      {asking ? <Pressable accessible={false} style={StyleSheet.absoluteFill} onPress={() => session.gesture({ kind: "keepWatching" })} /> : null}
      <CenterPage layout={layout} through>
        <GiantTitle size="page" max={56} lines={3} center>{t(asking ? "stillWatching.title" : "stillWatching.pausedTitle")}</GiantTitle>
        <Txt num center color="rgba(255, 255, 255, 0.85)" style={st.text}>
          {asking ? t("mobile.stillWatching", { count: Math.max(1, Math.ceil(presence.remainingMs / 1000)) }) : t("stillWatching.pausedBody")}
        </Txt>
        <Button kind="white" icon="play-fill" onPress={() => session.gesture({ kind: asking ? "keepWatching" : "resume" })}>
          {t(asking ? "stillWatching.continue" : "stillWatching.resume")}
        </Button>
        {asking ? <DarkButton onPress={() => session.gesture({ kind: "pauseNow" })} style={st.second}>{t("stillWatching.pause")}</DarkButton> : null}
      </CenterPage>
    </View>
  );
});

const st = StyleSheet.create({
  text: { marginTop: 12, marginBottom: 24 },
  second: { marginTop: 10 },
});
