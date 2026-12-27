/** COMPTE : qui je suis, ma famille, mon serveur, et ce qui quitte. Une ligne n'est là que si elle vaut pour cette session. */
import { useState } from "react";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { MyFace } from "@/family/face/ProfileFace";
import { useConfirm } from "@/family/page/ConfirmSheet";
import { openProfileSwitcher } from "@/family/profiles/profileSwitcherStore";
import { useAskAtLaunchSetting } from "@/family/profiles/useAskAtLaunchSetting";
import { useFamilyPage } from "@/family/useFamilyPage";
import { Caption, Panel, Row, SwitchRow, Tag } from "@/kit";
import { toast } from "@/kit/shell";
import { LeaveServerSheet } from "../parts/LeaveServerSheet";
import { useAccountActions } from "../useAccountActions";
import type { SectionProps } from "./SectionBody";

export function AccountSection({ here, has }: SectionProps) {
  const { t } = useTranslation(["settingsMobile", "profile", "offline", "sessions"]);
  const router = useRouter();
  const actions = useAccountActions();
  const { ask, sheet } = useConfirm();
  const [leaving, setLeaving] = useState(false);
  const family = has("family") || has("switchProfile") || has("askAtLaunch");
  const server = has("changeServer") || has("invites") || has("sessions") || has("clearCache");
  const reset = () => ask({
    title: t("profile:clearCacheTitle"), text: `${t("profile:clearCacheMessage")}\n\n${t("offline:clearCacheKeepsTitles")}`,
    action: t("profile:clearCacheConfirm"), run: actions.reset,
  });
  const remove = () => {
    if (here.admin) { toast({ text: t("profile:deleteAccountAdminError"), icon: "warning_circle-regular", duration: 6000 }); return; }
    ask({
      title: t("profile:deleteAccountTitle"), text: t("profile:deleteAccountMessage"), action: t("profile:deleteAccountConfirm"), understood: t("me.deleteUnderstood"),
      run: async () => {
        const code = await actions.deleteAccount();
        if (code) toast({ text: t(code === "accounts_delete_admin" ? "profile:deleteAccountAdminError" : "profile:deleteAccountError"), icon: "warning_circle-regular", duration: 6000 });
        return { ok: code === null };
      },
    });
  };
  return (
    <>
      <Panel>
        {has("photo") ? <Row title={t("account.photo")} note={t("me.photoNote")} left={<MyFace size={44} />} onPress={() => router.push("/avatars")} /> : null}
        {has("userName") ? <Row title={t("account.name")} value={here.name} /> : null}
        {has("password") ? <Row title={t("profile:password")} onPress={() => router.push("/settings/password")} /> : null}
      </Panel>
      {family ? (
        <>
          <Caption>{t("account.familyGroup")}</Caption>
          <Panel>
            {has("family") ? <FamilyRow /> : null}
            {has("switchProfile") ? <Row title={t("account.switchProfile")} onPress={openProfileSwitcher} /> : null}
            {has("askAtLaunch") ? <AskAtLaunch /> : null}
          </Panel>
        </>
      ) : null}
      {server ? (
        <>
          <Caption>{t("account.serverGroup")}</Caption>
          <Panel>
            {has("changeServer") ? <Row title={t("profile:changeServer")} note={here.server} onPress={() => setLeaving(true)} /> : null}
            {has("invites") ? <Row title={t("profile:invitations")} onPress={() => router.push("/settings/invites")} /> : null}
            {has("sessions") ? <Row title={t("sessions:title")} onPress={() => router.push("/admin/sessions")} /> : null}
            {has("clearCache") ? <Row title={t("profile:clearCache")} plain onPress={reset} /> : null}
          </Panel>
        </>
      ) : null}
      {has("deleteAccount") ? <Panel style={APART}><Row title={t("profile:deleteAccount")} danger plain onPress={remove} /></Panel> : null}
      {sheet}
      <LeaveServerSheet visible={leaving} server={here.server} titles={actions.keptTitles} onClose={() => setLeaving(false)} onLeave={actions.changeServer} />
    </>
  );
}

const APART = { marginTop: 14 } as const;

/** « Famille » : combien ils sont, et les invitations qui attendent une réponse. */
function FamilyRow() {
  const { t } = useTranslation(["familyMobile", "profile"]);
  const router = useRouter();
  const { data } = useFamilyPage();
  const guests = data?.people.filter((person) => person.kind === "guest").length ?? 0;
  const note = data?.joined ? [t("familyMobile:page.profiles", { count: data.people.length }), guests > 0 ? t("familyMobile:page.guests", { count: guests }) : null].filter(Boolean).join(", ") : undefined;
  const waiting = data?.received.length ?? 0;
  return <Row title={t("profile:family")} note={note} right={waiting > 0 ? <Tag tone="key">{String(waiting)}</Tag> : undefined} onPress={() => router.push("/family")} />;
}

function AskAtLaunch() {
  const { t } = useTranslation("settingsMobile");
  const { proposes, stayName, ready, set } = useAskAtLaunchSetting();
  const note = proposes ? t("account.askAtLaunchOn") : stayName ? t("account.askAtLaunchStay", { name: stayName }) : t("account.askAtLaunchOff");
  return <SwitchRow title={t("account.askAtLaunch")} note={note} on={proposes} disabled={!ready} onChange={set} />;
}
