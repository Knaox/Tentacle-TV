import type { FamilyProfileColor } from "@tentacle-tv/shared";
import type { OwnPinSubmit, ProfileRefusal } from "@tentacle-tv/tv-core";

/** À qui est le code qu'on pose, et qui le juge : le serveur Tentacle (Famille), ou le moteur sans lui. */
export interface OwnPinPort {
  who: { id: string; name: string; color: FamilyProfileColor; avatarUri?: string; hasPin: boolean } | null;
  /** Enregistre, change ou retire ; `null` : c'est fait. */
  save: (submit: OwnPinSubmit) => Promise<ProfileRefusal | null>;
}
