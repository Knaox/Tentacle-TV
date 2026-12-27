import { memo, useState } from "react";
import { StyleSheet, View } from "react-native";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { Button, Gutter, Icon, Press, Txt, useSkin } from "@/kit";
import { KIND_KEY } from "../affinity/affinityWords";
import { enterRoom } from "../session/enterRoom";
import { askAffinity, doInRoom } from "../session/roomDoor";
import { openAffinityPage, openHall } from "../session/roomPaths";
import { setRoomSheet } from "../session/roomSheets";
import { useAffinityView, useRoomSession } from "../session/roomStore";
import { homeStripKind, type HomeStripKind } from "./homeStripModel";

interface Line {
  text: string;
  action: string;
  act: () => void;
  /** Toucher la ligne ailleurs que son bouton. */
  open?: () => void;
  dismiss?: () => void;
}

/** La soirée, à l'accueil : une ligne et son geste. Rien quand il n'y a ni groupe, ni invitation. */
export const WtHomeStrip = memo(function WtHomeStrip() {
  const { t } = useTranslation("watchTogether");
  const { styles } = useSkin();
  const session = useRoomSession();
  const pill = useAffinityView()?.pill ?? null;
  const [hidden, setHidden] = useState<string | null>(null);
  const group = session?.elsewhere?.groupId ?? null;
  const kind = homeStripKind(session, pill, group !== null && group === hidden);
  if (!kind || !session) return null;
  const label = session.elsewhereLabel;
  const lines: Record<HomeStripKind, Line> = {
    affinity: {
      text: pill ? t("affinityPillInvite", { name: session.places.find((place) => place.userId === pill.startedBy)?.name ?? "", kind: t(KIND_KEY[pill.kind]) }) : "", action: t("affinityJoin"),
      act: openAffinityPage, dismiss: () => void askAffinity({ type: "pillDismiss" }),
    },
    playing: { text: t("groupPlaybackActive"), action: t("rejoin"), act: () => void doInRoom({ type: "sessionJoinPlayback" }), open: openHall },
    group: { text: t("yourGroup"), action: t("openRoom"), act: openHall },
    invites: { text: t("invitations"), action: String(session.invites.length), act: () => setRoomSheet("inbox") },
    elsewhere: {
      text: label ? t(label.key, label.params) : "", action: t("elsewhereJoinHere"),
      act: () => void enterRoom({ type: "sessionJoinHere" }, "elsewhereJoinFailed"), dismiss: () => setHidden(group),
    },
  };
  const { text, action, act, open = act, dismiss } = lines[kind];
  return (
    <Gutter style={st.wrap}>
      <View style={st.strip} testID={`wt-home-${kind}`}>
        <Animated.View style={[StyleSheet.absoluteFill, st.plate, styles.fill.bg1]} />
        <Press label={text} onPress={open} scale={0.985} style={st.main}>
          <Icon name="users_three-regular" size={22} tone="key" />
          <Txt kind="row" lines={2} style={st.text}>{text}</Txt>
        </Press>
        <Button size="small" onPress={act} testID="wt-home-action">{action}</Button>
        {dismiss ? <Press label={t("affinityDismiss")} onPress={dismiss} style={st.dismiss}><Icon name="x-bold" size={14} tone="ink3" /></Press> : null}
      </View>
    </Gutter>
  );
});

const st = StyleSheet.create({
  wrap: { paddingTop: 14 },
  strip: { flexDirection: "row", alignItems: "center", minHeight: 60, maxWidth: 640, paddingLeft: 18, paddingRight: 12, gap: 8 },
  plate: { borderRadius: 22, borderCurve: "continuous" },
  main: { flex: 1, minHeight: 60, flexDirection: "row", alignItems: "center", gap: 14 },
  text: { flex: 1 },
  dismiss: { width: 36, height: 44, alignItems: "center", justifyContent: "center" },
});
