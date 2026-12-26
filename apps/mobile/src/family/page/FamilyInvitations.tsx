import { StyleSheet, View } from "react-native";
import type { FamilyPage } from "@tentacle-tv/core/generated/FamilyPage";
import { Button, Caption, Panel, Row, RoundButton, Txt } from "@/kit";
import { ProfileFace } from "../face/ProfileFace";
import { requestFamilyPoster } from "../familyPosterStore";
import { useConfirm } from "./ConfirmSheet";
import { useFamilyWords } from "./familyWords";
import { useFamilyGesture } from "./useFamilyGesture";

/** Les invitations reçues, chacune avec « Répondre » (l'affiche dit ce qu'accepter implique) ; puis celles qui attendent. */
export function FamilyInvitations({ page }: { page: FamilyPage }) {
  const { t, day } = useFamilyWords();
  const cancel = useFamilyGesture();
  const { ask, sheet } = useConfirm();
  return (
    <>
      {page.received.map((invitation) => (
        <Panel key={invitation.id} loose style={st.received}>
          <View style={st.row}>
            <ProfileFace name={invitation.ownerName} photoUrl={invitation.ownerPhotoUrl} size={44} />
            <View style={st.words}>
              <Txt kind="strong">{t("familyMobile:page.invitesYou", { owner: invitation.ownerName })}</Txt>
              <Txt kind="note" tone="ink3">{t("familyWeb:incoming.expires", { date: day(invitation.expiresMs) })}</Txt>
            </View>
            <Button size="small" onPress={() => requestFamilyPoster(invitation.id)}>{t("familyWeb:incoming.open")}</Button>
          </View>
        </Panel>
      ))}
      {page.sent.length > 0 ? (
        <>
          <Caption>{t("familyWeb:owned.pendingTitle")}</Caption>
          <Panel>
            {page.sent.map((invitation) => (
              <Row
                key={invitation.id} title={invitation.name} note={t("familyWeb:owned.pendingRow", { sent: day(invitation.sentMs), expires: day(invitation.expiresMs) })}
                right={(
                  <RoundButton
                    icon="x-bold" size={36} label={`${t("familyWeb:confirm.cancelInviteAction")}, ${invitation.name}`}
                    onPress={() => ask({
                      title: t("familyWeb:confirm.cancelInviteTitle", { name: invitation.name }), text: t("familyWeb:confirm.cancelInviteBody"),
                      action: t("familyWeb:confirm.cancelInviteAction"), run: () => cancel.run({ domain: "family", type: "familyCancelInvite", id: invitation.id }),
                    })}
                  />
                )}
              />
            ))}
          </Panel>
        </>
      ) : null}
      {sheet}
    </>
  );
}

const st = StyleSheet.create({
  received: { marginTop: 20, paddingVertical: 14, paddingHorizontal: 18, maxWidth: 760 },
  row: { flexDirection: "row", alignItems: "center", gap: 12 },
  words: { flex: 1, gap: 2 },
});
