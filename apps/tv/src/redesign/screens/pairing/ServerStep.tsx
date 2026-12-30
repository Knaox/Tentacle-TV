import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Chip } from "../../controls/Chip";
import { PillButton } from "../../controls/PillButton";
import { text } from "../../theme/tokens";
import { FormStage } from "./FormStage";
import { PairingError } from "./PairingError";
import { PairingField } from "./PairingField";
import type { ServerError, ServerKinds } from "./pairingTypes";

/**
 * Le serveur saisi à la main : un grand champ d'adresse (`PairingField`,
 * clavier système), l'exemple dessous, l'erreur de la vérification quand il y
 * en a une, « Vérifier le serveur » (la croix Retour, en haut à gauche, est
 * posée par `PairingView`). `kinds` : le choix entre un serveur Tentacle et un
 * Jellyfin en direct, quand l'intégration le propose.
 *
 * Branchement : `verifyServer(url)` ; son `errorKey` (espace `auth`) arrive
 * tel quel dans `error`, avec ses `errorParams` (le statut HTTP).
 */
export const ServerStep = memo(function ServerStep({ url, checking, error, kinds, onChangeUrl, onSubmit }: {
  url: string;
  checking: boolean;
  error: ServerError | null;
  kinds?: ServerKinds;
  onChangeUrl?: (url: string) => void;
  onSubmit?: () => void;
}) {
  const { t } = useTranslation(["auth", "pairing"]);
  const jellyfin = kinds?.value === "jellyfin";
  return (
    <FormStage
      title={t("pairing:tvYourServer")}
      note={t(kinds ? "auth:enterServerUrlAny" : "auth:enterServerUrl")}
      crying={error !== null}
      hint={t("pairing:tvRemoteHint")}
    >
      {kinds ? (
        <View style={styles.kinds}>
          <Chip label="Tentacle" selected={!jellyfin} focusKey="pairing:kind:tentacle" onPress={() => kinds.onChange?.("tentacle")} />
          <Chip label="Jellyfin" selected={jellyfin} focusKey="pairing:kind:jellyfin" onPress={() => kinds.onChange?.("jellyfin")} />
        </View>
      ) : null}
      <PairingField
        focusKey="pairing:url"
        icon="globe"
        label={t("auth:serverAddress")}
        value={url}
        placeholder={t("auth:serverUrlPlaceholder")}
        busy={checking}
        keyboard={{ keyboardType: "url", returnKeyType: "done" }}
        onChangeText={onChangeUrl}
        onSubmitEditing={onSubmit}
      />
      <Text style={styles.example}>{t(jellyfin ? "auth:serverUrlHintAny" : "auth:serverUrlHint")}</Text>
      {error ? <PairingError message={t(`auth:${error.key}`, error.params)} /> : null}
      <View style={styles.actions}>
        <PillButton
          variant="brand"
          label={checking ? t("auth:connecting") : t("pairing:checkServer")}
          focusKey="pairing:check"
          onPress={checking ? undefined : onSubmit}
        />
      </View>
    </FormStage>
  );
});

const styles = StyleSheet.create({
  kinds: { flexDirection: "row", gap: 14, marginBottom: 24 },
  example: { ...text.small, marginTop: 16 },
  actions: { flexDirection: "row", gap: 16, marginTop: 30 },
});
