/**
 * Au lancement, deux rangements disent les clés de l'app : AsyncStorage, la RÉFÉRENCE (la seule que
 * lise une version antérieure), et la copie native, que le moteur écrit même quand le JavaScript dort.
 * Une seule règle :
 *
 * > AsyncStorage gagne, sauf pour les clés du CARNET — écrites en natif, pas encore recopiées.
 *
 * Le carnet retient ce qu'AsyncStorage avait quand la clé y est entrée. S'il dit autre chose
 * aujourd'hui, quelqu'un d'autre l'a écrite depuis (une version antérieure de l'app, entre deux
 * versions récentes) : c'est lui qui gagne.
 *
 * | Cas | Ce qui sort |
 * |---|---|
 * | première ouverture après la mise à jour | la copie se remplit d'AsyncStorage |
 * | tuée pendant ce remplissage, copie abîmée | `filled` est faux : pareil |
 * | tuée entre une écriture native et sa recopie | le carnet la rend |
 * | version antérieure passée par là | ce qu'elle a changé est repris |
 *
 * Module PUR (ni React Native ni Expo) : testé sous vitest.
 */

/** La copie native telle qu'elle a été relue (`StoreSnapshot`, core-native). */
export interface NativeState {
  filled: boolean;
  values: Readonly<Record<string, string>>;
  pending: Readonly<Record<string, string | null>>;
}

export interface Reconciled {
  values: Record<string, string>;
  /** Ce qui reste à recopier dans AsyncStorage. */
  pending: Record<string, string | null>;
  /** Faux : la copie dit déjà exactement cela, il n'y a rien à y écrire. */
  changed: boolean;
}

const has = (record: Readonly<Record<string, unknown>>, key: string): boolean => Object.prototype.hasOwnProperty.call(record, key);

function sameEntries(a: Readonly<Record<string, string | null>>, b: Readonly<Record<string, string | null>>): boolean {
  const keys = Object.keys(a);
  return keys.length === Object.keys(b).length && keys.every((key) => has(b, key) && a[key] === b[key]);
}

export function reconcile(disk: ReadonlyMap<string, string>, native: NativeState): Reconciled {
  const values: Record<string, string> = Object.fromEntries(disk);
  const pending: Record<string, string | null> = {};
  for (const [key, before] of native.filled ? Object.entries(native.pending) : []) {
    const onDisk = disk.get(key) ?? null;
    const kept = has(native.values, key) ? native.values[key]! : null;
    // Déjà recopiée (seul l'accusé manquait), ou réécrite ailleurs depuis.
    if (onDisk === kept || onDisk !== before) continue;
    pending[key] = before;
    if (kept === null) delete values[key];
    else values[key] = kept;
  }
  const changed = !native.filled || !sameEntries(values, native.values) || !sameEntries(pending, native.pending);
  return { values, pending, changed };
}
