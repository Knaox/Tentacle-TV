import { useState } from "react";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import type { OfflineDeviceView } from "@tentacle-tv/core/generated/OfflineDeviceView";
import { OptionRow, Title } from "@/kit";
import { Sheet, SheetBody } from "@/kit/shell";
import { ConfirmSheet } from "@/quickConnect/ConfirmSheet";
import { pauseAllTransfers, resumeAllTransfers } from "../engineApi";
import type { Say } from "../parts/words";
import { continueOnMobileData } from "../transferGate";
import { retryFailed } from "./QueueSection";
import { removeTitles } from "./removeTitles";

interface Props {
  visible: boolean;
  onClose: () => void;
  view: OfflineDeviceView;
  onSelect: () => void;
}

/** Les gestes de toute la page. Chacun ne paraît que s'il a quelque chose à faire. */
export function DeviceSheet({ visible, onClose, view, onSelect }: Props) {
  const { t } = useTranslation("offline");
  const router = useRouter();
  /** Ce qu'on s'apprête à retirer. */
  const [doomed, setDoomed] = useState<number[] | null>(null);
  const { queue, ready } = view;
  const then = (gesture: () => void) => () => {
    onClose();
    gesture();
  };
  const everything = (): number[] => [...(queue?.rows.flatMap((row) => row.files) ?? []), ...ready.flatMap((row) => row.files)];
  return (
    <>
      <Sheet visible={visible} onClose={onClose} label={t(queue ? "transfersTitle" : "manageTitle")}>
        <SheetBody>
          <Title size="card">{t(queue ? "transfersTitle" : "manageTitle")}</Title>
          {queue?.waits === "wifi" ? <OptionRow icon="wifi_high-regular" title={t("continueOnCellular")} onPress={then(continueOnMobileData)} /> : null}
          {queue?.waits === "wifi" && queue.canPause ? <OptionRow icon="pause-fill" title={t("pauseAll")} onPress={then(pauseAllTransfers)} /> : null}
          {queue?.canPause && queue.canResume ? <OptionRow icon="play-fill" title={t("resumeAll")} onPress={then(resumeAllTransfers)} /> : null}
          {queue && queue.failed > 0 ? <OptionRow icon="arrow_clockwise-bold" title={t("retryAll")} onPress={then(() => retryFailed(queue))} /> : null}
          {ready.length > 0 ? <OptionRow icon="check_square-regular" title={t("select")} onPress={then(onSelect)} /> : null}
          {ready.length > 0 ? <OptionRow icon="squares_four-regular" title={t("openCatalog")} onPress={then(() => router.push("/on-device/library"))} /> : null}
          {view.watchedFiles.length > 0 ? <OptionRow icon="eye-regular" title={t("spaceSeen", { size: view.watchedText })} onPress={then(() => setDoomed(view.watchedFiles))} /> : null}
          <OptionRow icon="trash-regular" danger title={t("removeAll")} onPress={then(() => setDoomed(everything()))} />
        </SheetBody>
      </Sheet>
      <ConfirmSheet
        asked={doomed ? { title: t("bulkRemoveConfirmTitle", { count: doomed.length }), text: t("bulkRemoveConfirmMessage"), confirm: t("actionRemove") } : null}
        onConfirm={() => { if (doomed) void removeTitles(doomed, t as Say); }}
        onClose={() => setDoomed(null)}
      />
    </>
  );
}
