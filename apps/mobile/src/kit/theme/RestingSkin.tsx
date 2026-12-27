import { useEffect } from "react";
import { setRestingFaces } from "./restingFace";
import { useLooks } from "./useLooks";

const ASKED = [{ id: "", place: "page" }, { id: "", place: "frame" }] as const;

/** Une fois, à la racine : demande le thème du profil, et le redonne quand il change. */
export function RestingSkin() {
  const looks = useLooks(ASKED);
  useEffect(() => { if (looks) setRestingFaces(looks[0], looks[1]); }, [looks]);
  return null;
}
