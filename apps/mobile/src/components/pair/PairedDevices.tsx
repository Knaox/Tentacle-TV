import { useState } from "react";
import { View } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreGesture, useCoreQuery, useWhenTexts } from "@tentacle-tv/api-client";
import type { PairedDevice } from "@tentacle-tv/core/generated/PairedDevice";
import { Bone, Button, Caption, EmptyLine, Panel, Row } from "@/kit";
import { toast } from "@/kit/shell";
import { ConfirmSheet } from "@/quickConnect/ConfirmSheet";
import { useNewcomers } from "@/quickConnect/justConnected";
import { refusalText } from "@/quickConnect/refusalWords";

const DEVICES = { domain: "accounts", type: "pairedDevices" } as const;

/** « Appareils jumelés » : les TV de ce compte, leur dernière activité, et de quoi leur retirer l'accès. */
export function PairedDevices() {
  const { t } = useTranslation(["pairing", "common"]);
  const devices = useCoreQuery(DEVICES, { select: (answer) => answer.devices });
  useNewcomers(devices.reload);
  const [asked, setAsked] = useState<PairedDevice | null>(null);
  const revoke = useCoreGesture({
    ask: (id: string) => ({ domain: "accounts", type: "revokeDevice", id }) as const,
    show: (id, cache) => cache.patch(DEVICES, (answer) => ({ devices: answer.devices.filter((device) => device.id !== id) })),
    refused: (code) => toast({ text: refusalText(code, t), icon: "warning-regular" }),
  });
  const list = devices.data ?? [];
  const dates = useWhenTexts(list.map(({ lastSeenMs }) => ({ atMs: lastSeenMs, style: "moment" as const })));
  return (
    <View>
      <Caption>{t("pairing:pairedDevices")}</Caption>
      {devices.status === "loading" ? <Bone height={72} radius={22} /> : null}
      {devices.status === "refused" ? (
        <Panel><Row title={t("pairing:devicesLoadError")} icon="warning_circle-regular" right={<Button size="small" onPress={() => void devices.reload()}>{t("common:retry")}</Button>} /></Panel>
      ) : null}
      {devices.status === "ready" ? (
        <Panel>
          {list.length === 0 ? <EmptyLine title={t("pairing:noPairedDevices")} /> : list.map((device, i) => (
            <Row
              key={device.id}
              title={device.name}
              note={dates[i] ? t("pairing:lastActive", { date: dates[i] }) : undefined}
              icon="television-regular"
              right={<Button size="small" label={`${t("pairing:revoke")} : ${device.name}`} onPress={() => setAsked(device)}>{t("pairing:revoke")}</Button>}
            />
          ))}
        </Panel>
      ) : null}
      <ConfirmSheet
        asked={asked && { title: asked.name, text: t("pairing:revokeConfirm"), confirm: t("pairing:revoke") }}
        onConfirm={() => { if (asked) void revoke.run(asked.id); }}
        onClose={() => setAsked(null)}
      />
    </View>
  );
}
