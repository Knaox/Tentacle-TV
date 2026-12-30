import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { FadeIn } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { MOTION_ENABLED } from "../../motion/motion";
import { colors } from "../../theme/tokens";
import { DUO_LEFT, DuoBack } from "../profiles/DuoStage";
import { CodeSheet } from "./CodeSheet";
import { CodeStep } from "./CodeStep";
import { JOIN_LEFT } from "./JoinColumn";
import { LoginStep } from "./LoginStep";
import { MascotScreen } from "./MascotScreen";
import type { CodeState, PairingStep, PairingViewProps } from "./pairingTypes";
import { ServerStep } from "./ServerStep";
import { SuccessStep } from "./SuccessStep";
import { WelcomeStep } from "./WelcomeStep";

export type { CodeState, LoginError, PairingLanguage, PairingStep, PairingViewProps, ServerError, ServerErrorKey, ServerKind, ServerKinds } from "./pairingTypes";

/**
 * Le jumelage (`PairCode`) : l'automate en six étapes, toutes gardées —
 * accueil (avec la LANGUE, reprise de l'écran des conditions supprimé), code
 * du relais, serveur saisi à la main, identifiant et mot de passe, code du
 * serveur, succès. Pas de navigation latérale : il n'y a pas encore de compte.
 *
 * La mascotte tient l'écran du code tout au long de l'accueil et des codes : elle
 * ne se remonte pas d'une étape à l'autre, seul ce qu'elle tient se retourne.
 *
 * Contrat : l'intégration tient l'étape (`step`) et ses états, et reçoit les
 * gestes. Accueil → `onShowCode` / `onManualSetup` / `onChangeLanguage`
 * (`i18n.changeLanguage` + `tentacle_language`) ; code du relais →
 * `useRelayGenerate` + `useRelayStatus`, `onRetryCode`, `onCancel` ; serveur →
 * `verifyServer` (`checking`, `error.key` = `errorKey`), `onChangeUrl`,
 * `onSubmitUrl`, `onBack` ; identifiants → `pairWithPassword` (tv-core),
 * `onChangeUsername`, `onChangePassword`, `onSubmitLogin`, `onUseCode`,
 * `onLoginBack` ; code du serveur → `useDevicePairGenerate` +
 * `useDevicePairStatus`, `onChangeServer`, `onServerCodeBack` ; succès → nom
 * (et portrait) du compte, puis `navigation.replace("Home")`.
 *
 * La sortie d'une étape — code du relais et serveur manuel vers l'accueil,
 * identifiants vers le serveur, code du serveur vers les identifiants (avec
 * `onServerCodeBack`) — est la croix Retour, en haut à gauche de l'écran
 * comme partout (`BackButton`) ; le code du serveur garde aussi « Changer de
 * serveur ».
 *
 * Clés de focus : accueil `pairing:showCode`, `pairing:manual`,
 * `pairing:lang:<fr|en>` ; la croix `pairing:back` (relais, serveur
 * manuel, identifiants, code du serveur) ; code `pairing:changeServer`
 * (serveur), `pairing:retry`, `pairing:manual` (relais), `pairing:regenerate` ;
 * serveur `pairing:url`, `pairing:check` ; identifiants `pairing:username`,
 * `pairing:password`, `pairing:signIn`, `pairing:useCode`. Groupes :
 * `pairing:top` (la bande de la croix, pleine largeur), `pairing:side` (code
 * du serveur), `pairing:card` (`CodeStep`) et `pairing:actions` (les boutons
 * des identifiants).
 */

/** Ce que tient la mascotte : rien encore à l'accueil, puis le code ; ailleurs, elle n'est pas là. */
function heldCode(step: PairingStep): CodeState | null | undefined {
  if (step.kind === "welcome") return null;
  return step.kind === "relayCode" || step.kind === "serverCode" ? step.code : undefined;
}

const isSad = (code: CodeState | null) =>
  code !== null && (code.status === "error" || code.status === "expired" || (code.status === "active" && code.refused === true));

export const PairingView = memo(function PairingView({
  step,
  language,
  codeFirst = false,
  serverKinds,
  onChangeLanguage,
  onShowCode,
  onManualSetup,
  onRetryCode,
  onCancel,
  onChangeServer,
  onChangeUrl,
  onSubmitUrl,
  onBack,
  onChangeUsername,
  onChangePassword,
  onSubmitLogin,
  onUseCode,
  onLoginBack,
  onServerCodeBack,
}: PairingViewProps) {
  // Abonné à la langue : l'écran se retraduit dès qu'on la change ici.
  useTranslation();
  const back = codeFirst && step.kind === "relayCode" ? null : backOf(step.kind, { onCancel, onBack, onLoginBack, onServerCodeBack });
  const held = heldCode(step);
  return (
    <View style={styles.root}>
      {held !== undefined ? (
        <MascotScreen sad={isSad(held)}>
          <CodeSheet code={held} />
        </MascotScreen>
      ) : null}
      <Animated.View key={step.kind} entering={MOTION_ENABLED ? FadeIn.duration(320) : undefined} style={styles.fill}>
        {step.kind === "welcome" ? (
          <WelcomeStep
            language={language}
            onShowCode={onShowCode}
            onManualSetup={onManualSetup}
            onChangeLanguage={onChangeLanguage}
          />
        ) : null}
        {step.kind === "relayCode" ? (
          <CodeStep
            source="relay"
            code={step.code}
            codeFirst={codeFirst}
            language={language}
            onRetry={onRetryCode}
            onManualSetup={onManualSetup}
            onChangeLanguage={onChangeLanguage}
          />
        ) : null}
        {step.kind === "serverCode" ? (
          <CodeStep source="server" code={step.code} serverUrl={step.serverUrl} language={language} onRetry={onRetryCode} onChangeServer={onChangeServer} />
        ) : null}
        {step.kind === "manualServer" ? (
          <ServerStep url={step.url} checking={step.checking} error={step.error} kinds={serverKinds} onChangeUrl={onChangeUrl} onSubmit={onSubmitUrl} />
        ) : null}
        {step.kind === "manualLogin" ? (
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
        ) : null}
        {step.kind === "success" ? <SuccessStep userName={step.userName} avatarUri={step.avatarUri} /> : null}
        {back !== null ? <DuoBack barKey="pairing:top" backKey="pairing:back" left={held === undefined ? DUO_LEFT : JOIN_LEFT} onBack={back} /> : null}
      </Animated.View>
    </View>
  );
});

/**
 * La sortie de l'étape, que la croix porte : `null` sans croix (accueil,
 * succès, code du serveur sans `onServerCodeBack`). Au banc, sans gestes, une
 * étape qui a sa croix la montre quand même (`undefined`).
 */
function backOf(
  kind: PairingViewProps["step"]["kind"],
  handlers: Pick<PairingViewProps, "onCancel" | "onBack" | "onLoginBack" | "onServerCodeBack">,
): (() => void) | undefined | null {
  switch (kind) {
    case "relayCode":
      return handlers.onCancel;
    case "manualServer":
      return handlers.onBack;
    case "manualLogin":
      return handlers.onLoginBack;
    case "serverCode":
      return handlers.onServerCodeBack ?? null;
    default:
      return null;
  }
}

const styles = StyleSheet.create({
  root: { flex: 1, backgroundColor: colors.bgTop },
  fill: { flex: 1 },
});
