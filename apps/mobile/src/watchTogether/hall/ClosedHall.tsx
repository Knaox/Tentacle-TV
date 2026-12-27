import { memo, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { useCoreFeature } from "@tentacle-tv/api-client";
import type { WtSessionView } from "@tentacle-tv/core/generated/WtSessionView";
import { Button, GiantTitle, Lines, Txt, useKitSize } from "@/kit";
import { InviteCard } from "../invite/InviteCard";
import { enterRoom } from "../session/enterRoom";
import { SyncPlayGroups } from "./SyncPlayGroups";

/** LA SALLE FERMÉE : les invitations reçues, un groupe du compte sur un autre appareil, ou en ouvrir un. */
export const ClosedHall = memo(function ClosedHall({ session }: { session: WtSessionView }) {
  const { t } = useTranslation("watchTogether");
  const { pad } = useKitSize();
  const router = useRouter();
  const inDirect = useCoreFeature("watchTogether.syncplay");
  const [busy, setBusy] = useState(false);
  const { elsewhereLabel: elsewhere, mayCreate, invites } = session;
  const enter = async () => {
    setBusy(true);
    await (elsewhere
      ? enterRoom({ type: "sessionJoinHere" }, "elsewhereJoinFailed")
      : enterRoom({ type: "sessionCreate", groupName: t("direct.defaultGroupName", { name: session.selfName ?? "" }) }));
    setBusy(false);
  };
  return (
    <View>
      {invites.length > 0 ? <View style={st.invites}><Lines>{invites.map((invite) => <InviteCard key={invite.inviteId} invite={invite} />)}</Lines></View> : null}
      <GiantTitle size="page" lines={3} max={pad ? 72 : 52}>{elsewhere ? t(elsewhere.key, elsewhere.params) : t("hallTitle")}</GiantTitle>
      <Txt tone="ink2" style={st.words}>{t(elsewhere ? "hallElsewhereHint" : mayCreate ? "hallClosedHint" : "joinOnlyHint")}</Txt>
      <View style={pad ? st.gesturesPad : st.gestures}>
        {elsewhere || mayCreate ? (
          <Button kind={invites.length > 0 ? "plain" : "action"} size="big" wide={!pad} icon={elsewhere ? "device_mobile-regular" : "plus-bold"} busy={busy} onPress={() => void enter()} testID="wt-create">
            {t(elsewhere ? "elsewhereJoinHere" : "createGroup")}
          </Button>
        ) : null}
        {mayCreate && !elsewhere ? <Button wide={!pad} size={pad ? "big" : undefined} onPress={() => router.push("/search")}>{t("hallChoose")}</Button> : null}
      </View>
      {inDirect ? <SyncPlayGroups /> : null}
    </View>
  );
});

const st = StyleSheet.create({
  invites: { marginBottom: 22, maxWidth: 620 },
  words: { marginTop: 10, marginBottom: 20, maxWidth: 520 },
  gestures: { gap: 10 },
  gesturesPad: { flexDirection: "row", flexWrap: "wrap", gap: 10 },
});
