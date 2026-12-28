/**
 * Octave mobile — le mot d'accueil : le moteur choisit la phrase d'après l'heure, le prénom et l'artiste qu'on écoute (sinon
 * `lastArtist`, le dernier écouté). La même tout au long d'un moment de la journée : son créneau (`slot`) dit quand la redire.
 */
import { memo, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { askOrRefuse } from "@tentacle-tv/api-client";
import type { OctaveGreeting } from "@tentacle-tv/core/generated/octave/OctaveGreeting";
import { useStoredUser } from "@/auth/useStoredUser";
import { GiantTitle } from "@/kit";
import { musicView } from "../../player";

/** Le dernier mot dit : la page rouverte le montre aussitôt. */
let said: OctaveGreeting | null = null;

async function greet(accountName: string | null, seed: string, lastArtist: string | null): Promise<OctaveGreeting | null> {
  const now = new Date();
  const artist = musicView.get().snapshot.current?.artists[0]?.name ?? lastArtist;
  const told = await askOrRefuse({ domain: "octave", type: "page", op: "greeting", nowMs: now.getTime(), utcOffsetMinutes: -now.getTimezoneOffset(), accountName, artist, seed });
  if (told.greeting && said?.slot !== told.greeting.slot) said = told.greeting;
  return said;
}

export const HomeGreeting = memo(function HomeGreeting({ lastArtist }: { lastArtist: string | null }) {
  const { t } = useTranslation("music");
  const account = useStoredUser();
  const [name, seed] = [account?.Name ?? null, account?.Id ?? ""];
  const [greeting, setGreeting] = useState(said);
  useEffect(() => {
    let left = false;
    greet(name, seed, lastArtist).then((next) => { if (!left) setGreeting(next); }, () => undefined);
    return () => { left = true; };
  }, [name, seed, lastArtist]);
  // Une ligne vide tient la place : le mot arrive sans rien pousser.
  return <GiantTitle size="page" max={46}>{greeting ? t(greeting.key, { name: greeting.name, artist: greeting.artist }) : " "}</GiantTitle>;
});
