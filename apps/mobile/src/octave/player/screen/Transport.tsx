/** Les commandes : aléatoire, précédent, LA lecture (le seul geste en dégradé de l'écran), suivant, répéter. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { RoundButton } from "@/kit";
import { haptic } from "@/utils/haptics";
import { music } from "../music";
import { useMusic } from "../useMusic";

const REPEAT = { off: "player.repeatOff", all: "player.repeatAll", one: "player.repeatOne" } as const;

const tapped = (act: () => void) => () => {
  haptic("tap");
  act();
};
const toggle = tapped(music.toggle);
const next = tapped(music.next);
const previous = tapped(music.previous);

/** `small` : le pied d'Octave sur tablette, sans aléatoire ni répétition. */
export const Transport = memo(function Transport({ small = false }: { small?: boolean }) {
  const { t } = useTranslation("music");
  const playing = useMusic((view) => view.snapshot.wantsPlay);
  const hasNext = useMusic((view) => view.hasNext);
  const side = small ? 38 : 54;
  return (
    <View style={small ? st.tight : st.row}>
      {small ? null : <Shuffle />}
      <RoundButton kind="quiet" size={side} icon="skip_back-fill" label={t("player.previous")} onPress={previous} />
      <RoundButton kind="action" size={small ? 46 : 76} icon={playing ? "pause-fill" : "play-fill"} label={t(playing ? "player.pause" : "player.play")} onPress={toggle} />
      <RoundButton kind="quiet" size={side} icon="skip_forward-fill" label={t("player.next")} disabled={!hasNext} onPress={next} />
      {small ? null : <Repeat />}
    </View>
  );
});

/** Allumé, le bouton porte un point : la couleur seule ne se voit pas de tous. */
function Shuffle() {
  const { t } = useTranslation("music");
  const on = useMusic((view) => view.shuffle);
  return <RoundButton kind={on ? "plain" : "quiet"} dot={on} icon="shuffle-regular" label={t(on ? "player.shuffleOff" : "player.shuffleOn")} onPress={() => { haptic("select"); music.setShuffle(!on); }} />;
}

function Repeat() {
  const { t } = useTranslation("music");
  const repeat = useMusic((view) => view.repeat);
  return (
    <RoundButton
      kind={repeat === "off" ? "quiet" : "plain"} dot={repeat !== "off"} icon={repeat === "one" ? "repeat_once-regular" : "repeat-regular"}
      label={t(REPEAT[repeat])} onPress={() => { haptic("select"); music.cycleRepeat(); }}
    />
  );
}

const st = StyleSheet.create({
  row: { flexDirection: "row", alignItems: "center", justifyContent: "space-between" },
  tight: { flexDirection: "row", alignItems: "center", gap: 2 },
});
