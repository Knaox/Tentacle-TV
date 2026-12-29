import { useEffect, useRef, useState } from "react";
import type { TextInput } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import type { ConnectPublicUser } from "@tentacle-tv/core/generated/ConnectPublicUser";
import { JellyfinQuickConnectDoor } from "@/quickConnect/QuickConnectDoor";
import { shownAccounts, signInToJellyfin } from "../entry/connect";
import { failureText, hostOf } from "../entry/entryWords";
import { setJellyfinTarget, type JellyfinTarget } from "../entry/jellyfinTarget";
import { Gate } from "../gate/Gate";
import { GateButton } from "../gate/GateButton";
import { GateLink, GateNotice } from "../gate/GateLinks";
import { isSessionExpired } from "../sessionState";
import { AccountFaces } from "./AccountFaces";
import { CredentialFields } from "./CredentialFields";

/**
 * La connexion DIRECTE à un Jellyfin, sans serveur Tentacle : les comptes qu'il montre, puis le nom et le mot de
 * passe. Le mot de passe ne fait que passer — ni gardé, ni journalisé ; vide, Jellyfin l'accepte si le compte n'en a
 * pas. Ni « Créer un compte » ni « Mot de passe oublié » : ces gestes sont ceux d'un serveur Tentacle.
 */
export function JellyfinLogin({ target }: { target: JellyfinTarget }) {
  const { t } = useTranslation(["auth", "pairing"]);
  const router = useRouter();
  const secretField = useRef<TextInput>(null);
  const [accounts, setAccounts] = useState<ConnectPublicUser[]>([]);
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [secret, setSecret] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [expired] = useState(isSessionExpired);

  useEffect(() => {
    let shown = true;
    void shownAccounts(target.baseUrl).then((found) => { if (shown) setAccounts(found); });
    return () => { shown = false; };
  }, [target.baseUrl]);

  const signIn = async (name: string, word: string) => {
    if (busy || !name.trim()) return;
    setError(null);
    setBusy(true);
    try {
      await signInToJellyfin(target, name.trim(), word);
    } catch (refusal) {
      setError(await failureText(refusal, "jellyfin", t));
      setBusy(false);
    }
  };

  const pick = (account: ConnectPublicUser) => {
    setUsername(account.name);
    setPassword("");
    setError(null);
    // Un compte sans mot de passe s'ouvre d'un appui, comme sur l'écran de Jellyfin.
    if (account.hasPassword) secretField.current?.focus();
    else void signIn(account.name, "");
  };

  return (
    <Gate title={t("auth:signInTitle")} lead={`${t("auth:directSignInSubtitle")}.`} shy={secret}>
      {accounts.length > 0 ? (
        <AccountFaces accounts={accounts} baseUrl={target.baseUrl} chosen={username} disabled={busy} onPick={pick} />
      ) : null}
      <CredentialFields
        username={username}
        password={password}
        onUsername={setUsername}
        onPassword={(text) => { setPassword(text); setError(null); }}
        onSubmit={() => void signIn(username, password)}
        onSecret={setSecret}
        editable={!busy}
        passwordRef={secretField}
        passwordHelp={t("pairing:directPasswordOptional")}
        placeholders={{ username: t("auth:jellyfinUsernamePlaceholder"), password: t("auth:jellyfinPasswordPlaceholder") }}
      />
      {error ? <GateNotice>{error}</GateNotice> : expired ? <GateNotice tone="ink2">{t("auth:sessionExpired")}</GateNotice> : null}
      <GateButton busy={busy} disabled={!username.trim()} onPress={() => void signIn(username, password)}>{t("auth:signIn")}</GateButton>
      <JellyfinQuickConnectDoor baseUrl={target.baseUrl} />
      <GateLink
        center
        before={target.name ? `${target.name}, ${hostOf(target.baseUrl)}` : hostOf(target.baseUrl)}
        onPress={() => { setJellyfinTarget(null); router.replace("/(auth)/server-setup"); }}
      >
        {t("auth:changeServer")}
      </GateLink>
    </Gate>
  );
}
