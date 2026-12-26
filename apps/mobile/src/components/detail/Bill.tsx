import { Fragment, memo, useCallback, useMemo, useState } from "react";
import { StyleSheet } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import Animated from "react-native-reanimated";
import type { LibraryCastCredit } from "@tentacle-tv/core/generated/LibraryCastCredit";
import type { LibraryFicheView } from "@tentacle-tv/core/generated/LibraryFicheView";
import { PersonCard, Rail, Section, useKitSize, useSkin } from "@/kit";
import { FAMILY } from "@/kit/text/type";

/** Ce que l'affiche nomme : au-delà, la distribution entière se déplie. */
const LEADS = 5;
const TOP = 2;

interface Credit {
  words: string;
  people: readonly LibraryCastCredit[];
}

type Signature = "billFilm" | "billSeries" | "billEpisode";

/** Un nom qui commence par une voyelle, accents compris. Le H reste entier : muet ou non, un nom ne le dit pas. */
const elides = (name: string | undefined) => /^[aeiouy]/i.test((name ?? "").normalize("NFD"));

function creditsOf(view: LibraryFicheView, t: (key: Signature | `${Signature}_elided` | "billCast" | "billMusic" | "billWriting") => string): Credit[] {
  const crew = (...roles: string[]) => view.cast.crew.filter((one) => one.crewRoles.some((role) => roles.includes(role))).slice(0, TOP);
  const directors = crew("Director");
  const writers = crew("Writer", "Creator").filter((one) => !directors.includes(one));
  const by = view.kind === "Series" ? "billSeries" : view.kind === "Episode" ? "billEpisode" : "billFilm";
  const signed = directors.length > 0 ? directors : writers;
  return [
    // Une série a rarement un réalisateur : ceux qui l'écrivent la signent.
    { words: t(elides(signed[0]?.name) ? `${by}_elided` : by), people: signed },
    { words: t("billCast"), people: view.cast.actors.slice(0, LEADS) },
    { words: t("billMusic"), people: crew("Composer") },
    { words: t("billWriting"), people: directors.length > 0 ? writers : [] },
  ].filter(({ people }) => people.length > 0);
}

/**
 * AU GÉNÉRIQUE : les noms composés comme au bas d'une affiche, chacun mène à sa page. « Toute la distribution » déplie les
 * visages, les métiers et les rôles.
 */
export const Bill = memo(function Bill({ view }: { view: LibraryFicheView }) {
  const { t } = useTranslation(["titleMobile", "media"]);
  const router = useRouter();
  const { styles } = useSkin();
  const { pad } = useKitSize();
  const [open, setOpen] = useState(false);
  const credits = useMemo(() => creditsOf(view, (key) => t(key)), [view, t]);
  const everyone = useMemo(() => [...view.cast.crew, ...view.cast.actors], [view.cast]);
  const go = useCallback((one: LibraryCastCredit) => router.push({ pathname: "/person/[personId]", params: { personId: one.id, role: one.linkRole } }), [router]);
  const noteOf = (one: LibraryCastCredit) => one.character ?? one.crewRoles.map((role) => (t as (key: string, fallback: string) => string)(`media:role${role}`, role)).join(", ");
  if (everyone.length === 0) return null;
  const named = pad ? st.namePad : st.name;
  return (
    <Section title={t("bill")} more={open ? t("hideCast") : t("wholeCast")} onMore={() => setOpen(!open)}>
      {credits.length > 0 ? (
        <Animated.Text style={[st.bill, named, styles.text.ink]} maxFontSizeMultiplier={1.2}>
          {credits.map(({ words, people }) => (
            <Fragment key={words}>
              <Animated.Text style={[st.word, styles.text.ink3]}>{words.endsWith("'") ? words : `${words}\u00a0`}</Animated.Text>
              {people.map((one) => (
                <Animated.Text key={one.id} accessibilityRole="link" suppressHighlighting onPress={() => go(one)}>{`${one.name.replace(/ /g, "\u00a0")}  `}</Animated.Text>
              ))}
            </Fragment>
          ))}
        </Animated.Text>
      ) : null}
      {open || credits.length === 0 ? (
        <Rail
          items={everyone} keyOf={(one) => `${one.id}:${one.linkRole}`} itemWidth={pad ? 112 : 92} style={credits.length > 0 ? st.faces : undefined}
          render={(one) => <PersonCard name={one.name} note={noteOf(one) || undefined} picture={one.imageUrl} origin={`person:${one.id}`} onPress={() => go(one)} />}
        />
      ) : null}
    </Section>
  );
});

const st = StyleSheet.create({
  bill: { fontFamily: "BricolageCondensedText-W700", textAlign: "center", paddingHorizontal: 8, paddingVertical: 4, includeFontPadding: false },
  name: { fontSize: 27, lineHeight: 33 },
  namePad: { fontSize: 34, lineHeight: 41 },
  word: { fontFamily: FAMILY.medium, fontSize: 14 },
  faces: { marginTop: 14 },
});
