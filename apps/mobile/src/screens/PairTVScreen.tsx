import { useTranslation } from "react-i18next";
import { useCoreFeatures } from "@tentacle-tv/api-client";
import { PairedDevices } from "@/components/pair/PairedDevices";
import { PairTvForm } from "@/components/pair/PairTvForm";
import { Bone, Txt } from "@/kit";
import { AfterOpen, useScreenBack } from "@/kit/navigation";
import { JellyfinApprove } from "@/quickConnect/JellyfinApprove";
import { RapidPage } from "@/quickConnect/RapidPage";

/**
 * « Jumeler votre TV » : les quatre caractères qu'elle affiche, puis les TV déjà jumelées. En direct il n'y a pas de
 * jumelage : c'est le Quick Connect de Jellyfin qui connecte une TV comme tout autre appareil.
 * `scanned` : le code lu par l'appareil photo sur l'écran de la TV. Il est rempli, et attend un appui.
 */
export function PairTVScreen({ scanned = null }: { scanned?: string | null }) {
  const { t } = useTranslation(["pairing", "quickConnect", "settingsMobile"]);
  const { back } = useScreenBack();
  const { settled, byKey } = useCoreFeatures();
  const provider = byKey.get("account.pairTv")?.provider ?? null;
  if (settled && provider === "jellyfin") return <JellyfinApprove />;
  const offered = provider === "tentacle";
  return (
    <RapidPage
      title={t("pairing:pairYourTV")} lead={t("quickConnect:phone.tvLead")} back={{ label: t("settingsMobile:sections.tv"), onPress: back }}
      beside={offered ? <AfterOpen height={160}><PairedDevices /></AfterOpen> : null}
    >
      {!settled ? <Bone height={110} radius={20} /> : offered ? <PairTvForm scanned={scanned} /> : <Txt tone="ink2">{t("pairing:pairingUnavailable")}</Txt>}
    </RapidPage>
  );
}
