import { useCallback, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useRouter } from "expo-router";
import type { FamilyPage } from "@tentacle-tv/core/generated/FamilyPage";
import { Button, Txt } from "@/kit";
import { getAppSession } from "@/session/appSession";
import { signInOn } from "../who/signInOn";
import { useFamilyWords } from "./familyWords";
import { InviteSheet } from "./InviteSheet";
import { useFamilyGesture } from "./useFamilyGesture";

/** Le geste principal de la page : inviter un compte ; en direct, fonder sa famille, en rejoindre une, y connecter quelqu'un. */
export function FamilyGrowth({ page }: { page: FamilyPage }) {
  const { t } = useFamilyWords();
  const router = useRouter();
  const [inviting, setInviting] = useState(false);
  const gesture = useFamilyGesture();
  /** Un membre entre en se CONNECTANT sur cet appareil : le compte ouvert se quitte, sa tuile et son jeton restent. */
  const addMember = useCallback(() => {
    const { jellyfinUrl } = getAppSession();
    if (!jellyfinUrl) return;
    signInOn(jellyfinUrl, "");
    router.replace("/(auth)/login" as never);
  }, [router]);

  return (
    <View style={st.gestures}>
      {page.invite.shown ? (
        <Button kind="action" wide icon="user_plus-regular" disabled={page.invite.blocked !== null} onPress={() => setInviting(true)} testID="family-invite">{t("familyWeb:owned.invite")}</Button>
      ) : null}
      {page.addMember ? (
        <>
          <Button kind="action" wide icon="user_plus-regular" onPress={addMember}>{t("familyDirect:addMember")}</Button>
          <Txt kind="note" tone="ink3">{t("familyDirect:addMemberCaption")}</Txt>
        </>
      ) : null}
      {page.joinable.map((offer) => (
        <Button key={offer.owner.userId} kind={page.canFound ? "plain" : "action"} wide busy={gesture.pending} onPress={() => void gesture.run({ domain: "family", type: "familyJoin", owner: offer.owner })}>
          {t("familyDirect:join", { name: offer.ownerName })}
        </Button>
      ))}
      {page.canFound ? (
        <Button kind="action" wide icon="users-regular" busy={gesture.pending} onPress={() => void gesture.run({ domain: "family", type: "familyFound" })}>{t("familyDirect:foundTitle")}</Button>
      ) : null}
      <InviteSheet visible={inviting} onClose={() => setInviting(false)} />
    </View>
  );
}

const st = StyleSheet.create({
  gestures: { marginTop: 22, gap: 10, maxWidth: 460 },
});
