/**
 * Octave (mobile) — qui écoute : le visage (le toucher mène à « Votre photo »), changer de profil, SON code PIN, la famille (sa page,
 * DANS Octave). Ce qui paraît vient de `accountHubRows.ts` ; chaque geste est celui de Tentacle, jamais une copie.
 */
import { memo, useMemo, useState } from "react";
import { useRouter, type Href } from "expo-router";
import { useTranslation } from "react-i18next";
import { useAppSession } from "@/session/useAppSession";
import { octavePaths } from "../route/octavePaths";
import { MyFace } from "@/family/face/ProfileFace";
import { useMyFace } from "@/family/face/useMyFace";
import { OwnPinSheet } from "@/family/page/PinSheet";
import { useActiveProfile } from "@/family/profiles/profileSessionState";
import { openProfileSwitcher } from "@/family/profiles/profileSwitcherStore";
import { useCanSwitchProfile } from "@/family/useCanSwitchProfile";
import { useFamilyAvailability } from "@/family/useFamilyAvailability";
import { useFamilyEntry } from "@/family/useFamilyEntry";
import { useFamilyPage } from "@/family/useFamilyPage";
import { Caption, Panel, Row, Tag } from "@/kit";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { accountProfileRows } from "./accountHubRows";

/** Le serveur tel qu'on le reconnaît : son hôte, sans schéma ni chemin. */
function serverHost(url: string): string {
  return url.replace(/^[a-z]+:\/\//i, "").replace(/\/.*$/, "");
}

/** Son code PIN : `null` tant que la Famille n'a pas répondu (rien ne paraît, rien ne clignote). */
function useOwnPin(): { shown: boolean; hasPin: boolean } | null {
  const page = useFamilyPage().data;
  return useMemo(() => (page ? { shown: page.ownPin !== null, hasPin: page.ownPin?.hasPin ?? false } : null), [page]);
}

export const AccountProfile = memo(function AccountProfile() {
  const { t } = useTranslation("octaveShell");
  const router = useRouter();
  const { serverUrl } = useAppSession();
  const face = useMyFace();
  const pin = useOwnPin();
  const family = useFamilyAvailability().available;
  const entry = useFamilyEntry();
  const canSwitch = useCanSwitchProfile();
  const profileSession = useActiveProfile() !== null;
  const [pinOpen, setPinOpen] = useState(false);
  const online = !useOfflineMode();
  const rows = accountProfileRows({ family, canSwitch, entry: entry.shown, profileSession, pin, online });
  const host = serverHost(serverUrl ?? "");
  return (
    <>
      <Caption>{t("account.profileGroup")}</Caption>
      <Panel>
        {/* Hors ligne, la photo ne se change pas : un visage, rien à toucher. */}
        <Row title={face?.name ?? ""} note={host || undefined} left={<MyFace size={48} />} hint={online ? t("account.photoHint") : undefined} onPress={online ? () => router.push("/avatars") : undefined} />
        {rows.map((row) => {
          switch (row) {
            case "switchProfile": return <Row key={row} title={t("profile.switch")} onPress={openProfileSwitcher} />;
            case "pin": return <Row key={row} title={t("account.pin")} note={t(pin?.hasPin ? "account.pinOn" : "account.pinOff")} onPress={() => setPinOpen(true)} />;
            case "manageProfiles": return (
              <Row
                key={row} title={t("profile.manage")} note={t("account.manageHint")} right={entry.invitations > 0 ? <Tag tone="key">{String(entry.invitations)}</Tag> : undefined}
                onPress={() => router.push(octavePaths.profiles as Href)}
              />
            );
          }
        })}
      </Panel>
      {pinOpen ? <OwnPinSheet hasPin={pin?.hasPin ?? false} onClose={() => setPinOpen(false)} /> : null}
    </>
  );
});
