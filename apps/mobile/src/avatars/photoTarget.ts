/** À qui la galerie donne une photo : le compte ouvert, ou un invité de la famille que ce compte gère. */
export type PhotoTarget =
  | { kind: "account" }
  | { kind: "guest"; userId: string; name: string; photoUrl: string | null; stops: readonly [string, string] };

export const ACCOUNT_TARGET: PhotoTarget = { kind: "account" };
