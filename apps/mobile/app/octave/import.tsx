import { useEffect, useState } from "react";
import { Redirect, useLocalSearchParams } from "expo-router";
import { sharedAudioFiles } from "@tentacle-tv/shared/octave/mode";
import { setOctaveMode, useOctaveStorageRead } from "@/octave/mode/octaveModeStore";
import { openPlaylistSheet } from "@/octave/playlists";
import { openReleaseSheet } from "@/octave/releases";
import { adoptSharedFiles } from "@/octave/releases/phoneReleaseFiles";
import { octavePaths } from "@/octave/route/octavePaths";
import { arrivalOf } from "@/octave/share/arrival";
import { unseal } from "@/octave/share/sealedShare";

/**
 * Octave — `tentacle://octave/import`, ce que le système remet à l'app :
 * - `?share=<lien>` : « Ouvrir dans l'app Tentacle » de la page d'un lien de playlist partagée ;
 * - `?shared=<texte>` : le PARTAGE SYSTÈME vers Tentacle TV (feuille de partage d'iOS, intent `SEND` d'Android), le texte tel
 *   quel : une playlist, une sortie Bandcamp, un titre Shazam, la page d'ouverture d'un serveur ;
 * - `?file=…` (répété) : des FICHIERS AUDIO partagés, copiés dans le cache de l'app, puis la feuille « Importer une sortie ».
 *
 * Ce qu'un lien ou un texte veut dire, le MOTEUR le dit (`octave.arrival`), droit d'importer le lien d'un autre Tentacle
 * compris : app fermée, la réponse vient dès qu'il est lancé. L'app passe en mode Octave SANS l'attendre : c'est ce mode qui
 * décide où elle s'ouvre.
 */
export default function OctaveImportRoute() {
  // App fermée, un lien monte cette page avant que le stockage soit relu : elle attend, sinon le mode allumé ici se perdait.
  return useOctaveStorageRead() ? <Arrival /> : null;
}

type Params = { share?: string; shared?: string; file?: string | string[]; fileName?: string | string[]; fileType?: string | string[] };

const text = (value: unknown): string | undefined => (typeof value === "string" && value !== "" ? value : undefined);

function Arrival() {
  const params = useLocalSearchParams<Params>();
  const [share, shared] = [text(unseal(params.share)), text(unseal(params.shared))];
  const fileParams = JSON.stringify([params.file, params.fileName, params.fileType].map((one) => unseal(one) ?? null));
  const said = share !== undefined || shared !== undefined;
  // Où aller ensuite ; `null` : le moteur ne l'a pas encore dit.
  const [next, setNext] = useState<string | null>(said ? null : octavePaths.library);
  useEffect(() => {
    if (!said) return;
    setNext(null);
    setOctaveMode(true);
    let here = true;
    void arrivalOf({ share, shared }).then((arrival) => {
      if (!here) return;
      if (arrival.kind === "importPlaylist") openPlaylistSheet({ kind: "import", prefill: arrival.link, autoStart: arrival.autoStart });
      if (arrival.kind === "importRelease") openReleaseSheet({ kind: "link", url: arrival.url, autoStart: true });
      setNext(arrival.kind === "open" ? arrival.path : octavePaths.library);
    });
    return () => { here = false; };
  }, [said, share, shared]);
  useEffect(() => {
    const [file, fileName, fileType] = JSON.parse(fileParams) as (string | string[] | undefined)[];
    const files = sharedAudioFiles({ file: file ?? undefined, fileName: fileName ?? undefined, fileType: fileType ?? undefined });
    if (files.length === 0) return;
    setOctaveMode(true);
    void adoptSharedFiles(files).then((adopted) => {
      if (adopted.length > 0) openReleaseSheet({ kind: "files", files: adopted });
    });
  }, [fileParams]);
  return next === null ? null : <Redirect href={next as never} />;
}
