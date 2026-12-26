import { useState } from "react";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { signInErrorText } from "@/problems/signInMessage";
import { QuickConnectDoor } from "@/quickConnect/QuickConnectDoor";
import { signInToServer } from "@/session/engineSession";
import { hostOf } from "../entry/entryWords";
import { Gate } from "../gate/Gate";
import { GateButton } from "../gate/GateButton";
import { GateLink, GateLinks, GateNotice } from "../gate/GateLinks";
import { isSessionExpired } from "../sessionState";
import { CredentialFields } from "./CredentialFields";

/**
 * « Bon retour » : la connexion par le serveur Tentacle. Connecté, la garde (`AuthRedirect`) mène à l'accueil dès
 * que le moteur a ouvert la session. La connexion rapide est entre le bouton et les liens, si ce serveur l'offre.
 */
export function TentacleLogin({ serverUrl }: { serverUrl: string }) {
  const { t } = useTranslation("auth");
  const router = useRouter();
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [secret, setSecret] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  // Arrivé ici parce que la session a pris fin : le dire, plutôt qu'un formulaire muet.
  const [expired] = useState(isSessionExpired);

  const submit = async () => {
    if (busy || !username.trim() || !password) return;
    setError(null);
    setBusy(true);
    try {
      await signInToServer(username.trim(), password);
    } catch (refusal) {
      setError(signInErrorText(refusal, t));
      setBusy(false);
    }
  };

  return (
    <Gate title={t("signInTitle")} lead={`${t("signInSubtitle")}.`} shy={secret}>
      <CredentialFields
        username={username}
        password={password}
        onUsername={setUsername}
        onPassword={(text) => { setPassword(text); setError(null); }}
        onSubmit={() => void submit()}
        onSecret={setSecret}
        editable={!busy}
        placeholders={{ username: t("usernamePlaceholder"), password: t("passwordPlaceholder") }}
      />
      {error ? <GateNotice>{error}</GateNotice> : expired ? <GateNotice tone="ink2">{t("sessionExpired")}</GateNotice> : null}
      <GateButton busy={busy} disabled={!username.trim() || !password} onPress={() => void submit()}>{t("signIn")}</GateButton>
      <QuickConnectDoor serverUrl={serverUrl} />
      <GateLinks>
        <GateLink onPress={() => router.push("/(auth)/forgot-password")}>{t("forgotPassword")}</GateLink>
        <GateLink onPress={() => router.push("/(auth)/register")}>{t("createAccount")}</GateLink>
      </GateLinks>
      <GateLink center before={hostOf(serverUrl)} onPress={() => router.replace("/(auth)/server-setup")}>{t("changeServer")}</GateLink>
    </Gate>
  );
}
