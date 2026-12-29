import { useEffect, useImperativeHandle } from "react";
import { TentacleCast } from "../../../modules/tentacle-cast";
import type { NativeSurfaceProps } from "./surface";

/**
 * Une TÉLÉ (Google Cast, Android) est un lecteur comme un autre, que le moteur mène en natif : elle reçoit l'ouverture, dit ce
 * qu'elle fait, sans l'app. Rien à dessiner ici : l'image est chez elle, le téléphone montre ses commandes par-dessus.
 */
export function CastSurface({ ref, session }: Pick<NativeSurfaceProps, "ref" | "session">) {
  useImperativeHandle(ref, () => ({ release: TentacleCast.endSession, enterPictureInPicture: () => undefined }), []);
  useEffect(() => {
    TentacleCast.attach(session);
    return TentacleCast.detach;
  }, [session]);
  return null;
}
