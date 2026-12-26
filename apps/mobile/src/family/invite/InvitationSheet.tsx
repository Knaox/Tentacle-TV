import { StyleSheet, View } from "react-native";
import type { FamilyInvitationReceived } from "@tentacle-tv/core/generated/FamilyInvitationReceived";
import { Button, ButtonRow, Icon, Title, Txt, type IconName } from "@/kit";
import { Sheet, SheetBody } from "@/kit/shell";
import type { FamilyIntent } from "../askFamily";
import { ProfileFace } from "../face/ProfileFace";
import { useFamilyWords } from "../page/familyWords";
import { useFamilyGesture } from "../page/useFamilyGesture";

interface InvitationSheetProps {
  invitation: FamilyInvitationReceived | null;
  visible: boolean;
  /** Fermer sans répondre vaut « Plus tard ». */
  onLater: (id: string) => void;
  onAnswered: (invitation: FamilyInvitationReceived, joined: boolean) => void;
}

type ReplyIntent = Extract<FamilyIntent, { type: "familyReply" }>;

/** « X vous invite à rejoindre sa famille » : ce qu'accepter implique, puis les trois réponses. */
export function InvitationSheet({ invitation, visible, onLater, onAnswered }: InvitationSheetProps) {
  const { t, day } = useFamilyWords();
  const { run, pending, error } = useFamilyGesture<ReplyIntent>({
    inside: true,
    done: ({ reply }) => (reply === "accept" ? t("familyWeb:poster.accepted", { owner: invitation?.ownerName ?? "" }) : t("familyWeb:poster.declined")),
    onDone: (_, { reply }) => { if (invitation) onAnswered(invitation, reply === "accept"); },
  });
  if (!invitation) return null;
  const { id, ownerName: owner } = invitation;
  const reply = (said: "accept" | "decline") => void run({ domain: "family", type: "familyReply", id, reply: said });
  const later = () => { if (!pending) onLater(id); };
  return (
    <Sheet visible={visible} onClose={later} label={t("familyMobile:posterLabel")}>
      <SheetBody>
        <View style={st.head}>
          <ProfileFace name={owner} photoUrl={invitation.ownerPhotoUrl} size={96} radius={22} />
          <Title size="card" style={st.title}>{t("family:poster.title", { owner })}</Title>
          <Txt kind="note" tone="ink3" center>{t("familyWeb:poster.expires", { date: day(invitation.expiresMs) })}</Txt>
        </View>
        <Fact icon="television-regular" text={t("family:poster.profile", { owner })} />
        <Fact icon="sign_out-regular" text={t("family:poster.leave")} />
        {error ? <Txt kind="note" tone="bad" accessibilityRole="alert" style={st.error}>{error}</Txt> : null}
        <Button kind="action" wide busy={pending} onPress={() => reply("accept")} style={st.accept} testID="family-accept">{t("family:poster.accept")}</Button>
        <ButtonRow>
          <Button disabled={pending} onPress={() => reply("decline")}>{t("family:poster.decline")}</Button>
          <Button kind="quiet" disabled={pending} onPress={later}>{t("family:poster.later")}</Button>
        </ButtonRow>
      </SheetBody>
    </Sheet>
  );
}

function Fact({ icon, text }: { icon: IconName; text: string }) {
  return (
    <View style={st.fact}>
      <Icon name={icon} size={20} tone="ink3" />
      <Txt tone="ink2" style={st.words}>{text}</Txt>
    </View>
  );
}

const st = StyleSheet.create({
  head: { alignItems: "center", marginBottom: 20 },
  title: { marginTop: 14, textAlign: "center" },
  fact: { flexDirection: "row", gap: 14, paddingVertical: 8 },
  words: { flex: 1 },
  error: { marginTop: 8 },
  accept: { marginTop: 18, marginBottom: 10 },
});
