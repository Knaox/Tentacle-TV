/** NOTIFICATIONS : ce dont ce compte veut être prévenu, puis l'autorisation de CET appareil. Allumer une ligne demande l'autorisation. */
import { useCallback, useEffect, useState } from "react";
import { AppState, Linking, StyleSheet } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreGesture, useCoreQuery } from "@tentacle-tv/api-client";
import type { HandheldPush } from "@tentacle-tv/core/generated/HandheldPush";
import type { HandheldPushTopic } from "@tentacle-tv/core/generated/HandheldPushTopic";
import { Bone, Button, Message, Panel, Row, SwitchRow } from "@/kit";
import { toast } from "@/kit/shell";
import { useFamilyAvailability } from "@/family/useFamilyAvailability";
import { useRegisterDevice } from "@/notifications/useRegisterDevice";
import { ensureNotificationPermission, getNotificationPermissionState, type NotificationPermissionState } from "@/services/pushNotifications";
import { ScopeCaption } from "../parts/ScopeTag";
import { useRefused } from "../parts/useRefused";
import type { SectionProps } from "./SectionBody";

const READ = { domain: "accounts", type: "handheldPush" } as const;
const ROWS = [
  { topic: "libraryAdded", title: "libraryAddedTitle", note: "libraryAddedDesc" },
  { topic: "requestedAvailable", title: "seerAvailableTitle", note: "seerAvailableDesc" },
  { topic: "tickets", title: "ticketsTitle", note: "ticketsDesc" },
  { topic: "family", title: "familyTitle", note: "familyDesc" },
] as const satisfies readonly { topic: HandheldPushTopic & keyof HandheldPush; title: string; note: string }[];

export function NotificationsSection({ here }: SectionProps) {
  const { t } = useTranslation(["notifications", "settingsMobile"]);
  const push = useCoreQuery(READ);
  // Le moteur dit QUI rendrait la Famille, pas si ce serveur-ci l'a : un serveur d'avant elle n'en a pas la page.
  const { available: family } = useFamilyAvailability();
  const permission = usePermission();
  const register = useRegisterDevice();
  const { run } = useCoreGesture({
    ask: ({ topic, on }: { topic: HandheldPushTopic; on: boolean }) => ({ domain: "accounts", type: "handheldPushSet", topic, on }),
    show: ({ topic, on }, cache) => cache.patch(READ, (view) => ({ ...view, [topic]: on })),
    refused: useRefused(),
  });
  const turn = useCallback(async (topic: HandheldPushTopic, on: boolean) => {
    void run({ topic, on });
    if (!on) return;
    // La permission d'abord : c'est le SEUL motif d'envoyer aux réglages du téléphone. L'inscription, elle, peut échouer sans que rien ne soit refusé.
    const granted = await ensureNotificationPermission();
    permission.reread();
    if (granted) await register();
    else toast({ text: t("permissionDeniedBody"), icon: "warning_circle-regular", duration: 5000 });
  }, [run, permission, register, t]);
  if (push.status === "refused") {
    return <Message art="sad" title={t("failedTitle")} text={t("failedHint")}><Button kind="action" wide icon="arrow_clockwise-bold" onPress={() => void push.reload()}>{t("settingsMobile:me.again")}</Button></Message>;
  }
  return (
    <>
      <ScopeCaption first scope="account">{t("accountSectionTitle")}</ScopeCaption>
      {push.data ? (
        <Panel>
          {ROWS.map(({ topic, title, note }) => {
            const on = topic === "family" && !family ? null : push.data[topic];
            return on === null ? null : <SwitchRow key={topic} title={t(title)} note={t(note)} on={on} onChange={(next) => void turn(topic, next)} />;
          })}
        </Panel>
      ) : <Panel loose style={st.waiting}>{[0, 1, 2].map((i) => <Bone key={i} height={34} rank={i} />)}</Panel>}
      <ScopeCaption scope="device">{t("deviceSectionTitle")}</ScopeCaption>
      <Panel>
        <PermissionRow {...permission} register={register} />
        {__DEV__ && here.admin ? <TestRow /> : null}
      </Panel>
    </>
  );
}

/** L'autorisation du système, relue quand on revient de ses réglages. */
function usePermission() {
  const [state, setState] = useState<NotificationPermissionState | null>(null);
  const reread = useCallback(() => void getNotificationPermissionState().then(setState).catch(() => setState(null)), []);
  useEffect(() => {
    reread();
    const sub = AppState.addEventListener("change", (next) => { if (next === "active") reread(); });
    return () => sub.remove();
  }, [reread]);
  return { state, reread };
}

const SAID = { granted: "devicePermissionOn", denied: "devicePermissionOff", undetermined: "devicePermissionAsk" } as const;

/** Accordée : elle le dit. Refusée : seuls les réglages du téléphone la rendent. Jamais demandée : un appui la demande. */
function PermissionRow({ state, reread, register }: ReturnType<typeof usePermission> & { register: () => Promise<void> }) {
  const { t } = useTranslation("notifications");
  const allow = async () => {
    const granted = await ensureNotificationPermission();
    reread();
    if (granted) await register();
  };
  return (
    <Row
      title={t("devicePermissionTitle")} note={state ? t(SAID[state]) : undefined} disabled={state === null}
      onPress={state === "undetermined" ? () => void allow() : () => void Linking.openSettings()}
    />
  );
}

/** En développement, pour un administrateur : la chaîne entière, du serveur à l'appareil. */
function TestRow() {
  const { t } = useTranslation("notifications");
  const { run, pending } = useCoreGesture({
    ask: () => ({ domain: "accounts", type: "handheldPushTest" }),
    done: (sent) => toast({ text: t(sent === 0 ? "testNoDevice" : "testSent") }),
    refused: () => toast({ text: t("testNoDevice"), icon: "warning_circle-regular" }),
  });
  return <Row title={t("testButton")} note={t("testHint")} plain busy={pending} onPress={() => void run(undefined)} />;
}

const st = StyleSheet.create({ waiting: { gap: 18 } });
