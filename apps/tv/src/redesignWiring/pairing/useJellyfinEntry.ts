import { useCallback, useMemo, useState } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { useJellyfinClient, useTentacleConfig } from "@tentacle-tv/api-client";
import { adoptDirectAccount } from "../../auth/directAccounts";
import type { JellyfinToJoin } from "../../auth/directLaunch";
import { sessionOwnerOf } from "../../auth/sessionOwner";
import type { PairingFlow } from "../../hooks/usePairingFlow";
import { readPairedName } from "../../hooks/usePairedAccount";
import type { PairingStep, ServerKind, ServerKinds } from "../../redesign/screens/pairing/pairingTypes";
import { useDirectFlow, type DirectFlow } from "./useDirectFlow";
import { useDirectOffered } from "./useDirectOffered";

/**
 * Un Jellyfin en DIRECT à l'étape du serveur, posé sur l'automate du jumelage : le choix « Serveur Tentacle / Jellyfin »,
 * et ce que l'écran montre et envoie quand c'est Jellyfin. Tout est `null` ou absent tant que ce n'est pas le cas : le
 * chemin d'un serveur Tentacle reste celui de toujours.
 */
export interface JellyfinEntry {
  /** Le choix, là où le moteur sait se connecter en direct. */
  kinds: ServerKinds | undefined;
  /** L'étape à montrer à la place de celle du jumelage. */
  step: PairingStep | null;
  changeUrl: ((url: string) => void) | null;
  submitUrl: (() => void) | null;
  login: Pick<DirectFlow, "changeUsername" | "changePassword" | "submitLogin"> | null;
  /** Retour, depuis les identifiants : la saisie du serveur. */
  leave: (() => void) | null;
  /** Le compte qui vient d'entrer : « Bonsoir … ». */
  account: { id: string; name: string } | null;
}

export function useJellyfinEntry(flow: PairingFlow, target: JellyfinToJoin | null): JellyfinEntry {
  const { storage } = useTentacleConfig();
  const jfClient = useJellyfinClient();
  const queryClient = useQueryClient();
  const offered = useDirectOffered();
  const [kind, setKind] = useState<ServerKind>(target ? "jellyfin" : "tentacle");
  const [account, setAccount] = useState<JellyfinEntry["account"]>(null);

  const onConnected = useCallback(() => {
    adoptDirectAccount({ jfClient, storage, queryClient });
    const owner = sessionOwnerOf(storage, jfClient.getDeviceId());
    setAccount({ id: owner?.userId ?? "", name: readPairedName(storage.getItem("tentacle_user")) ?? "" });
  }, [jfClient, storage, queryClient]);
  const { changeUrl, openServer, serverUrl } = flow;
  const onTentacle = useCallback((url: string) => {
    setKind("tentacle");
    changeUrl(url);
    void openServer(url);
  }, [changeUrl, openServer]);
  const direct = useDirectFlow({ target, onConnected, onTentacle });
  const { typed, submitServer, leave } = direct;

  const choose = useCallback((next: ServerKind) => {
    setKind(next);
    // Le refus de l'autre serveur ne concerne plus celui-ci ; l'adresse tapée, elle, reste.
    typed();
    changeUrl(serverUrl);
  }, [typed, changeUrl, serverUrl]);
  const kinds = useMemo(() => (offered ? { value: kind, onChange: choose } : undefined), [offered, kind, choose]);
  const onServer = flow.step === "manualServer" && kind === "jellyfin" && (offered || target !== null);
  const signingIn = onServer && direct.signingInTo !== null;
  return {
    kinds,
    step: onServer ? direct.stepOn(serverUrl) : null,
    changeUrl: onServer ? (url) => { typed(); changeUrl(url); } : null,
    submitUrl: onServer ? () => void submitServer(serverUrl) : null,
    login: signingIn ? direct : null,
    leave: signingIn ? leave : null,
    account,
  };
}
