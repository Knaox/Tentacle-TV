/**
 * UN FORMULAIRE EN COURS : ce qu'on a changé, et ce que le moteur en dit (`viewForm`) — s'il manque une réponse, et ce qui partira.
 * Une relecture de la vue ne défait jamais une saisie.
 */
import { useCallback, useEffect, useRef, useState } from "react";
import { askOrRefuse } from "@tentacle-tv/api-client";
import type { ViewField, ViewValue } from "../types";

type Values = Record<string, ViewValue>;

export interface FormState {
  edited: Values;
  change: (key: string, value: ViewValue) => void;
  /** Rien d'obligatoire ne manque. */
  ready: boolean;
  /** Ce qui part, à l'instant du geste. */
  values: () => Promise<Values>;
  /** Tout remettre comme la vue le dit. */
  clear: () => void;
}

const check = (fields: ViewField[], edited: Values) => askOrRefuse({ domain: "extensions", type: "viewForm", fields, edited });

export function useForm(fields: ViewField[]): FormState {
  const [edited, setEdited] = useState<Values>({});
  const [ready, setReady] = useState(false);
  const now = useRef({ fields, edited });
  now.current = { fields, edited };
  const empty = fields.length === 0;
  useEffect(() => {
    if (empty) return undefined;
    let gone = false;
    check(fields, edited).then(({ missing }) => { if (!gone) setReady(missing.length === 0); }, () => undefined);
    return () => { gone = true; };
  }, [empty, fields, edited]);
  const change = useCallback((key: string, value: ViewValue) => setEdited((was) => ({ ...was, [key]: value })), []);
  const values = useCallback(async () => (now.current.fields.length === 0 ? {} : (await check(now.current.fields, now.current.edited)).values as Values), []);
  const clear = useCallback(() => setEdited({}), []);
  return { edited, change, ready: empty || ready, values, clear };
}
