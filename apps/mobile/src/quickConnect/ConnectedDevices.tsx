import { useEffect, useRef, useState } from "react";
import { View } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreGesture, useCoreQuery, useWhenTexts } from "@tentacle-tv/api-client";
import type { RapidSession } from "@tentacle-tv/core/generated/RapidSession";
import { Bone, Button, Caption, EmptyLine, Panel, Row } from "@/kit";
import { toast } from "@/kit/shell";
import { ConfirmSheet } from "./ConfirmSheet";
import { onConnected } from "./justConnected";
import { kindIcon } from "./kinds";
import { refusalText } from "./refusalWords";

const SESSIONS = { domain: "rapid", type: "sessions", all: false } as const;

/** « Appareils connectés » : les sessions de ce compte ouvertes par un code, chacune déconnectable. */
export function ConnectedDevices() {
  const { t } = useTranslation(["quickConnect", "pairing", "common"]);
  const sessions = useCoreQuery(SESSIONS);
  const [asked, setAsked] = useState<RapidSession | null>(null);
  const revoke = useCoreGesture({
    ask: (id: string) => ({ domain: "rapid", type: "revoke", id }) as const,
    show: (id, cache) => cache.patch(SESSIONS, (list) => list.filter((session) => session.id !== id)),
    refused: (code) => toast({ text: refusalText(code, t), icon: "warning-regular" }),
  });
  const { reload } = sessions;
  const again = useRef(reload);
  again.current = reload;
  useEffect(() => onConnected(() => void again.current()), []);
  const list = sessions.data ?? [];
  const dates = useWhenTexts(list.map(({ createdAt }) => ({ atMs: Date.parse(createdAt), style: "long" as const })));
  return (
    <View>
      <Caption>{t("quickConnect:sessionsTitle")}</Caption>
      {sessions.status === "loading" ? <Bone height={72} radius={22} /> : null}
      {sessions.status === "refused" ? (
        <Panel><Row title={t("pairing:devicesLoadError")} icon="warning_circle-regular" right={<Button size="small" onPress={() => void reload()}>{t("common:retry")}</Button>} /></Panel>
      ) : null}
      {sessions.status === "ready" ? (
        <Panel>
          {list.length === 0 ? <EmptyLine title={t("quickConnect:noSessions")} /> : list.map((session, i) => (
            <Row
              key={session.id}
              title={session.deviceName}
              note={dates[i] ? t("quickConnect:connectedOn", { date: dates[i] }) : undefined}
              icon={kindIcon(session.kind)}
              right={<Button size="small" label={`${t("quickConnect:disconnect")} : ${session.deviceName}`} onPress={() => setAsked(session)}>{t("quickConnect:disconnect")}</Button>}
            />
          ))}
        </Panel>
      ) : null}
      <ConfirmSheet
        asked={asked && { title: asked.deviceName, text: t("quickConnect:disconnectConfirm"), confirm: t("quickConnect:disconnect") }}
        onConfirm={() => { if (asked) void revoke.run(asked.id); }}
        onClose={() => setAsked(null)}
      />
    </View>
  );
}

