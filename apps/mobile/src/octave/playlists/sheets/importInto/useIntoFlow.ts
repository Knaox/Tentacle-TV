/**
 * Octave mobile — un album ou des fichiers vers une playlist, côté feuille : lancer, reprendre SEUL un envoi en pause au retour au
 * premier plan, et — feuille refermée pendant le travail — un avis qui dit la fin et mène à la playlist. Tout le reste est au
 * moteur (`octave.releaseAct` : trier, envoyer, ranger dans l'ordre), et continue feuille fermée.
 */

import { useCallback, useEffect, type MutableRefObject } from "react";
import { AppState } from "react-native";
import { useTranslation } from "react-i18next";
import type { OctaveImportTarget } from "@tentacle-tv/core/generated/octave/OctaveImportTarget";
import type { OctaveIntoView } from "@tentacle-tv/core/generated/octave/OctaveIntoView";
import type { OctaveReleaseLot } from "@tentacle-tv/core/generated/octave/OctaveReleaseLot";
import type { OctaveReleaseView } from "@tentacle-tv/core/generated/octave/OctaveReleaseView";
import type { MusicAlbum } from "@tentacle-tv/shared/music";
import { haptic } from "@/utils/haptics";
import { showNotice } from "../../../pages/env/notices";
import { actOnReleases, followReleases, useFilesInto, useReleasesNow } from "../../../releases/useReleases";

export interface IntoPlaylist {
  playlistId: string;
  name: string;
}

export interface IntoHandle {
  /** « Fichiers » s'offre : l'extension en importe, et les ajoute à une playlist. */
  filesAvailable: boolean;
  state: OctaveIntoView | null;
  /** L'envoi des fichiers, pour la barre et « Reprendre ». */
  release: OctaveReleaseView | null;
  cancel: () => void;
  reset: () => void;
}

const cancel = () => void actOnReleases({ op: "cancel" });
const reset = () => void actOnReleases({ op: "clear" });
const resumeNow = () => void actOnReleases({ op: "resume" });

export function useIntoFlow(openRef: MutableRefObject<boolean>, openPlaylist: (id: string) => void, into: IntoPlaylist | null) {
  const { t, i18n } = useTranslation("musicImport");
  const { release, into: state } = useReleasesNow();
  const filesAvailable = useFilesInto();

  useEffect(() => followReleases((before, { into: next }) => {
    if (!next || next.phase === before.into?.phase) return;
    if (next.phase === "done") haptic("success");
    if (openRef.current) return;
    if (next.phase === "done" && next.result) {
      const { playlistId, name, added } = next.result;
      showNotice("success", t("intoDone", { count: added, name }), { title: t("toastDone", { name }), action: { label: t("open"), onPress: () => openPlaylist(playlistId) } });
      reset();
    } else if (next.phase === "failed") {
      showNotice("error", next.failure === "empty" || next.failure === "network" ? t(`intoFailure.${next.failure}`) : t("intoFailure.failed"), { title: t("title") });
      reset();
    }
  }), [openPlaylist, openRef, t]);

  // Un envoi en pause (réseau coupé, app en arrière-plan) repart seul au retour au premier plan.
  const paused = state?.phase === "paused";
  useEffect(() => {
    if (!paused) return;
    const sub = AppState.addEventListener("change", (next) => {
      if (next === "active") resumeNow();
    });
    return () => sub.remove();
  }, [paused]);

  const target = useCallback(
    (name: string | null): OctaveImportTarget =>
      into
        ? { kind: "existing", playlistId: into.playlistId, name: into.name }
        : { kind: "new", name, fallbackName: t("defaultName", { date: new Intl.DateTimeFormat(i18n.language, { day: "numeric", month: "long" }).format(new Date()) }) },
    [i18n.language, into, t],
  );
  const startAlbum = useCallback((album: MusicAlbum) => void actOnReleases({ op: "album", album: album as unknown as Record<string, unknown>, into: target(null) }), [target]);
  const startFiles = useCallback((lot: OctaveReleaseLot, name: string) => void actOnReleases({ op: "files", files: lot.files, into: target(name || null) }), [target]);

  const handle: IntoHandle = { filesAvailable, state, release: state?.source === "files" ? release : null, cancel, reset };
  return { handle, startAlbum, startFiles, resumeNow };
}
