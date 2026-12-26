/**
 * « Connexion rapide », sur un appareil DÉJÀ CONNECTÉ : viser le QR code d'un appareil neuf ou taper son code, voir qui
 * demande, puis « Connecter » ou « Ce n'est pas moi ». L'autre sens (montrer un code ici) et les appareils déjà connectés
 * suivent. Ce que ce serveur ne sait pas faire n'est pas là. En direct, c'est le Quick Connect de Jellyfin.
 */
import { useEffect, useRef, useState, useSyncExternalStore, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreFeatures, useCoreQuery } from "@tentacle-tv/api-client";
import { useIsProfileSession } from "@/accountAccess/profileSessionAdapter";
import { Bone, Button, Message, Panel, Row, Txt, useKitSize } from "@/kit";
import { AfterOpen, useScreenBack } from "@/kit/navigation";
import { Sheet, SheetScroll } from "@/kit/shell";
import { AskedCard } from "./AskedCard";
import { CodeField } from "./CodeField";
import { ConnectedDevices } from "./ConnectedDevices";
import { DoneCard } from "./DoneCard";
import { InviteSheet } from "./InviteSheet";
import { JellyfinApprove } from "./JellyfinApprove";
import { linkWaits, subscribeLink, takeLink } from "./pendingLink";
import { RapidPage } from "./RapidPage";
import { refusalText } from "./refusalWords";
import { useApproval, type Approval } from "./useApproval";
import { VIEWFINDER, Viewfinder } from "./Viewfinder";


export function QuickConnectScreen() {
  const { t } = useTranslation(["quickConnect", "settingsMobile"]);
  const { back } = useScreenBack();
  const { settled, byKey } = useCoreFeatures();
  const provider = byKey.get("account.quickConnect")?.provider ?? null;
  if (settled && provider === "jellyfin") return <JellyfinApprove />;
  return (
    <RapidPage title={t("quickConnect:title")} lead={t("quickConnect:phone.approveLead")} back={{ label: t("settingsMobile:sections.tv"), onPress: back }} beside={<Beside />}>
      <Approving waiting={!settled} offered={provider === "tentacle"} />
    </RapidPage>
  );
}

const ENTRY = { domain: "rapid", type: "entry" } as const;

/** Ce que cette session peut faire ici ; `null` : on ne sait pas encore. */
function useEntry() {
  const entry = useCoreQuery(ENTRY);
  const profile = useIsProfileSession();
  return { entry, profile };
}

function Approving({ waiting, offered }: { waiting: boolean; offered: boolean }) {
  const { t } = useTranslation(["quickConnect", "common"]);
  const { entry, profile } = useEntry();
  const approval = useApproval();
  if (profile) return <Closed text={t("quickConnect:refusals.personal_session_required")} />;
  if (waiting || (offered && entry.status === "loading")) return <View style={st.waiting}><Bone width={VIEWFINDER} height={VIEWFINDER} radius={34} /></View>;
  if (!offered) return <Closed text={t("quickConnect:refusals.rapid_unavailable")} />;
  if (entry.status === "refused") {
    return <Closed text={refusalText(entry.code, t)}><Button wide onPress={() => void entry.reload()}>{t("common:retry")}</Button></Closed>;
  }
  if (!entry.data?.available) return <Closed text={t("quickConnect:refusals.rapid_disabled")} />;
  return <Reading approval={approval} tvOnly={!entry.data.account} />;
}

function Reading({ approval, tvOnly }: { approval: Approval; tvOnly: boolean }) {
  const { t } = useTranslation("quickConnect");
  const { wide } = useKitSize();
  const { step, scanned, typed, decide, read } = approval;

  // Un QR code visé par l'appareil photo du système : il a ouvert l'app, ou il arrive pendant qu'on est là.
  const linked = useSyncExternalStore(subscribeLink, linkWaits, linkWaits);
  useEffect(() => {
    if (!linked) return;
    const link = takeLink();
    if (!link) return;
    read();
    scanned(link);
    // eslint-disable-next-line react-hooks/exhaustive-deps -- à l'arrivée d'un lien, une fois
  }, [linked]);

  const open = step.kind === "asked" || step.kind === "done";
  // La feuille garde ce qu'elle disait pendant qu'elle s'en va.
  const told = useRef(step);
  if (open) told.current = step;
  const shown = told.current;
  return (
    <View style={st.reading}>
      <View style={wide ? null : st.middle}>
        <Viewfinder size={VIEWFINDER} reading={step.kind === "reading"} onText={scanned} instead={t("phone.typeInstead")} />
      </View>
      <CodeField
        busy={step.kind === "looking"} error={step.kind === "reading" ? step.said : null} keyboard="numbers-and-punctuation"
        help={t("approveExpireNote")} onCode={typed} onChange={step.kind === "reading" && step.said ? read : undefined}
      />
      {tvOnly ? <Txt kind="note" tone="ink3">{t("accountUnavailable")}</Txt> : null}
      <Sheet visible={open} onClose={read} label={t("confirmTitle")}>
        <SheetScroll>
          {shown.kind === "asked" ? <AskedCard request={shown.request} invited={false} said={shown.said} answering={shown.answering} onDecide={decide} /> : null}
          {shown.kind === "done" ? <DoneCard connected={shown.connected} onClose={read} /> : null}
        </SheetScroll>
      </Sheet>
    </View>
  );
}

/** L'autre sens, et les appareils déjà connectés : seulement là où le serveur les a. */
function Beside() {
  const { t } = useTranslation("quickConnect");
  const { entry, profile } = useEntry();
  const [inviting, setInviting] = useState(false);
  if (profile || !entry.data?.available) return null;
  return (
    <AfterOpen height={260}>
      {entry.data.invite ? (
        <Panel><Row title={t("invite.showWay")} note={t("phone.showWayHint")} icon="device_mobile-regular" onPress={() => setInviting(true)} /></Panel>
      ) : null}
      {entry.data.account ? <ConnectedDevices /> : null}
      <InviteSheet visible={inviting} onClose={() => setInviting(false)} />
    </AfterOpen>
  );
}

/** La page existe, la fonction non : pourquoi, et rien d'autre. */
function Closed({ text, children }: { text: string; children?: ReactNode }) {
  const { t } = useTranslation("quickConnect");
  return <Message title={t("codeLabel")} text={text} art={{ icon: "device_mobile-regular" }}>{children}</Message>;
}

const st = StyleSheet.create({
  waiting: { alignItems: "flex-start" },
  middle: { alignItems: "center" },
  reading: { gap: 22 },
});
