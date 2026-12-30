import { useEffect, useState } from "react";
import type { PairingCode } from "../../hooks/usePairingCode";

/** Un code tel que l'écran du jumelage le montre : le code, son QR code, et si celui d'avant a été refusé. */
export interface ShownCode extends PairingCode {
  /** Le texte du QR code (il ouvre l'app mobile) ; absent tant qu'aucun code n'est affiché. */
  qrLink?: string;
  /** La demande précédente a été refusée sur le téléphone : ce code-ci la remplace. */
  denied?: boolean;
}

/** Les secondes qui restent à un code de `lifetimeS`, depuis qu'il est affiché ; `lifetimeS` quand aucun ne l'est. */
export function useSecondsLeft(shown: string | null, lifetimeS: number): number {
  const [left, setLeft] = useState(lifetimeS);
  useEffect(() => {
    setLeft(lifetimeS);
    if (!shown) return undefined;
    const until = Date.now() + lifetimeS * 1000;
    const timer = setInterval(() => {
      const seconds = Math.max(0, Math.ceil((until - Date.now()) / 1000));
      setLeft(seconds);
      if (seconds === 0) clearInterval(timer);
    }, 1000);
    return () => clearInterval(timer);
  }, [shown, lifetimeS]);
  return left;
}
