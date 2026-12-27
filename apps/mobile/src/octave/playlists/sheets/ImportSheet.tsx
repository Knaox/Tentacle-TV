/**
 * Octave mobile — IMPORTER une playlist. Trois voies : « Lien ou liste » (ci-dessous), « Un album » et « Fichiers »
 * du téléphone (`importInto/`, `useImportInto`) ; ouverte depuis une playlist, la feuille y verse un album ou des
 * fichiers. Le lien : (Spotify, Apple Music, Deezer, ou celui d'un ami sur SON
 * Tentacle) ou une liste collée. Le déroulé est celui du bureau (`useMusicImport`, `classifyPasted`,
 * `importFraction`) : ce qu'Octave comprend du collage sous le champ, l'avancée, puis le résultat et
 * « Ouvrir la playlist ». L'état vit dans l'hôte (monté une fois) : refermer la feuille laisse travailler, un
 * avis dit la fin. Sans la capacité `music.playlistImport`, aucune entrée n'est offerte.
 * `autoStart` (partage système vers Tentacle TV : le partage EST le geste) : un lien lisible part aussitôt ;
 * un lien que rien ne lit encore reste collé, en attente d'« Importer ».
 */

import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { classifyPasted, importFraction, useMusicImport, type ImportUserInput } from "@tentacle-tv/api-client";
import { octavePaths } from "@tentacle-tv/shared/octave/mode";
import { importReport } from "@tentacle-tv/shared/octave";
import { Button, Field, Progress, Title, Txt } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";
import { haptic } from "@/utils/haptics";
import { showNotice } from "../../pages/env/notices";
import { useOctavePagesProvider } from "../../pages/env/pagesEnv";
import { SheetHead } from "../../pages/ui/SheetHead";
import { closePlaylistSheet } from "./playlistSheetStore";
import { AlbumChoice } from "./importInto/AlbumChoice";
import { FilesChoice } from "./importInto/FilesChoice";
import { IntoStatusView } from "./importInto/IntoStatusView";
import { ImportReportView } from "./ImportReportView";
import { ModeSwitch, type ImportMode } from "./importInto/ModeSwitch";
import { useIntoFlow, type IntoPlaylist } from "./importInto/useIntoFlow";

export function ImportFlow({ open, prefill, autoStart, into = null }: { open: boolean; prefill?: string; autoStart?: boolean; into?: IntoPlaylist | null }) {
  const { t } = useTranslation("musicImport");
  const router = useRouter();
  const handle = useMusicImport(useOctavePagesProvider());
  const [text, setText] = useState("");
  const [mode, setMode] = useState<ImportMode>("link");
  const openRef = useRef(open);
  openRef.current = open;
  useEffect(() => {
    if (open && prefill && handle.state === null) setText(prefill);
  }, [handle.state, open, prefill]);
  const pasted = useMemo(() => classifyPasted(text, handle.extensionSources, handle.tentacleShare), [handle.extensionSources, handle.tentacleShare, text]);
  const input: ImportUserInput | null = (pasted.kind === "url" && pasted.readable) || pasted.kind === "text" ? pasted.input : null;
  const { start, reset } = handle;
  const openPlaylist = useCallback(
    (id: string) => {
      reset();
      setText("");
      closePlaylistSheet();
      router.push(octavePaths.playlist(id) as never);
    },
    [reset, router],
  );
  const intoFlow = useIntoFlow(openRef, openPlaylist, into);
  const intoHandle = intoFlow.handle;
  const modes = useMemo(
    () => [...(handle.available && !into ? (["link"] as const) : []), ...(intoHandle.albumAvailable ? (["album"] as const) : []), ...(intoHandle.filesAvailable ? (["files"] as const) : [])],
    [handle.available, into, intoHandle.albumAvailable, intoHandle.filesAvailable],
  );
  const shown: ImportMode | undefined = modes.includes(mode) ? mode : modes[0];
  const go = useCallback(async (override?: ImportUserInput) => {
    const chosen = override ?? input;
    if (!chosen) return;
    const final = await start(chosen);
    const summary = final?.summary;
    if (summary) haptic("success");
    // Feuille refermée pendant le travail : l'avis dit la fin, et mène à la playlist.
    if (summary && !openRef.current) {
      const report = importReport(summary);
      showNotice("success", t("report.kept", { kept: report.kept, count: report.total }), { title: t("toastDone", { name: summary.name }), action: { label: t("open"), onPress: () => openPlaylist(summary.playlistId) } });
      reset();
      setText("");
    } else if (final?.phase === "failed" && !openRef.current) {
      showNotice("error", t(`failure.${final.failure ?? "network"}`), { title: t("title") });
      reset();
    }
  }, [input, openPlaylist, reset, start, t]);
  // Un même lien partagé ne part qu'une fois, même si la feuille se rouvre avec lui.
  const autoStarted = useRef<string | null>(null);
  const { available, extensionSources, tentacleShare } = handle;
  useEffect(() => {
    if (!open || !autoStart || !prefill || !available || handle.state !== null || autoStarted.current === prefill) return;
    const shared = classifyPasted(prefill, extensionSources, tentacleShare);
    if (shared.kind !== "url" || !shared.readable) return;
    autoStarted.current = prefill;
    void go(shared.input);
  }, [autoStart, available, extensionSources, go, handle.state, open, prefill, tentacleShare]);

  if (!shown) return null;
  const state = handle.state;
  const intoState = intoHandle.state;
  const running = state !== null && state.phase !== "done" && state.phase !== "failed";
  const intoRunning = intoState !== null && intoState.phase !== "done" && intoState.phase !== "failed";
  const close = () => {
    if (state && !running) {
      reset();
      setText("");
    }
    if (intoState && !intoRunning) intoHandle.reset();
    closePlaylistSheet();
  };
  const openInto = (id: string) => {
    intoHandle.reset();
    openPlaylist(id);
  };

  let hint = t("sources");
  let unread = false;
  if (pasted.kind === "url") {
    const source = t(`source.${pasted.source}`);
    unread = !pasted.readable;
    hint = pasted.readable ? t(pasted.album ? "recognizedAlbum" : "recognized", { source }) : pasted.source === "tentacle" ? t("notRecognized") : t("needsExtension");
  } else if (pasted.kind === "unknownUrl") {
    unread = true;
    hint = t("notRecognized");
  } else if (pasted.kind === "text") hint = t("recognizedText", { count: pasted.lines });

  const body = intoState ? (
    <IntoStatusView state={intoState} release={intoHandle.release} onHide={closePlaylistSheet} onCancel={intoHandle.cancel} onResume={intoFlow.resumeNow} onOpen={openInto} onRetry={intoHandle.reset} />
  ) : state === null ? (
    <>
      <ModeSwitch modes={modes} value={shown} onChange={setMode} />
      {shown === "album" ? <AlbumChoice into={!!into} onStart={intoFlow.startAlbum} /> : shown === "files" ? <FilesChoice into={!!into} onStart={intoFlow.startFiles} /> : (
        <>
          <Txt tone="ink2">{t("intro")}</Txt>
          <Field multiline label={t("fieldLabel")} value={text} onChange={setText} autoCorrect={false} autoCapitalize="none" placeholder={t("placeholder")} help={hint} error={unread ? hint : null} />
          {/* Le bouton d'abord : le clavier levé, il reste visible. */}
          <Button kind="action" size="big" wide icon="link-regular" disabled={!input} onPress={() => void go()}>{t("start")}</Button>
          <Txt kind="note" tone="ink3">{t(handle.outsideSupported ? "withOutside" : "libraryOnly")}</Txt>
        </>
      )}
    </>
  ) : running ? (
    <>
      <Txt kind="strong">{t(`step.${state.phase === "reading" || state.phase === "matching" || state.phase === "creating" || state.phase === "outside" ? state.phase : "reading"}`)}</Txt>
      {state.phase === "matching" && state.total > 0 ? <Txt kind="note" tone="ink3" num>{`${t("progress", { done: state.matched, total: state.total })} · ${t("foundSoFar", { count: state.found })}`}</Txt> : null}
      <Progress value={importFraction(state, handle.outsideSupported)} height={6} label={t("title")} />
      <Button wide onPress={closePlaylistSheet}>{t("hide")}</Button>
    </>
  ) : state.summary ? (
    <>
      <Title size="item">{t("doneTitle", { name: state.summary.name })}</Title>
      <ImportReportView summary={state.summary} />
      <Button kind="action" size="big" wide onPress={() => openPlaylist(state.summary!.playlistId)}>{t("open")}</Button>
    </>
  ) : (
    <>
      <Txt tone="bad" accessibilityRole="alert">{t(`failure.${state.failure ?? "network"}`)}</Txt>
      <Button kind="action" size="big" wide onPress={reset}>{t("retry")}</Button>
    </>
  );
  return (
    <Sheet visible={open} onClose={close} label={t("title")}>
      <SheetScroll>
        <SheetHead title={into ? t("intoTitle", { name: into.name }) : state?.name || t("title")} />
        <View style={st.body}>{body}</View>
      </SheetScroll>
    </Sheet>
  );
}

const st = StyleSheet.create({ body: { gap: 14 } });
