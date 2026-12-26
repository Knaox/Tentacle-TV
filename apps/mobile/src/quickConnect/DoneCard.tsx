import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Button, Icon, Title, Txt } from "@/kit";

interface DoneCardProps {
  /** Le nom de l'appareil (vide : le serveur ne le dit pas) ; `null` : « Ce n'est pas moi ». */
  connected: string | null;
  onClose: () => void;
}

/** Ce qui vient d'être répondu, et ce que ça change. */
export function DoneCard({ connected, onClose }: DoneCardProps) {
  const { t } = useTranslation(["quickConnect", "mue"]);
  const yes = connected !== null;
  const said = !yes ? t("quickConnect:denied") : connected ? t("quickConnect:approved", { name: connected }) : t("quickConnect:approvedUnnamed");
  return (
    <View style={st.done} accessibilityLiveRegion="polite">
      <Icon name={yes ? "check_circle-fill" : "x_circle-regular"} size={44} tone={yes ? "ok" : "ink3"} />
      <Title size="card">{said}</Title>
      <Txt tone="ink2">{t(yes ? "quickConnect:phone.doneHint" : "mue:connect.deniedHint")}</Txt>
      <Button kind={yes ? "action" : "plain"} wide onPress={onClose} style={st.close}>{t("quickConnect:done")}</Button>
    </View>
  );
}

const st = StyleSheet.create({ done: { gap: 10 }, close: { marginTop: 10 } });
