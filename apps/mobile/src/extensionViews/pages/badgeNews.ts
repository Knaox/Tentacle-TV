/** Un geste vient d'aboutir chez une extension : ses compteurs ont pu bouger. */
const watchers = new Set<() => void>();
export const badgesChanged = (): void => watchers.forEach((tell) => tell());
export const onBadgesChanged = (tell: () => void): (() => void) => { watchers.add(tell); return () => { watchers.delete(tell); }; };
