import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { MANAGE_BACK_KEY } from "@tentacle-tv/tv-core";
import { useSkin } from "../../skin/SkinProvider";
import { PageArrival } from "../shared/PageArrival";
import { StatusPanel } from "../shared/StatusPanel";
import { GuestForm } from "./GuestForm";
import { InviteMember } from "./InviteMember";
import { ManageList } from "./ManageList";
import type { ManageProfilesViewProps } from "./manageTypes";
import { PinPad } from "./PinPad";
import { ProfileSheet } from "./ProfileSheet";

export type {
  InviteCandidateView,
  ManageNotice,
  ManageProfilesViewProps,
  ManageRowView,
  ManageSheetView,
  ManageViewModel,
  SheetRowView,
} from "./manageTypes";

/**
 * « Gérer les profils » (`ManageProfiles`, Apple TV et Android TV, profil de
 * qui gère — le propriétaire, un parent, un membre) : la liste de la famille et
 * ses pages — créer un invité, inviter un membre, la FICHE d'un profil et le
 * code PIN d'un invité —, ou le pavé de SON code quand la gestion est à
 * rouvrir. Toutes tiennent la même mise en page : la liste à gauche, un
 * portrait plein cadre à droite (`DuoStage`).
 * Retour recule d'une page ; depuis la liste, il sort (`manageBackAction`,
 * tv-core). Sans code PIN, aucune gestion depuis la TV (décision du 16/10) : la
 * page invite à en poser un.
 *
 * Clés : celles de `ManageList`, `GuestForm`, `InviteMember`, `PinPad` ;
 * `manage:back` (un pavé bloqué) ; `status:primary`, `status:secondary`.
 */
export const ManageProfilesView = memo(function ManageProfilesView(props: ManageProfilesViewProps) {
  const { model } = props;
  const { t } = useTranslation(["familyTv", "common"]);
  const skin = useSkin();
  const leave = { label: t("common:back"), onPress: props.onBack };
  return (
    <View style={[styles.root, { backgroundColor: skin.bg }]}>
      <PageArrival key={model.kind}>
        {model.kind === "loading" ? <StatusPanel kind="loading" title={t("familyTv:manage.title")} inset={0} /> : null}
        {model.kind === "error" ? (
          <StatusPanel
            kind="error"
            title={t("familyTv:manage.loadFailed")}
            message={model.message}
            inset={0}
            primary={{ label: t("common:retry"), icon: "refresh", onPress: props.onRetry }}
            secondary={leave}
          />
        ) : null}
        {model.kind === "needsPin" ? (
          <StatusPanel
            kind="empty"
            title={t("familyTv:manage.needsPinTitle")}
            message={t("familyTv:ownPin.manageHint")}
            inset={0}
            primary={{ label: t("familyTv:ownPin.create"), icon: "lock", onPress: props.onCreatePin }}
            secondary={leave}
          />
        ) : null}
        {model.kind === "pin" || model.kind === "guestPin" ? <PinPad pad={model.pad} exitKey={MANAGE_BACK_KEY} onDigit={props.onDigit} onErase={props.onErase} onExit={props.onBack} /> : null}
        {model.kind === "profile" ? <ProfileSheet sheet={model.sheet} onRow={props.onSheetRow} onRowBlur={props.onSheetRowBlur} /> : null}
        {model.kind === "list" ? (
          <ManageList
            subtitle={model.subtitle}
            rows={model.rows}
            entryId={model.entryId}
            canCreateGuest={model.canCreateGuest}
            canInvite={model.canInvite}
            blocked={model.blocked}
            armedId={model.armedId}
            notice={model.notice}
            onCreateGuest={props.onCreateGuest}
            onInvite={props.onInvite}
            onRowAction={props.onRowAction}
            onRowBlur={props.onRowBlur}
          />
        ) : null}
        {model.kind === "guest" ? (
          <GuestForm
            name={model.name}
            color={model.color}
            portraitUri={model.portraitUri}
            creating={model.creating}
            error={model.error}
            onName={props.onGuestName}
            onColor={props.onGuestColor}
            onSubmit={props.onGuestSubmit}
            onCancel={props.onBack}
          />
        ) : null}
        {model.kind === "invite" ? (
          <InviteMember
            query={model.query}
            candidates={model.candidates}
            more={model.more}
            notice={model.notice}
            onQuery={props.onQuery}
            onSearch={props.onSearch}
            onInvite={props.onInviteCandidate}
          />
        ) : null}
      </PageArrival>
    </View>
  );
});

const styles = StyleSheet.create({
  root: { flex: 1 },
});
