import { describe, expect, it } from "vitest";
import { accountUserIdIn, profileMarkerIn } from "@tentacle-tv/shared";
import { readAccountUserId, readActiveProfile } from "./profileSessionCore";

const storage = (items: Record<string, unknown>) => ({ getItem: (key: string) => (key in items ? (typeof items[key] === "string" ? items[key] as string : JSON.stringify(items[key])) : null) });
const profile = { id: "lea", name: "Léa", kind: "member", color: "rose" };
const stash = { token: "t", user: JSON.stringify({ Id: "damien" }) };

describe("la session de profil, lue avant le moteur", () => {
  it.each([
    ["personnelle", { tentacle_user: { Id: "damien" } }],
    ["un profil ouvert", { tentacle_profile_session: profile, tentacle_user: { Id: "lea" }, tentacle_account_session: stash }],
    ["une marque d'un autre compte", { tentacle_profile_session: profile, tentacle_user: { Id: "damien" } }],
    ["une marque illisible", { tentacle_profile_session: "{", tentacle_user: { Id: "damien" } }],
    ["une réserve perdue", { tentacle_profile_session: profile, tentacle_user: { Id: "lea" } }],
    ["personne", {}],
  ])("%s : la même réponse que la règle commune", (_name, items) => {
    const kept = storage(items);
    expect(readActiveProfile(kept)?.id ?? null).toBe(profileMarkerIn(kept).profile?.id ?? null);
    expect(readAccountUserId(kept)).toBe(accountUserIdIn(kept));
  });
});
