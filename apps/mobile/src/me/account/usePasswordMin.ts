import { useCoreQuery } from "@tentacle-tv/api-client";

const RULE = { domain: "accounts", type: "passwordRule" } as const;

/** Le plus court mot de passe que le serveur accepte, dit par le moteur ; `undefined` le temps qu'il réponde. */
export const usePasswordMin = (): number | undefined => useCoreQuery(RULE).data?.minLength;
