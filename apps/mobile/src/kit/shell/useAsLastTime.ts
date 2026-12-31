import { useEffect, useMemo, useState } from "react";
import type { StorageAdapter } from "@tentacle-tv/api-client";
import { useAppStorage } from "@/providers/AppStorageContext";
import { useAppSession } from "@/session/useAppSession";
import { LAST_SHELL_KEY, lastOf, withLast, type ShellPiece } from "./lastShell";
import { setShell, useShell } from "./shellStore";

/** Le temps laissé à une réponse que personne n'annonce : ensuite, une pièce absente est vraiment absente. */
const OPENING_MS = 10_000;

/** Le serveur et le compte : le même compte n'a pas la même coquille en connexion directe. */
function useOwner(): string | null {
  const storage = useAppStorage();
  const user = useAppSession().userId;
  return user === null ? null : `${storage.getItem("tentacle_server_url") ?? ""}|${user}`;
}

/**
 * Une pièce de la coquille, telle qu'elle était la dernière fois tant que `now` n'est pas SU, puis telle qu'elle est.
 * `settled` : la réponse est arrivée (`false`, hors ligne aussi : rien ne se retient). Absent : personne ne le dit, une pièce
 * présente fait foi et une absence attend un peu.
 */
export function useAsLastTime<T>(piece: ShellPiece, now: T, settled?: boolean): T {
  const storage = useAppStorage();
  const owner = useOwner();
  const [waited, setWaited] = useState<string | null>(null);
  const untold = settled === undefined;
  useEffect(() => {
    if (!untold) return undefined;
    const timer = setTimeout(() => setWaited(owner), OPENING_MS);
    return () => clearTimeout(timer);
  }, [untold, owner]);
  const sure = settled ?? (Boolean(now) || (owner !== null && waited === owner));
  useEffect(() => { if (sure && owner !== null) keep(storage, owner, piece, now); }, [sure, now, storage, owner, piece]);
  const last = useMemo(
    () => (sure || owner === null ? undefined : (lastOf(storage.getItem(LAST_SHELL_KEY), owner, piece) as T | undefined)),
    [sure, storage, owner, piece],
  );
  return sure ? now : last ?? now;
}

function keep(storage: StorageAdapter, owner: string, piece: ShellPiece, value: unknown): void {
  const next = withLast(storage.getItem(LAST_SHELL_KEY), owner, piece, value);
  if (next !== null) storage.setItem(LAST_SHELL_KEY, next);
}

/** La colonne repliée par choix : à l'appareil, quel que soit le compte. */
const DEVICE = "device";

/** À poser avant le premier dessin de la coquille : la colonne reprend la largeur qu'elle avait, puis retient la sienne. */
export function useKeptColumn(): void {
  const storage = useAppStorage();
  useState(() => { if (lastOf(storage.getItem(LAST_SHELL_KEY), DEVICE, "thin") === true) setShell({ columnThin: true }); });
  const thin = useShell((s) => s.columnThin);
  useEffect(() => { keep(storage, DEVICE, "thin", thin); }, [storage, thin]);
}
