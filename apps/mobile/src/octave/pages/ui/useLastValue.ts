import { useRef } from "react";

/** Ce que montrait une feuille qu'on referme : son contenu reste là pendant qu'elle part. */
export function useLastValue<T>(value: T | null): T | null {
  const last = useRef<T | null>(value);
  if (value !== null) last.current = value;
  return last.current;
}
