import { memo, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { WtInvite } from "@tentacle-tv/core/generated/WtInvite";
import { Button, ButtonRow, Face, Txt } from "@/kit";
import { enterRoom } from "../session/enterRoom";
import { doInRoom } from "../session/roomDoor";

/** Une invitation reçue : qui, pour voir quoi, et les deux réponses. Accepter mène à la salle, ou droit au film s'il joue. */
export const InviteCard = memo(function InviteCard({ invite, onAnswered }: { invite: WtInvite; onAnswered?: () => void }) {
  const { t } = useTranslation("watchTogether");
  const [answering, setAnswering] = useState<"yes" | "no" | null>(null);
  const { inviteId, fromUsername: name, itemName: title } = invite;
  const answer = async (accept: boolean) => {
    setAnswering(accept ? "yes" : "no");
    const intent = { type: "sessionRespond", inviteId, accept } as const;
    const done = await (accept ? enterRoom(intent, "inviteExpired") : doInRoom(intent, "inviteExpired"));
    setAnswering(null);
    if (done) onAnswered?.();
  };
  return (
    <View style={st.card}>
      <View style={st.head}>
        <Face name={name} size={46} />
        <Txt kind="row" style={st.words}>{title ? t("invitedByWithItem", { name, title }) : t("invitedBy", { name })}</Txt>
      </View>
      <ButtonRow>
        <Button onPress={() => void answer(false)} busy={answering === "no"} disabled={answering === "yes"}>{t("decline")}</Button>
        <Button kind="action" onPress={() => void answer(true)} busy={answering === "yes"} disabled={answering === "no"}>{t("accept")}</Button>
      </ButtonRow>
    </View>
  );
});

const st = StyleSheet.create({
  card: { gap: 14, paddingVertical: 14 },
  head: { flexDirection: "row", alignItems: "center", gap: 14 },
  words: { flex: 1 },
});
