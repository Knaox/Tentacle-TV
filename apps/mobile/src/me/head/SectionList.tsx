/** Les pages de réglages, en trois groupes : leur nom, et ce qu'on y trouve. Sur une tablette, celle qu'on lit est allumée. */
import { useMemo } from "react";
import { View } from "react-native";
import { useTranslation } from "react-i18next";
import { Bone, Caption, Panel, Row } from "@/kit";
import { groupsHere, type MeSectionId } from "../plan";
import type { Here } from "../useHere";

interface SectionListProps extends Here {
  onOpen: (id: MeSectionId) => void;
  selected?: MeSectionId | null;
  /** Une colonne étroite : les noms seuls. */
  bare?: boolean;
}

/** « Compte » n'annonce que ce que cette session y trouvera. */
const accountNote = (has: Here["has"]) => (has("family") ? "me.account" : has("password") ? "me.accountAlone" : "me.accountProfile");

export function SectionList({ here, has, onOpen, selected, bare }: SectionListProps) {
  const { t } = useTranslation(["settingsMobile", "profile"]);
  const groups = useMemo(() => (here ? groupsHere(here.entries) : null), [here]);
  if (!groups) return <Panel loose style={{ gap: 20 }}>{[0, 1, 2, 3].map((i) => <Bone key={i} height={28} rank={i} />)}</Panel>;
  return (
    <View>
      {groups.map(({ id: group, label: name, sections }, rank) => (
        <View key={group} style={rank === 0 ? FIRST : undefined}>
          <Caption>{t(name as "me.groupWatch")}</Caption>
          <Panel>
            {sections.map(({ id, icon, label, note }) => (
              <Row key={id} title={t(label as "sections.account")} note={bare ? undefined : t((id === "account" ? accountNote(has) : note) as "me.account")} icon={icon} selected={selected === undefined ? undefined : selected === id} onPress={() => onOpen(id)} />
            ))}
          </Panel>
        </View>
      ))}
    </View>
  );
}

/** Le premier titre suit de près ce qui le précède : il n'ouvre pas la page. */
const FIRST = { marginTop: -12 };
