/**
 * LE FILM EN COULEURS, conduit : le moteur dit quelles planches il lui manque, l'app les lit une à une et lui en prête les
 * pixels ; il garde les couleurs pour toujours. Une planche pèse environ 2 Mo : la règle « Wi-Fi seulement »
 * des titres gardés vaut ici, l'économie de données aussi, et rien ne se lit quand la fiche n'est plus devant.
 */
import { useEffect, useRef, useState } from "react";
import { Image } from "expo-image";
import { askCore, readyCoreDoor, useCoreQuery, useCoreScreenActive } from "@tentacle-tv/api-client";
import { readPixels } from "@tentacle-tv/core-native";
import type { TitleReel } from "@tentacle-tv/core/generated/TitleReel";
import { useCellularAck } from "@/offline/deviceSettings";
import { useWifiOnly } from "@/offline/settings";
import { wifiBlocked } from "@/offline/transferGate";
import { useConnectivity } from "@/offline/useConnectivity";
import { useDataSaverActive } from "@/offline/useDataSaver";

/** Une planche de dix vignettes sur dix : seize pixels par vignette suffisent à sa couleur. */
const SIDE = 160;
/** Assez pour `SIDE`, sans décoder une planche de 3 200 points. */
const LOADED = { maxWidth: 640, maxHeight: 640 };

export interface Reel {
  data: TitleReel | undefined;
  /** Les planches se lisent : le ruban arrive. */
  coming: boolean;
}

/** `wanted` : la rangée approche de l'écran. Rien ne se demande avant. */
export function useReel(itemId: string, wanted: boolean): Reel {
  const { data, reload } = useCoreQuery(wanted ? { domain: "library", type: "titleReel", itemId } : null);
  const { networkType } = useConnectivity();
  // Un réseau pas encore reconnu ne lance rien (la règle de `transfersAllowedNow`).
  const blocked = wifiBlocked({ wifiOnly: useWifiOnly(), networkType, cellularAck: useCellularAck() }) || networkType === "unknown";
  const saving = useDataSaverActive();
  const front = useCoreScreenActive();
  const [failed, setFailed] = useState(false);
  const again = useRef(reload);
  again.current = reload;
  const wants = data?.wants;
  const allowed = !blocked && !saving && !failed;
  const reads = allowed && front && !!wants && wants.length > 0;
  useEffect(() => {
    const door = readyCoreDoor();
    if (!reads || !wants || !door) return undefined;
    let left = false;
    void (async () => {
      for (const { index, url } of wants) {
        if (left) return;
        const pixels = await Image.loadAsync({ uri: url }, LOADED).then((image) => readPixels(image, SIDE)).catch(() => "");
        if (left) return;
        const answer = pixels ? await askCore(door, { domain: "library", type: "titleReelLearn", itemId, index, pixels, width: SIDE, height: SIDE }) : null;
        // Une planche illisible : pas de ruban aujourd'hui, et pas de place gardée pour lui.
        if (!answer?.ok) { setFailed(true); return; }
      }
      if (!left) void again.current();
    })();
    return () => { left = true; };
  }, [reads, wants, itemId]);
  return { data, coming: allowed && !!wants && wants.length > 0 };
}
