import { useEffect, useState } from "react";

/** Une saisie, une fois que le doigt s'est arrêté. */
export function useSettled(value: string, afterMs: number): string {
  const [settled, setSettled] = useState(value);
  useEffect(() => {
    if (value === settled) return undefined;
    const timer = setTimeout(() => setSettled(value), value ? afterMs : 0);
    return () => clearTimeout(timer);
  }, [value, settled, afterMs]);
  return settled;
}
