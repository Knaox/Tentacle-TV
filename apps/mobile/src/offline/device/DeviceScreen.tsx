import { useMemo, useState, type ReactNode } from "react";
import { StyleSheet, View, type StyleProp, type ViewStyle } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import type { OfflineDeviceView } from "@tentacle-tv/core/generated/OfflineDeviceView";
import { Bone, Button, ButtonRow, Message, Txt, useKitSize } from "@/kit";
import { setManualOffline } from "../connectivityStore";
import { whenOfflineReady } from "../engineRuntime";
import { OfflinePage } from "../parts/OfflinePage";
import { useConnectivity } from "../useConnectivity";
import { DeviceSheet } from "./DeviceSheet";
import { QueueSection } from "./QueueSection";
import { ReadySection } from "./ReadySection";
import { SelectionBar } from "./SelectionBar";
import { SpaceGauge } from "./SpaceGauge";
import { useDeviceView } from "./useDeviceView";
import { useSelection } from "./useSelection";

interface Props {
  /** Le titre que le suivi en direct vient montrer : il passe devant. */
  focusItemId?: string | null;
}

/** « Sur cet appareil » : ce qui arrive, ce qui est prêt, la place qu'il prend. */
export function DeviceScreen({ focusItemId = null }: Props) {
  const { t } = useTranslation("offline");
  const device = useDeviceView();
  return (
    <OfflinePage title={t("manageTitle")}>
      {device.status === "loading" ? <Waiting /> : null}
      {device.status === "refused" ? (
        <Message title={t("unreadableTitle")} text={t("unreadableText")} style={st.message}>
          <Button wide onPress={() => void whenOfflineReady().then(device.reload)}>{t("retry")}</Button>
        </Message>
      ) : null}
      {device.status === "ready" ? <Device view={device.data} focusItemId={focusItemId} /> : null}
    </OfflinePage>
  );
}

function Device({ view, focusItemId }: { view: OfflineDeviceView; focusItemId: string | null }) {
  const files = useMemo(() => view.ready.flatMap((row) => row.files), [view.ready]);
  const selection = useSelection(files);
  const [asked, setAsked] = useState(false);
  if (view.queue === null && view.ready.length === 0) return <Nothing view={view} />;
  return (
    <>
      {view.queue ? <QueueSection queue={view.queue} focusItemId={focusItemId} onMore={() => setAsked(true)} /> : null}
      {view.ready.length > 0 ? <ReadySection rows={view.ready} selection={selection} onMore={view.queue ? undefined : () => setAsked(true)} /> : null}
      <SpaceGauge view={view} />
      <ModeButtons />
      <SelectionBar selection={selection} rows={view.ready} />
      <DeviceSheet visible={asked} onClose={() => setAsked(false)} view={view} onSelect={selection.start} />
    </>
  );
}

/** « Passer hors ligne » et ses réglages : ils restent, que l'appareil garde quelque chose ou non. */
function ModeButtons() {
  const { t } = useTranslation(["offline", "nav", "profile"]);
  const router = useRouter();
  const { manual } = useConnectivity();
  // Sur tablette, un bouton garde sa largeur : étiré, il se lirait comme une barre.
  const Row = useKitSize().pad ? Pair : ButtonRow;
  return (
    <Row style={st.buttons}>
      <Button icon={manual ? "wifi_high-regular" : "wifi_slash-regular"} onPress={() => setManualOffline(!manual)}>{manual ? t("offline:backOnline") : t("nav:goOffline")}</Button>
      <Button icon="gear-regular" onPress={() => router.push("/settings/on-device")}>{t("profile:settings")}</Button>
    </Row>
  );
}

const Pair = ({ children, style }: { children: ReactNode; style?: StyleProp<ViewStyle> }) => <View style={[st.pair, style]}>{children}</View>;

function Nothing({ view }: { view: OfflineDeviceView }) {
  const { t } = useTranslation("offline");
  const router = useRouter();
  const offline = useConnectivity().state.startsWith("offline");
  return (
    <>
      <Message art="mascot" title={t("emptyTitle")} text={t("emptyMessage")} style={st.message}>
        {offline ? null : <Button kind="action" wide icon="books-regular" onPress={() => router.push("/libraries")}>{t("emptyBrowse")}</Button>}
      </Message>
      {view.freeText ? <Txt kind="note" tone="ink3" center style={st.free}>{t("spaceFree", { size: view.freeText })}</Txt> : null}
      <ModeButtons />
    </>
  );
}

function Waiting() {
  return (
    <View style={st.waiting} accessibilityElementsHidden importantForAccessibility="no-hide-descendants">
      <Bone height={120} radius={22} />
      {[0, 1, 2].map((i) => <Bone key={i} height={84} radius={14} />)}
    </View>
  );
}

const st = StyleSheet.create({
  message: { marginTop: 24 },
  buttons: { marginTop: 22 },
  pair: { flexDirection: "row", gap: 10 },
  free: { marginTop: 26 },
  waiting: { marginTop: 24, gap: 14 },
});
