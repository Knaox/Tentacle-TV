/**
 * Octave mobile — IMPORTER une playlist. Trois voies : « Lien ou liste » (`useLinkImport` : un lien Spotify, Apple Music, Deezer,
 * celui d'un ami sur SON Tentacle, ou une liste collée), « Un album » et « Fichiers » du téléphone (`importInto/`) ; ouverte depuis
 * une playlist, la feuille y verse un album ou des fichiers. Refermée pendant le travail, un avis dit la fin et mène à la playlist.
 * Sans la capacité `music.playlistImport`, aucune entrée n'est offerte.
 * `autoStart` (partage système vers Tentacle TV : le partage EST le geste) : un lien lisible part aussitôt ; un lien que rien ne lit
 * encore reste collé, en attente d'« Importer ».
 */

import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { octavePaths } from "@tentacle-tv/shared/octave/mode";
import { Sheet, SheetScroll } from "@/kit/shell";
import { haptic } from "@/utils/haptics";
import { showNotice } from "../../pages/env/notices";
import { SheetHead } from "../../pages/ui/SheetHead";
import { closePlaylistSheet } from "./playlistSheetStore";
import { AlbumChoice } from "./importInto/AlbumChoice";
import { FilesChoice } from "./importInto/FilesChoice";
import { IntoStatusView } from "./importInto/IntoStatusView";
import { inputOf, LinkForm, LinkProgress } from "./LinkForm";
import { ModeSwitch, type ImportMode } from "./importInto/ModeSwitch";
import { useIntoFlow, type IntoPlaylist } from "./importInto/useIntoFlow";
import { pastedOf, useLinkImport } from "./useLinkImport";

export function ImportFlow({ open, prefill, autoStart, into = null }: { open: boolean; prefill?: string; autoStart?: boolean; into?: IntoPlaylist | null }) {
  const { t } = useTranslation("musicImport");
  const router = useRouter();
  const handle = useLinkImport();
  const [text, setText] = useState("");
  const [mode, setMode] = useState<ImportMode>("link");
  const openRef = useRef(open);
  openRef.current = open;
  const { view, start, reset } = handle;
  useEffect(() => {
    if (open && prefill && view === null) setText(prefill);
  }, [open, prefill, view]);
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

  // La fin se dit une fois : sous la feuille ouverte, par ce qu'elle montre ; refermée, par un avis.
  const said = useRef<string | null>(null);
  const { phase, report, failure } = view ?? { phase: null, report: null, failure: null };
  useEffect(() => {
    if (phase !== "done" && phase !== "failed") {
      said.current = null;
      return;
    }
    if (said.current === phase) return;
    said.current = phase;
    if (phase === "done") haptic("success");
    if (openRef.current) return;
    if (report) showNotice("success", t("report.kept", { kept: report.kept, count: report.total }), { title: t("toastDone", { name: report.name }), action: { label: t("open"), onPress: () => openPlaylist(report.playlistId) } });
    else showNotice("error", t(`failure.${failure ?? "network"}`), { title: t("title") });
    reset();
    setText("");
  }, [failure, openPlaylist, phase, report, reset, t]);

  // Un même lien partagé ne part qu'une fois, même si la feuille se rouvre avec lui.
  const autoStarted = useRef<string | null>(null);
  const { available } = handle;
  useEffect(() => {
    if (!open || !autoStart || !prefill || !available || view !== null || autoStarted.current === prefill) return;
    void pastedOf(prefill).then((pasted) => {
      const input = pasted.kind === "url" ? inputOf(pasted) : null;
      if (!input || autoStarted.current === prefill) return;
      autoStarted.current = prefill;
      start(input);
    });
  }, [autoStart, available, open, prefill, start, view]);

  if (!shown) return null;
  const intoState = intoHandle.state;
  const intoRunning = intoState !== null && intoState.phase !== "done" && intoState.phase !== "failed";
  const close = () => {
    if (phase === "done" || phase === "failed") {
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

  const body = intoState ? (
    <IntoStatusView state={intoState} release={intoHandle.release} onHide={closePlaylistSheet} onCancel={intoHandle.cancel} onResume={intoFlow.resumeNow} onOpen={openInto} onRetry={intoHandle.reset} />
  ) : view ? (
    <LinkProgress view={view} onHide={closePlaylistSheet} onOpen={openPlaylist} onRetry={reset} />
  ) : (
    <>
      <ModeSwitch modes={modes} value={shown} onChange={setMode} />
      {shown === "album" ? <AlbumChoice into={!!into} onStart={intoFlow.startAlbum} /> : shown === "files" ? <FilesChoice into={!!into} onStart={intoFlow.startFiles} /> : (
        <LinkForm text={text} onText={setText} takesAbsent={handle.takesAbsent} onStart={start} />
      )}
    </>
  );
  return (
    <Sheet visible={open} onClose={close} label={t("title")}>
      <SheetScroll>
        <SheetHead title={into ? t("intoTitle", { name: into.name }) : view?.name || t("title")} />
        <View style={st.body}>{body}</View>
      </SheetScroll>
    </Sheet>
  );
}

const st = StyleSheet.create({ body: { gap: 14 } });
