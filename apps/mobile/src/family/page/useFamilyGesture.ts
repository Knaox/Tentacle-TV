import { useCallback, useState } from "react";
import { useCoreGesture, type CoreCache } from "@tentacle-tv/api-client";
import type { AnswerOf } from "@tentacle-tv/core";
import { toast } from "@/kit/shell";
import { haptic } from "@/utils/haptics";
import type { FamilyIntent } from "../askFamily";
import { useFamilyWords } from "./familyWords";

interface FamilyGestureOptions<I extends FamilyIntent> {
  show?: (intent: I, cache: CoreCache) => void;
  /** Ce qui se dit quand c'est fait. */
  done?: string | ((intent: I) => string);
  onDone?: (data: AnswerOf<I>, intent: I) => void;
  /** Le refus reste DANS la feuille (`error`) au lieu d'un avis. */
  inside?: boolean;
}

/** Un geste de la Famille : montré tout de suite s'il le peut, défait si le serveur refuse, et le refus dit en mots. */
export function useFamilyGesture<I extends FamilyIntent>({ show, done, onDone, inside = false }: FamilyGestureOptions<I> = {}) {
  const { refusal } = useFamilyWords();
  const [error, setError] = useState<string | null>(null);
  const gesture = useCoreGesture<I, I>({
    ask: (intent) => intent,
    show,
    done: (data, intent) => {
      haptic("success");
      if (done) toast({ text: typeof done === "string" ? done : done(intent) });
      onDone?.(data, intent);
    },
    refused: (code) => {
      haptic("notice");
      void refusal(code).then((text) => (inside ? setError(text) : toast({ text, icon: "warning_circle-regular", duration: 4200 })));
    },
  });
  const { run: send, pending } = gesture;
  const run = useCallback((intent: I) => {
    setError(null);
    return send(intent);
  }, [send]);
  return { run, pending, error, setError };
}
