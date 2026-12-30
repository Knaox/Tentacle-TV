import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { useEntrance } from "../../motion/useMotion";
import { useSkin } from "../../skin/SkinProvider";
import { PageArrival } from "../shared/PageArrival";
import { CodeSheet } from "./CodeSheet";
import { CodeStep } from "./CodeStep";
import { LoginStep } from "./LoginStep";
import { MascotScreen, SHEET_ON_STAGE } from "./MascotScreen";
import type { CodeState, PairingViewProps } from "./pairingTypes";
import { ServerStep } from "./ServerStep";
import { SuccessStep } from "./SuccessStep";
import { useHandover } from "./useHandover";

export type {
  CodeOrigin, CodeState, LoginError, PairingLanguage, PairingStep, PairingViewProps, ServerError, ServerErrorKey, ServerKind, ServerKinds,
} from "./pairingTypes";

/**
 * Le jumelage (`PairCode`), le premier écran d'une TV neuve : l'automate en
 * cinq étapes — le QR code du relais, le serveur saisi à la main, l'identifiant
 * et le mot de passe, le QR code de ce serveur, « Bonsoir … ». Pas de navigation
 * latérale : il n'y a pas encore de compte. Aucune croix : Retour recule d'une
 * étape, et quitte l'app depuis le premier QR code.
 *
 * Contrat : l'intégration tient l'étape (`step`) et ses états, et reçoit les
 * gestes. Codes → `onNewCode`, `onManualSetup`, `onChangeLanguage`
 * (`i18n.changeLanguage` + `tentacle_language`) ; serveur → `verifyServer`
 * (`checking`, `error.key` = `errorKey`), `onChangeUrl`, `onSubmitUrl` ;
 * identifiants → `pairWithPassword` (tv-core), `onChangeUsername`,
 * `onChangePassword`, `onSubmitLogin`, `onUseCode` ; succès → nom et portrait du
 * compte, puis `onContinue`.
 *
 * Clés de focus : tv-core `focus/pairingFocus.ts`.
 */

const isSad = (code: CodeState) => code.status === "error" || code.status === "expired" || (code.status === "active" && code.refused === true);
const wakeOf = (code: CodeState) => (code.status === "active" ? code.qrLink : code.status);

export const PairingView = memo(function PairingView({
  step,
  language,
  serverKinds,
  onChangeLanguage,
  onNewCode,
  onManualSetup,
  onChangeUrl,
  onSubmitUrl,
  onChangeUsername,
  onChangePassword,
  onSubmitLogin,
  onUseCode,
  onContinue,
}: PairingViewProps) {
  // Abonné à la langue : l'écran se retraduit dès qu'on la change ici.
  useTranslation();
  const skin = useSkin();
  const { code, guest, success, flown } = useHandover(step);
  const leaving = guest !== null;
  return (
    <View style={[styles.root, { backgroundColor: skin.bg }]}>
      {code ? (
        <View key={code.kind} style={styles.layer}>
          <PageArrival>
            <MascotScreen sad={!leaving && isSad(code.code)} glad={leaving} wake={wakeOf(code.code)}>
              <CodeSheet code={code.code} guest={guest ? { id: "paired", name: guest.userName, color: null, uri: guest.avatarUri } : null} />
            </MascotScreen>
            <CodeStep
              code={code.code}
              origin={code.origin}
              language={language}
              onNewCode={leaving ? undefined : onNewCode}
              onManualSetup={leaving ? undefined : onManualSetup}
              onChangeLanguage={leaving ? undefined : onChangeLanguage}
            />
          </PageArrival>
        </View>
      ) : null}
      {success ? (
        <View style={styles.layer}>
          {flown ? <Veil /> : null}
          <PageArrival>
            <SuccessStep title={success.title} userName={success.userName} avatarUri={success.avatarUri} from={flown ? SHEET_ON_STAGE : undefined} onContinue={onContinue} />
          </PageArrival>
        </View>
      ) : null}
      {step.kind === "manualServer" ? (
        <PageArrival>
          <ServerStep url={step.url} checking={step.checking} error={step.error} kinds={serverKinds} onChangeUrl={onChangeUrl} onSubmit={onSubmitUrl} />
        </PageArrival>
      ) : null}
      {step.kind === "manualLogin" ? (
        <PageArrival>
          <LoginStep
            serverUrl={step.serverUrl}
            username={step.username}
            password={step.password}
            signingIn={step.signingIn}
            error={step.error}
            quickCode={step.quickConnect === undefined ? undefined : (step.quickConnect?.code ?? null)}
            onChangeUsername={onChangeUsername}
            onChangePassword={onChangePassword}
            onSubmit={onSubmitLogin}
            onUseCode={onUseCode}
          />
        </PageArrival>
      ) : null}
    </View>
  );
});

/** Le fond de « Bonsoir … », qui se pose sur l'écran du code pendant que le portrait le quitte. */
const VEIL_MS = 340;

function Veil() {
  const skin = useSkin();
  const p = useEntrance(VEIL_MS);
  const style = useAnimatedStyle(() => ({ opacity: p.value }));
  return <Animated.View pointerEvents="none" style={[StyleSheet.absoluteFill, { backgroundColor: skin.bg }, style]} />;
}

const styles = StyleSheet.create({
  root: { flex: 1 },
  layer: StyleSheet.absoluteFillObject,
});
