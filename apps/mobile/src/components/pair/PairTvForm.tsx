import { useCallback, useContext, useEffect, useRef, useState } from "react";
import { StyleSheet, View, type TextInput } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreGesture, useCoreQuery } from "@tentacle-tv/api-client";
import { GateButtonPlace } from "@/auth/gate/useFormInReach";
import { Bone, Button, Icon, Title, Txt } from "@/kit";
import { useOpened } from "@/kit/navigation";
import { refusalText } from "@/quickConnect/refusalWords";
import { CodeCells } from "./CodeCells";
import { codeSigns, pairOutcomeText } from "./pairOutcome";

const WORDS = { domain: "accounts", type: "pairEntry", pairTv: "tentacle", quickConnect: null } as const;
const ADDRESS = { domain: "accounts", type: "pairingAddress" } as const;

/**
 * Le code qu'une TV affiche : il part au dernier caractère, vers ce serveur puis le relais (le moteur : `accounts/pairTv`).
 * Sans adresse qu'une TV puisse joindre, le jumelage est impossible, et la page le dit au lieu de montrer des cases mortes.
 *
 * `scanned` : le code du QR code de la TV. Un lien ne suffit JAMAIS à connecter un appareil : celui-là ne part qu'avec
 * « Autoriser ».
 */
export function PairTvForm({ scanned }: { scanned: string | null }) {
  const { t } = useTranslation(["pairing", "common"]);
  const words = useCoreQuery(WORDS).data;
  const address = useCoreQuery(ADDRESS);
  if (address.status === "refused") {
    return (
      <View style={st.form}>
        <Txt tone="ink2">{refusalText(address.code, t)}</Txt>
        <Button wide onPress={() => void address.reload()}>{t("common:retry")}</Button>
      </View>
    );
  }
  if (address.status === "loading" || !words) return <Bone height={110} radius={20} style={st.form} />;
  if (address.data === null) return <Txt tone="ink2" style={st.form}>{t("pairing:pairingUnavailable")}</Txt>;
  return <Typing length={words.codeLength} scanned={scanned?.length === words.codeLength ? scanned : null} />;
}

function Typing({ length, scanned }: { length: number; scanned: string | null }) {
  const { t } = useTranslation(["pairing", "accountAccess", "common"]);
  const field = useRef<TextInput>(null);
  const button = useContext(GateButtonPlace);
  const [code, setCode] = useState(scanned ?? "");
  const [state, setState] = useState<{ error: string | null; paired: boolean }>({ error: null, paired: false });
  const { run, pending } = useCoreGesture({ ask: (typed: string) => ({ domain: "accounts", type: "pairTv", code: typed }) as const });

  // Le clavier attend que l'écran soit arrivé : il ne monte pas pendant qu'il glisse.
  const opened = useOpened();
  useEffect(() => { if (opened && !scanned) field.current?.focus(); }, [opened, scanned]);

  // Un autre QR code visé pendant que la page est là : son code prend la place, et attend à son tour.
  const read = useRef(scanned);
  useEffect(() => {
    if (!scanned || scanned === read.current) return;
    read.current = scanned;
    setCode(scanned);
    setState({ error: null, paired: false });
  }, [scanned]);
  const waits = scanned !== null && code === scanned;

  const send = useCallback(async (typed: string) => {
    if (typed.length !== length) return;
    const answer = await run(typed);
    const error = answer.ok ? pairOutcomeText(answer.data, t) : t("pairing:relayError");
    setState({ error, paired: error === null });
  }, [length, run, t]);

  const change = (text: string) => {
    const typed = codeSigns(text, length);
    if (typed === code) return;
    setCode(typed);
    // Corriger après un refus remet au repos, et le code complet repart.
    setState({ error: null, paired: false });
    void send(typed);
  };

  const again = () => {
    setCode("");
    setState({ error: null, paired: false });
    // Les cases reviennent d'abord.
    requestAnimationFrame(() => field.current?.focus());
  };

  if (state.paired) {
    return (
      <View style={[st.form, st.done]} accessibilityLiveRegion="polite">
        <Icon name="check_circle-fill" size={44} tone="ok" />
        <Title size="card">{t("pairing:tvPairedSuccess")}</Title>
        <Button wide onPress={again} style={st.again}>{t("pairing:pairAnotherTv")}</Button>
      </View>
    );
  }
  return (
    <View style={st.form}>
      <CodeCells ref={field} value={code} length={length} onChange={change} editable={!pending} wrong={state.error !== null} />
      {state.error
        ? <View accessible accessibilityRole="alert" accessibilityLiveRegion="polite"><Txt kind="note" tone="bad">{state.error}</Txt></View>
        : <Txt kind="note" tone={waits ? "ink2" : "ink3"}>{t(waits ? "pairing:scannedTvNote" : "pairing:codeExpireNote")}</Txt>}
      <View ref={button} collapsable={false}>
        {state.error
          ? <Button kind="action" wide onPress={again}>{t("common:retry")}</Button>
          : <Button kind="action" wide busy={pending} disabled={code.length !== length} onPress={() => void send(code)}>{t(waits ? "pairing:authorizeTv" : "pairing:pairTV")}</Button>}
      </View>
    </View>
  );
}

const st = StyleSheet.create({ form: { gap: 18, width: "100%", maxWidth: 460 }, done: { gap: 10 }, again: { marginTop: 10 } });
