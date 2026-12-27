/** Toucher un jour de la bande mène à lui dans le fil : la page qui défile sait y aller, le jour dit où il est. */
import { createContext, useContext, useEffect, type RefObject } from "react";
import type { View } from "react-native";

export interface DayJump {
  put: (date: string, ref: RefObject<View | null>) => () => void;
  to: (date: string) => void;
}
const Context = createContext<DayJump | null>(null);
export const DayJumpProvider = Context.Provider;
export const useDayJump = (): DayJump | null => useContext(Context);

export function useDayPlace(date: string, ref: RefObject<View | null>): void {
  const jump = useDayJump();
  useEffect(() => jump?.put(date, ref), [jump, date, ref]);
}
