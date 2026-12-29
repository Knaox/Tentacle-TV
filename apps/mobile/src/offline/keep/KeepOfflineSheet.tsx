import { useCallback, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { OfflineKeepSheet } from "@tentacle-tv/core/generated/OfflineKeepSheet";
import { Bone, Button, OptionRow, Panel, Segmented, Title, Txt } from "@/kit";
import { SheetScroll, toast } from "@/kit/shell";
import { DeleteAfter } from "../device/DeleteAfter";
import { freeBytes } from "../engine/deviceFiles";
import { formatBytes } from "../formatBytes";
import { phraseText, type Say } from "../parts/words";
import { useTransferWait } from "../transferGate";
import { KeepTitles } from "./KeepTitles";
import type { KeepOfflineRequest } from "./keepOfflineStore";
import { hintsOf, versionNote } from "./keepWords";
import { TrackRow } from "./TrackRow";
import { useKeepSheet, weightOf, type KeepSheetState } from "./useKeepSheet";

const SCOPES = { title: "scopeEpisode", season: "scopeSeason", series: "scopeSeries" } as const;

/** « Garder hors ligne » : quoi, dans quelle version, avec quelles pistes, et pour combien de temps. */
export function KeepOfflineSheet({ request, onClose }: { request: KeepOfflineRequest; onClose: () => void }) {
  const { t } = useTranslation(["offline", "downloads"]);
  const state = useKeepSheet(request);
  const { query } = state;
  return (
    <SheetScroll>
      <Title size="card">{t("offline:dialogTitle")}</Title>
      <Txt tone="ink2" lines={2} style={st.name}>{query.data?.name ?? " "}</Txt>
      {query.status === "loading" ? <Waiting /> : null}
      {query.status === "refused" ? (
        <View style={st.block}>
          <Txt tone="ink2">{t("offline:sheetUnreadable")}</Txt>
          <Button wide style={st.send} onPress={() => void query.reload()}>{t("offline:retry")}</Button>
        </View>
      ) : null}
      {query.status === "ready" ? <Choices sheet={query.data} state={state} onClose={onClose} /> : null}
    </SheetScroll>
  );
}

function Choices({ sheet, state, onClose }: { sheet: OfflineKeepSheet; state: KeepSheetState; onClose: () => void }) {
  const { t } = useTranslation(["offline", "downloads"]);
  const say = t as Say;
  const wait = useTransferWait();
  const [free] = useState(freeBytes);
  const { version, wanted, left, noRoom } = state;
  const send = useCallback(async () => {
    const gone = await state.send().catch(() => null);
    if (gone === null) toast({ text: t("offline:startFailed"), icon: "warning_circle-regular" });
    if (!gone) return;
    onClose();
    toast({ text: t(wait === "wifi" ? "offline:sheetKeptWifi" : "offline:sheetKept"), icon: "arrow_line_down-regular" });
  }, [state, onClose, t, wait]);
  const light = version !== null && version !== "original";
  return (
    <>
      {sheet.scopes.length > 0 ? (
        <Segmented
          label={t("offline:scopeLabel")} value={sheet.scope} onChange={state.setScope} style={st.block}
          options={sheet.scopes.map((scope) => ({ key: scope, label: t(`offline:${SCOPES[scope]}`) }))}
        />
      ) : null}
      {sheet.titles.length > 1 ? <KeepTitles sheet={sheet} left={left} onToggle={state.toggle} /> : null}
      {sheet.versions.length === 0 || version === null ? (
        <Txt tone="ink2" style={st.block}>{t("offline:noVariantMessage")}</Txt>
      ) : sheet.titles.every((title) => title.taken) ? (
        <Txt tone="ink2" style={st.block}>{t("offline:sheetAllHere")}</Txt>
      ) : (
        <>
          <View style={st.block} accessibilityRole="radiogroup" accessibilityLabel={t("offline:sheetVersion")}>
            {sheet.versions.map((one) => (
              <OptionRow key={one.id} title={phraseText(one.name, say)} note={versionNote(one, weightOf(sheet, one.id, left), say)} on={one.id === version} onPress={() => state.setVersion(one.id)} />
            ))}
          </View>
          {light && (sheet.audio.length > 1 || sheet.imageSubtitles.length > 0) ? (
            <Panel style={st.tracks}>
              {sheet.audio.length > 1 ? <TrackRow title={t("offline:sheetAudio")} none={sheet.notes.lightAudio ?? t("offline:sheetAudioDefault")} tracks={sheet.audio} value={state.audio} onChange={state.setAudio} /> : null}
              {sheet.imageSubtitles.length > 0 ? <TrackRow title={t("offline:sheetBurn")} none={t("offline:sheetBurnNone")} tracks={sheet.imageSubtitles} value={state.burn} onChange={state.setBurn} /> : null}
            </Panel>
          ) : null}
          <DeleteAfter value={state.deleteAfter} onChange={state.setDeleteAfter} />
          {hintsOf(sheet, version, state.audio, state.burn !== null, say).map((hint) => <Txt key={hint} kind="note" tone="ink3" style={st.hint}>{hint}</Txt>)}
          {noRoom ? <Txt kind="note" tone="bad" accessibilityLiveRegion="assertive" style={st.hint}>{t("offline:sheetNoRoom", { needed: noRoom.needed, free: noRoom.free })}</Txt> : (
            <Txt kind="note" tone="ink3" num style={st.hint}>
              {[t("offline:sheetFree", { size: formatBytes(free) }), wait === "wifi" ? t("offline:sheetWaitsWifi") : null].filter(Boolean).join(" ")}
            </Txt>
          )}
          <Button kind="action" wide icon="arrow_line_down-regular" busy={state.sending} disabled={wanted.length === 0} onPress={() => void send()} style={st.send}>
            {t("offline:start")}
          </Button>
        </>
      )}
    </>
  );
}

function Waiting() {
  return (
    <View style={[st.block, st.waiting]} accessibilityElementsHidden importantForAccessibility="no-hide-descendants">
      <Bone height={54} radius={14} />
      <Bone height={54} radius={14} />
      <Bone height={96} radius={22} />
    </View>
  );
}

const st = StyleSheet.create({
  name: { marginTop: 4 },
  block: { marginTop: 16 },
  waiting: { gap: 10 },
  tracks: { marginTop: 10 },
  hint: { marginTop: 8 },
  send: { marginTop: 18 },
});
