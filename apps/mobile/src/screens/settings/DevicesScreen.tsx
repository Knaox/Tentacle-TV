import { StyleSheet, View } from "react-native";
import { useRouter, type Href } from "expo-router";
import { useTranslation } from "react-i18next";
import { useCoreFeatures, useCoreQuery } from "@tentacle-tv/api-client";
import { useIsProfileSession } from "@/accountAccess/profileSessionAdapter";
import { PairedDevices } from "@/components/pair/PairedDevices";
import { SkinProvider } from "@/kit";
import { useScreenBack } from "@/kit/navigation";
import { ConnectedDevices } from "@/quickConnect/ConnectedDevices";
import { DoorCard } from "@/quickConnect/DoorCard";
import { QUICK_CONNECT_ROUTE } from "@/quickConnect/quickConnectIntent";
import { RapidPage } from "@/quickConnect/RapidPage";

/** « TV et appareils », plein écran sur téléphone. Sur tablette, `DevicesPane` est le volet de « Moi ». */
export function DevicesScreen() {
  const { t } = useTranslation(["settingsMobile", "nav"]);
  const { back } = useScreenBack();
  return (
    <RapidPage title={t("settingsMobile:sections.tv")} back={{ label: t("nav:me"), onPress: back }}>
      <Devices />
    </RapidPage>
  );
}

export function DevicesPane() {
  return <SkinProvider><Devices /></SkinProvider>;
}

/** Ce que « Moi » en montre, sur une tablette comme dans sa page. */
export const DevicesBody = Devices;

/** Les deux portes, puis ce qui est déjà connecté. Ce que ce serveur, ce mode ou ce profil n'a pas n'est pas là. */
function Devices() {
  const { t } = useTranslation(["quickConnect", "pairing"]);
  const router = useRouter();
  const { byKey } = useCoreFeatures();
  const profile = useIsProfileSession();
  const quick = profile ? null : byKey.get("account.quickConnect")?.provider ?? null;
  const pair = byKey.get("account.pairTv")?.provider ?? null;
  const entry = useCoreQuery(quick === "tentacle" ? { domain: "rapid", type: "entry" } as const : null).data;
  const jellyfin = quick === "jellyfin" || pair === "jellyfin";
  return (
    <View style={st.devices}>
      {entry?.available ? (
        <DoorCard icon="device_mobile-regular" title={t("quickConnect:title")} note={t("quickConnect:phone.enterHint")} onPress={() => router.push(QUICK_CONNECT_ROUTE as Href)} />
      ) : null}
      {jellyfin ? (
        <DoorCard icon="device_mobile-regular" title={t("pairing:quick.nameJellyfin")} note={t("quickConnect:phone.enterHint")} onPress={() => router.push(QUICK_CONNECT_ROUTE as Href)} />
      ) : null}
      {pair === "tentacle" ? (
        <DoorCard icon="television-regular" title={t("pairing:pairYourTV")} note={t("quickConnect:phone.tvHint")} onPress={() => router.push("/pair-tv")} />
      ) : null}
      {entry?.available && entry.account ? <ConnectedDevices /> : null}
      {pair === "tentacle" ? <PairedDevices /> : null}
    </View>
  );
}

const st = StyleSheet.create({ devices: { gap: 12 } });
