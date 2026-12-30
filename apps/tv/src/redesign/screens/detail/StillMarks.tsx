import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { ProgressBar } from "../../controls/ProgressBar";
import { Icon } from "../../icons/Icon";
import { FOCUS_WHITE } from "../../skin/skin";

/** Les marques d'une vignette d'épisode : la coche « vu » en haut à droite, ou ce qui est lu, à son pied (`.ok`, `.im .bar`). */
export const StillMarks = memo(function StillMarks({ watched, progress }: { watched?: boolean; progress?: number }) {
  if (watched) {
    return (
      <View pointerEvents="none" style={styles.seen}>
        <Icon name="check" size={23} color={FOCUS_WHITE} />
      </View>
    );
  }
  if (progress === undefined || progress <= 0) return null;
  return (
    <View pointerEvents="none" style={styles.bar}>
      <ProgressBar value={Math.min(1, progress)} />
    </View>
  );
});

const styles = StyleSheet.create({
  seen: { position: "absolute", right: 12, top: 12, width: 42, height: 42, borderRadius: 21, alignItems: "center", justifyContent: "center", backgroundColor: "#17131e" },
  bar: { position: "absolute", left: 14, right: 14, bottom: 14 },
});
