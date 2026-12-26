/** L'initiale d'un nom : sa première lettre entière (un « É », un idéogramme, un emoji), jamais un demi-signe. */
export function initialOf(name: string): string {
  return Array.from(name.trim())[0]?.toLocaleUpperCase() ?? "?";
}
