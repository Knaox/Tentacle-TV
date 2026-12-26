import { memo, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { ActionRow, Button, NamedAction, OptionRow, ToggleButton } from "@/kit";
import { closeTitleSheet, type KeptTitle } from "@/title/titleSheetStore";
import { SheetHead } from "./SheetHead";

/** Un titre lu sur le disque : le lancer, le dire vu, le gérer. Rien ne se demande au serveur, il n'est peut-être pas là. */
export const KeptTitleSheet = memo(function KeptTitleSheet({ ask: { title, note, poster, kept } }: { ask: KeptTitle }) {
  const { t } = useTranslation(["titleMobile", "cards"]);
  // « Vu » s'écrit dans la base de l'appareil, sans attendre : la feuille suit le doigt.
  const [watched, setWatched] = useState(kept.watched);
  const leave = (go: () => void) => { closeTitleSheet(); go(); };
  return (
    <>
      <SheetHead title={title} note={note} poster={poster} />
      <Button kind="action" icon="play-fill" wide onPress={() => leave(kept.play)}>{kept.resume ? t("cards:resume") : t("play")}</Button>
      <View style={st.gestures}>
        <ActionRow>
          <NamedAction name={t("watched")}>
            <ToggleButton size={54} icon="check_circle" label={t("watched")} on={watched} onChange={(on) => { setWatched(on); kept.onWatched(on); }} />
          </NamedAction>
        </ActionRow>
      </View>
      {kept.open ? <OptionRow title={t("openTitle")} icon="info-regular" onPress={() => leave(kept.open!)} /> : null}
      {kept.manage ? <OptionRow title={t("manage")} icon="device_mobile-regular" onPress={() => leave(kept.manage!)} /> : null}
    </>
  );
});

const st = StyleSheet.create({ gestures: { marginTop: 18, marginBottom: 8, alignItems: "center" } });
