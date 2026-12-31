import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { PAIRING_CHECK_KEY, PAIRING_URL_KEY } from "@tentacle-tv/tv-core";
import { Chip } from "../../controls/Chip";
import { PillButton } from "../../controls/PillButton";
import { FormStage } from "./FormStage";
import { PairingField } from "./PairingField";
import type { ServerError, ServerKinds } from "./pairingTypes";

/**
 * Le serveur saisi à la main : un grand champ d'adresse (`PairingField`,
 * clavier système) et « Vérifier le serveur ». `kinds` : le choix entre un
 * serveur Tentacle et un Jellyfin en direct, quand l'intégration le propose.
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
  const said = error && ("message" in error ? error.message : t(`auth:${error.key}`, error.params));
  return (
    <FormStage title={t("pairing:tvYourServer")} note={t(jellyfin ? "pairing:tvYourJellyfinNote" : "pairing:tvYourServerNote")} error={said}>
      {kinds ? (
        <View style={styles.kinds}>
          <Chip label={t("pairing:tvKindTentacle")} selected={!jellyfin} focusKey="pairing:kind:tentacle" onPress={() => kinds.onChange?.("tentacle")} />
          <Chip label="Jellyfin" selected={jellyfin} focusKey="pairing:kind:jellyfin" onPress={() => kinds.onChange?.("jellyfin")} />
        </View>
      ) : null}
      <PairingField
        focusKey={PAIRING_URL_KEY}
        icon="globe"
        label={t("auth:serverAddress")}
        value={url}
        placeholder={t(jellyfin ? "pairing:tvJellyfinPlaceholder" : "pairing:tvServerPlaceholder")}
        busy={checking}
        keyboard={{ keyboardType: "url", returnKeyType: "done" }}
        onChangeText={onChangeUrl}
        onSubmitEditing={onSubmit}
      />
      <View style={styles.actions}>
        <PillButton variant="brand" label={checking ? t("auth:connecting") : t("pairing:checkServer")} focusKey={PAIRING_CHECK_KEY} onPress={checking ? undefined : onSubmit} />
      </View>
    </FormStage>
  );
});

const styles = StyleSheet.create({
  kinds: { flexDirection: "row", gap: 16, marginBottom: 14 },
  actions: { flexDirection: "row", gap: 16, marginTop: 26 },
});
