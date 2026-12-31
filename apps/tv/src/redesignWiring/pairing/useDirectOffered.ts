import { useEffect, useState } from "react";
import { askEngine } from "../../core/askEngine";

/** Un Jellyfin peut-il se choisir à l'entrée ? Le moteur est là, et la connexion directe y est compilée : c'est lui qui le dit. */
export function useDirectOffered(): boolean {
  const [offered, setOffered] = useState(false);
  useEffect(() => {
    let here = true;
    void askEngine({ domain: "connect", type: "entry" }).then((entry) => {
      if (here && entry.ok) setOffered(entry.data.directOffered);
    });
    return () => { here = false; };
  }, []);
  return offered;
}
