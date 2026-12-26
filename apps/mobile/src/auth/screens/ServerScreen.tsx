import { useEffect, useState } from "react";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import type { ConnectServer } from "@tentacle-tv/core/generated/ConnectServer";
import { Field, Panel, Row } from "@/kit";
import { QuickConnectFirst } from "@/quickConnect/QuickConnectDoor";
import { chooseServer, leaveServer } from "@/session/engineSession";
import { directOffered, identifyAddress, offeredServers } from "../entry/connect";
import { addressFailureText, hostOf } from "../entry/entryWords";
import { setJellyfinTarget } from "../entry/jellyfinTarget";
import { Gate } from "../gate/Gate";
import { GateButton } from "../gate/GateButton";
import { LanguageLine } from "../gate/LanguageLine";
import { EngineRefusal } from "../signInFailure";

/**
 * « Où habite votre serveur ? » — un seul champ. Le moteur essaie l'adresse comme serveur Tentacle ET comme
 * Jellyfin, de front, et dit ce qu'elle est : l'utilisateur n'a pas à le savoir. Dessous, les Jellyfin que
 * l'appareil connaît ou que le réseau annonce ; aucun, et rien ne s'affiche.
 */
export function ServerScreen() {
  const { t } = useTranslation(["auth", "pairing"]);
  const router = useRouter();
  const [address, setAddress] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [direct, setDirect] = useState(false);
  const [offered, setOffered] = useState<ConnectServer[]>([]);

  useEffect(() => {
    let shown = true;
    void directOffered().then(async (offers) => {
      if (!shown || !offers) return;
      setDirect(true);
      const servers = await offeredServers();
      if (shown) setOffered(servers);
    });
    return () => { shown = false; };
  }, []);

  const open = async (typed: string) => {
    if (busy || !typed.trim()) return;
    setError(null);
    setBusy(true);
    try {
      const found = await identifyAddress(typed);
      if (found.kind === "tentacle" && found.url) {
        await chooseServer(found.url);
        setJellyfinTarget(null);
      } else if (found.kind === "jellyfin" && found.jellyfin) {
        const { url, name, version } = found.jellyfin;
        // Le serveur Tentacle d'avant s'en va : son adresse gardée recevrait encore les appels de l'app.
        await leaveServer();
        setJellyfinTarget({ baseUrl: url, name, version });
      } else {
        setError(addressFailureText(found, t));
        setBusy(false);
        return;
      }
      // Trouvé : l'attente reste jusqu'à la page suivante, le bouton ne se rallume pas en partant.
      router.replace("/(auth)/login");
    } catch (refusal) {
      setError(t(refusal instanceof EngineRefusal && refusal.code === "invalid_url" ? "auth:invalidUrl" : "auth:serverNotFoundRetry"));
      setBusy(false);
    }
  };

  return (
    <Gate title={t("auth:serverHomeTitle")} lead={t("auth:serverHomeLead")}>
      <Field
        label={t(direct ? "auth:serverAddressAny" : "auth:serverAddress")}
        value={address}
        onChange={(text) => { setAddress(text); setError(null); }}
        placeholder={t("auth:serverUrlPlaceholder")}
        help={direct ? t("auth:serverUrlHintAny") : undefined}
        error={error}
        autoCapitalize="none"
        autoCorrect={false}
        keyboardType="url"
        textContentType="URL"
        returnKeyType="go"
        editable={!busy}
        onSubmitEditing={() => void open(address)}
      />
      <GateButton busy={busy} disabled={!address.trim()} onPress={() => void open(address)}>{t("auth:connectServer")}</GateButton>
      <QuickConnectFirst />
      {offered.length > 0 ? (
        <Panel>
          {offered.map((server) => (
            <Row
              key={server.serverId}
              title={server.name ?? hostOf(server.address)}
              note={`${hostOf(server.address)}, ${t(server.known ? "pairing:directKnownServer" : "pairing:directOnNetwork").toLocaleLowerCase()}`}
              icon="hard_drives-regular"
              disabled={busy}
              onPress={() => { setAddress(server.address); void open(server.address); }}
            />
          ))}
        </Panel>
      ) : null}
      <LanguageLine />
    </Gate>
  );
}
