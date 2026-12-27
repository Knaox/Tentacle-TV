import { useTranslation } from "react-i18next";
import type { HandheldHere } from "@tentacle-tv/core/generated/HandheldHere";
import { Panel, Row, Txt } from "@/kit";
import { signOut } from "@/session/engineSession";
import { APP_VERSION } from "../appVersion";

/** Se déconnecter, seul dans son panneau, après tout le reste : on le trouve, on ne l'effleure pas. */
export function SignOut() {
  const { t } = useTranslation("nav");
  return <Panel><Row title={t("logout")} icon="sign_out-regular" plain onPress={() => void signOut()} /></Panel>;
}

export function VersionLine({ here, center }: { here: HandheldHere | undefined; center?: boolean }) {
  const { t } = useTranslation(["settingsMobile", "profile"]);
  const said = `Tentacle TV ${APP_VERSION}`;
  return <Txt kind="note" tone="ink3" center={center} style={{ marginTop: 20, marginHorizontal: 4 }}>{here?.admin ? t("me.versionAdmin", { version: said }) : said}</Txt>;
}
