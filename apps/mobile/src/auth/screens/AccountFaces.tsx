import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { ConnectPublicUser } from "@tentacle-tv/core/generated/ConnectPublicUser";
import { Face, Press, Rail, Txt } from "@/kit";

const FACE = 64;

interface AccountFacesProps {
  accounts: ConnectPublicUser[];
  baseUrl: string;
  /** Le nom écrit dans le champ : son visage est cerclé. */
  chosen: string;
  disabled: boolean;
  onPick: (account: ConnectPublicUser) => void;
}

/** Les comptes que ce Jellyfin montre à l'entrée : un visage, un nom ; un appui remplit le champ. */
export function AccountFaces({ accounts, baseUrl, chosen, disabled, onPick }: AccountFacesProps) {
  const { t } = useTranslation("pairing");
  const render = (account: ConnectPublicUser) => (
    <Press label={account.name} state={{ selected: account.name === chosen }} disabled={disabled} onPress={() => onPick(account)} style={st.account}>
      <Face
        name={account.name}
        size={FACE}
        selected={account.name === chosen}
        picture={account.imageTag ? { uri: `${baseUrl}/Users/${account.id}/Images/Primary?tag=${account.imageTag}&maxWidth=200` } : null}
      />
      <Txt kind="cardNote" tone={account.name === chosen ? "ink" : "ink2"} lines={1} center>{account.name}</Txt>
    </Press>
  );
  return (
    <View accessibilityRole="radiogroup" accessibilityLabel={t("directPublicUsers")}>
      <Rail items={accounts} keyOf={(account) => account.id} render={render} itemWidth={FACE + 16} />
    </View>
  );
}

const st = StyleSheet.create({ account: { width: FACE + 16, alignItems: "center", gap: 7, paddingVertical: 4 } });
