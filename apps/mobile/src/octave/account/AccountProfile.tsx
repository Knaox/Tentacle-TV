/**
 * Octave (mobile) — qui écoute : le visage (le toucher mène à « Votre photo »), changer de profil, SON code PIN, la famille (sa page,
 * DANS Octave). Ce qui paraît vient de `accountHubRows.ts` ; chaque geste est celui de Tentacle, jamais une copie.
 */
import { memo, useMemo, useState } from "react";
import { useRouter, type Href } from "expo-router";
import { useTranslation } from "react-i18next";
import { useTentacleConfig } from "@tentacle-tv/api-client";
import { octavePaths } from "@tentacle-tv/shared/octave/mode";
import { MyFace } from "@/family/face/ProfileFace";
import { useMyFace } from "@/family/face/useMyFace";
import { OwnPinSheet } from "@/family/page/PinSheet";
import { openProfileSwitcher } from "@/family/profiles/profileSwitcherStore";
import { useFamilyPage } from "@/family/useFamilyPage";
import { Caption, Panel, Row, Tag } from "@/kit";
import { usePendingFamilyInvitationCount } from "@/screens/profile/familyEntryHooks";
import { useProfileContext } from "@/screens/profile/useProfileContext";
import { accountCatalogIds, accountProfileRows } from "./accountHubRows";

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
  const { storage } = useTentacleConfig();
  const face = useMyFace();
  const ctx = useProfileContext();
  const pin = useOwnPin();
  const invites = usePendingFamilyInvitationCount();
  const [pinOpen, setPinOpen] = useState(false);
  const online = !ctx.offline;
  const rows = useMemo(() => accountProfileRows({ catalogIds: accountCatalogIds(ctx), pin, online }), [ctx, pin, online]);
  const host = serverHost(storage.getItem("tentacle_server_url") ?? "");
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
                key={row} title={t("profile.manage")} note={t("account.manageHint")} right={invites > 0 ? <Tag tone="key">{String(invites)}</Tag> : undefined}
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
