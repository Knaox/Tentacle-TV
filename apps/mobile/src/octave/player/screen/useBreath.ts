/**
 * La vague de « À l'écoute » respire avec le SON RÉEL : son niveau, mesuré en natif dix fois par seconde, seulement tant que
 * l'écran est là, au premier plan, en lecture. Mouvement réduit, économie d'énergie, pause, ou pas de mesure : elle est immobile, rien n'est
 * inventé.
 */
import { useDerivedValue, type SharedValue } from "react-native-reanimated";
import { usePowerSaver } from "@/core/powerSaver";
import { useCalm } from "@/kit/motion";
import { useAppActive } from "../ambient/useAppActive";
import { useEngineWave } from "../ambient/useEngineWave";
import { useMusic } from "../useMusic";

export function useBreath(): SharedValue<number> {
  const calm = useCalm();
  const saving = usePowerSaver();
  const active = useAppActive();
  const playing = useMusic((view) => view.snapshot.wantsPlay && view.snapshot.phase === "playing");
  const { energy, punch, measured } = useEngineWave(active && playing && !calm && !saving);
  return useDerivedValue(() => 1 + measured.value * (-0.2 + 0.2 * energy.value + 0.16 * punch.value));
}
