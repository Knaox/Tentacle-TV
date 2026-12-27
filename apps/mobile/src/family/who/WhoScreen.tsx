/** « CHANGER DE PROFIL » : le même écran, monté du bas par-dessus la page qu'on quitte. « Annuler » la rend telle quelle. */
import { useCallback } from "react";
import { useLocalSearchParams, useRouter } from "expo-router";
import { useCoreQuery } from "@tentacle-tv/api-client";
import type { WhoTile } from "@tentacle-tv/core/generated/WhoTile";
import { useGoToRoot } from "@/kit/shell";
import { isOctaveMode } from "@/octave/mode/octaveModeStore";
import { homeAfterProfileSwitch, manageProfilesPath } from "@/octave/mode/profileSwitchPaths";
import { setManualOffline } from "@/offline/connectivityStore";
import { askFamily } from "../askFamily";
import { useFamilyEntry } from "../useFamilyEntry";
import { returnToAccountOffline } from "../profiles/returnToAccount";
import { arrived } from "./arrival";
import { signInOn } from "./signInOn";
import { WhoPicker } from "./WhoPicker";

export function WhoScreen() {
  const router = useRouter();
  const goToRoot = useGoToRoot();
  const { profile } = useLocalSearchParams<{ profile?: string }>();
  const board = useCoreQuery({ domain: "family", type: "whoBoard" });
  // « Gérer » ne mène nulle part quand la page Famille n'a rien à dire : elle se refermait aussitôt.
  const { shown: manages } = useFamilyEntry();

  const close = useCallback(() => {
    if (router.canGoBack()) router.back();
    else router.replace("/(tabs)" as never);
  }, [router]);
  const home = useCallback(() => {
    const octave = isOctaveMode();
    if (octave) router.replace(homeAfterProfileSwitch(octave) as never);
    else goToRoot("/");
  }, [router, goToRoot]);
  const opened = useCallback((tile: WhoTile, switched: boolean) => {
    // Son propre profil : la page d'avant est toujours là.
    if (switched) arrived(tile, home);
    else close();
  }, [close, home]);
  const manage = useCallback(() => router.replace(manageProfilesPath(isOctaveMode()) as never), [router]);
  const signIn = useCallback((serverUrl: string, name: string) => signInOn(serverUrl, name), []);
  const { reload: refresh } = board;
  const reload = useCallback(async () => {
    const { ok } = await askFamily({ domain: "family", type: "whoBoard" });
    if (ok) await refresh();
    return ok;
  }, [refresh]);
  const leave = useCallback(async () => {
    await returnToAccountOffline();
    setManualOffline(true);
    home();
  }, [home]);

  return (
    <WhoPicker
      board={board.data ?? null} failed={board.status === "refused"} wanted={profile ?? null} onOpened={opened} onSignIn={signIn}
      onReload={reload} onCancel={close} onManage={board.data?.manager && manages ? manage : undefined} onLeave={() => void leave()}
    />
  );
}
