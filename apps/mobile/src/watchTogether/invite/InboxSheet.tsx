import { memo } from "react";
import { StyleSheet } from "react-native";
import { useTranslation } from "react-i18next";
import type { WtInvite } from "@tentacle-tv/core/generated/WtInvite";
import { Button, Lines, Title } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";
import { InviteCard } from "./InviteCard";

/** Les invitations reçues : répondre, ou plus tard (elles restent à l'accueil et dans la salle). */
export const InboxSheet = memo(function InboxSheet({ visible, invites, onClose }: { visible: boolean; invites: readonly WtInvite[]; onClose: () => void }) {
  const { t } = useTranslation("watchTogether");
  return (
    <Sheet visible={visible} onClose={onClose} label={t("invitations")}>
      <SheetScroll>
        <Title size="card">{t("invitations")}</Title>
        <Lines>{invites.map((invite) => <InviteCard key={invite.inviteId} invite={invite} onAnswered={onClose} />)}</Lines>
        <Button kind="quiet" wide onPress={onClose} style={st.later}>{t("later")}</Button>
      </SheetScroll>
    </Sheet>
  );
});

const st = StyleSheet.create({ later: { marginTop: 4 } });
