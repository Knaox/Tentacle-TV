import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { MediaVersion } from "@tentacle-tv/core/generated/MediaVersion";
import { Caption, Chips } from "@/kit";

interface VersionChipsProps {
  versions: readonly MediaVersion[];
  /** Celle qui se lira : la choisie, sinon celle que Jellyfin lirait. */
  value: string | null;
  onChange: (id: string) => void;
}

/** Les versions d'un titre (« 1080p », « Director's Cut »). Une seule : rien à choisir. */
export const VersionChips = memo(function VersionChips({ versions, value, onChange }: VersionChipsProps) {
  const { t } = useTranslation("titleMobile");
  if (versions.length === 0) return null;
  return (
    <View style={st.versions}>
      <Caption>{t("version")}</Caption>
      <Chips label={t("version")} options={versions.map(({ id, label }) => ({ key: id, label }))} value={value ?? versions[0]!.id} onChange={onChange} />
    </View>
  );
});

const st = StyleSheet.create({ versions: { marginTop: 18, gap: 8 } });
