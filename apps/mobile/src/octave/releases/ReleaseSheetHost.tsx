/**
 * Octave mobile — l'HÔTE de la feuille « Importer une sortie », monté une fois au-dessus de la coquille (registre :
 * `overlays`). Sans extension qui en importe, rien n'est rendu. L'import vit dans le moteur (`useReleases.ts`) : refermer la feuille
 * le laisse travailler, et un avis dit sa fin (« Ouvrir l'album »). Un LIEN partagé part sans attendre (le partage EST le
 * geste) ; des FICHIERS partagés attendent « Importer » dans la feuille.
 */

import { useCallback, useEffect, useRef, useState } from "react";
import { AppState } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import type { OctaveReleaseLot } from "@tentacle-tv/core/generated/octave/OctaveReleaseLot";
import { rememberAlbumPreview } from "@tentacle-tv/shared/octave";
import type { MusicAlbum } from "@tentacle-tv/shared/music";
import { Sheet, SheetScroll } from "@/kit/shell";
import { haptic } from "@/utils/haptics";
import { showNotice } from "../pages/env/notices";
import { SheetHead } from "../pages/ui/SheetHead";
import { entityTarget, octavePaths } from "../route/octavePaths";
import { ReleaseFormView } from "./ReleaseFormView";
import { ReleaseProgressView } from "./ReleaseProgressView";
import { closeReleaseSheet, openReleaseSheet, takeReleasePrefill, useReleaseSheet } from "./releaseSheetStore";
import { pickPhoneAudio } from "./phoneReleaseFiles";
import { actOnReleases, followReleases, sortFiles, useReleaseSources, useReleasesNow } from "./useReleases";

export function ReleaseSheetHost() {
  const { t } = useTranslation("musicReleases");
  const router = useRouter();
  const { open, version } = useReleaseSheet();
  const sources = useReleaseSources();
  const { release: state, into } = useReleasesNow();
  const [link, setLink] = useState("");
  const [picked, setPicked] = useState<OctaveReleaseLot | null>(null);
  const openRef = useRef(open);
  openRef.current = open;

  const goTo = useCallback(
    (album: MusicAlbum) => {
      const target = entityTarget(album);
      if (!target) return;
      rememberAlbumPreview(target, album);
      router.push(octavePaths.album(target) as never);
    },
    [router],
  );
  // La fin d'un pas : un retour sous le doigt, et, feuille refermée pendant le travail, un avis qui mène à l'album. Une sortie
  // versée dans une playlist a sa feuille à elle (`playlists/sheets/importInto`).
  useEffect(() => followReleases((before, { release, into: filling }) => {
    if (!release || filling || release.phase === before.release?.phase) return;
    if (release.phase === "done") haptic("success");
    if (openRef.current) return;
    const album = release.album as unknown as MusicAlbum | null;
    if (release.phase === "done" && album) {
      showNotice("success", album.artists.map((a) => a.name).join(", "), { title: t("toastDone", { name: album.title }), action: { label: t("openAlbum"), onPress: () => goTo(album) } });
      void actOnReleases({ op: "clear" });
    } else if (release.phase === "failed") {
      showNotice("error", t(`refusal.${release.refusal ?? "failed"}`), { title: t("phase.failed") });
      void actOnReleases({ op: "clear" });
    } else if (release.phase === "paused") {
      showNotice("error", t("pausedHint"), { title: t("phase.paused"), action: { label: t("resume"), onPress: () => openReleaseSheet() } });
    }
  }), [goTo, t]);

  // Ce que la feuille reçoit (partage système), une fois par demande — seulement quand l'import est offert : une
  // demande arrivée avant la liste des extensions attend. Des fichiers s'ajoutent à ceux déjà choisis.
  const available = sources.length > 0;
  const files = useRef<OctaveReleaseLot["files"]>([]);
  files.current = picked?.files ?? [];
  useEffect(() => {
    if (!open || !available || state) return;
    const prefill = takeReleasePrefill();
    if (!prefill || prefill.kind === "empty") return;
    if (prefill.kind === "link") {
      setLink(prefill.url);
      if (prefill.autoStart) void actOnReleases({ op: "link", url: prefill.url });
    } else {
      void sortFiles([...files.current, ...prefill.files]).then((lot) => lot && setPicked(lot));
    }
  }, [available, open, state, version]);

  // Le système a suspendu l'app pendant un transfert (arrière-plan) : il repart seul au retour, de ce que le serveur
  // tient déjà — jamais du début.
  const paused = state?.phase === "paused" && !into;
  useEffect(() => {
    if (!paused) return;
    const sub = AppState.addEventListener("change", (next) => {
      if (next === "active") void actOnReleases({ op: "resume" });
    });
    return () => sub.remove();
  }, [paused]);

  if (!available) return null;
  const clear = () => {
    void actOnReleases({ op: "clear" });
    setLink("");
    setPicked(null);
  };
  const close = () => {
    if (state?.phase === "done" || state?.phase === "failed") clear();
    closeReleaseSheet();
  };
  const choose = () => {
    void pickPhoneAudio()
      .then((lot) => lot && setPicked(lot))
      .catch(() => showNotice("error", t("refusal.failed"), { title: t("title") }));
  };

  return (
    <Sheet visible={open} onClose={close} label={t("title")}>
      <SheetScroll>
        <SheetHead title={t(state?.phase === "done" ? "phase.done" : "title")} />
        {state === null ? (
          <ReleaseFormView
            sources={sources}
            link={link}
            onLink={setLink}
            picked={picked}
            onPick={choose}
            onClear={() => setPicked(null)}
            onImportLink={(url) => void actOnReleases({ op: "link", url })}
            onImportFiles={() => picked && void actOnReleases({ op: "files", files: picked.files })}
          />
        ) : (
          <ReleaseProgressView
            state={state}
            onHide={closeReleaseSheet}
            onCancel={() => void actOnReleases({ op: "cancel" })}
            onResume={() => void actOnReleases({ op: "resume" })}
            onOpen={(album) => {
              clear();
              closeReleaseSheet();
              goTo(album);
            }}
            onAnother={clear}
          />
        )}
      </SheetScroll>
    </Sheet>
  );
}
