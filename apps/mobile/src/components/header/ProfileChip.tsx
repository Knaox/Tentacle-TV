import { memo } from "react";
import { StyleSheet } from "react-native";
import { useTranslation } from "react-i18next";
import { useStoredUser } from "@/auth/useStoredUser";
import { Glass, Icon, Press } from "@/kit";
import { HEADER } from "@/kit/shell/headerSize";
import { MyFace } from "@/kit/shell/useFilmTabs";
import { openProfileSwitcher } from "@/profileSwitch/profileSwitchEntry";

/**
 * Le profil actif, dans l'en-tête : son visage et un chevron, dans un verre de la même hauteur que ses voisins. Le toucher ouvre
 * « Qui regarde ? ». Le profil lu est celui de la session en cours : la puce dit toujours sur quel profil on regarde.
 */
export const ProfileChip = memo(function ProfileChip() {
  const { t } = useTranslation("nav");
  const name = useStoredUser()?.Name ?? "";
  return (
    <Press label={t("profileChipLabel", { name })} onPress={openProfileSwitcher} style={st.chip}>
      <Glass radius={HEADER.height / 2} interactive />
      <MyFace active={false} size={30} />
      <Icon name="caret_down-bold" size={13} />
    </Press>
  );
});

const st = StyleSheet.create({
  chip: { flexDirection: "row", alignItems: "center", gap: 7, height: HEADER.height, borderRadius: HEADER.height / 2, paddingLeft: 6, paddingRight: 13 },
});
