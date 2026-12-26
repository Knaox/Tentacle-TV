import { useState } from "react";
import { StyleSheet, View } from "react-native";

import { Caption, Face, GiantTitle, Gutter, GutterProvider, OptionRow, Panel, Row, SegmentRow, SwitchRow, Tag, useGutters, useKitSize } from "../..";
import { FACE } from "../demo";

const INTROS = [{ key: "leave", label: "Laisser" }, { key: "ask", label: "Proposer" }, { key: "skip", label: "Passer" }] as const;
const THEMES = [{ key: "auto", label: "Auto" }, { key: "light", label: "Clair" }, { key: "dark", label: "Sombre" }] as const;

export function SettingsPage() {
  const { pad, wide, width } = useKitSize();
  const { left, right } = useGutters();
  const [intro, setIntro] = useState<(typeof INTROS)[number]["key"]>("ask");
  const [theme, setTheme] = useState<(typeof THEMES)[number]["key"]>("dark");
  const [next, setNext] = useState(true);
  const [still, setStill] = useState(true);
  const [language, setLanguage] = useState("fr");
  const side = wide ? 300 : 236;
  const gap = wide ? 36 : 24;
  const settings = (
    <>
      <GiantTitle size="page">Lecture et apparence</GiantTitle>
      <Caption aside={<Tag>Compte</Tag>}>Sur tous vos appareils</Caption>
      <Panel>
        <SegmentRow title="Intros et résumés" options={INTROS} value={intro} onChange={setIntro} />
        <SwitchRow title="Épisode suivant automatique" on={next} onChange={setNext} />
        <SwitchRow title="Demander si vous regardez encore" note="Après 2 h, avec 30 s pour répondre" on={still} onChange={setStill} />
        <Row title="Voir la question maintenant" onPress={() => {}} />
        <Row title="Langues audio et sous-titres" note="Réglées par bibliothèque" onPress={() => {}} />
        <Row title="Langue de l’interface" value="Français" onPress={() => {}} />
      </Panel>
      <Caption aside={<Tag>Appareil</Tag>}>Sur cet appareil</Caption>
      <Panel>
        <SegmentRow title="Thème" options={THEMES} value={theme} onChange={setTheme} />
        <Row title="Vos couleurs" note="Encre" icon="palette-regular" onPress={() => {}} />
        <Row title="Vérifier le serveur" busy />
        <Row title="Réservé à l’administrateur" disabled />
      </Panel>
      <Caption>Une feuille de choix</Caption>
      <Panel>
        <OptionRow title="Français" on={language === "fr"} onPress={() => setLanguage("fr")} />
        <OptionRow title="Anglais" note="Sous-titres compris" on={language === "en"} onPress={() => setLanguage("en")} />
        <OptionRow title="Ajouter à une liste" icon="list_plus-regular" onPress={() => {}} />
        <OptionRow title="Retirer de cet appareil" icon="trash-regular" danger onPress={() => {}} />
      </Panel>
      <Panel style={st.apart}><Row title="Se déconnecter" icon="sign_out-regular" danger plain onPress={() => {}} /></Panel>
    </>
  );
  if (!pad) return <Gutter>{settings}</Gutter>;
  return (
    <Gutter style={{ flexDirection: "row", gap }}>
      <View style={{ width: side }}>
        <GutterProvider left={0} right={0} room={side}>
          <Row title="Nora" note="tentacle.exemple.fr" left={<Face picture={FACE as never} name="Nora" size={58} />} />
          <Panel style={st.menu}>
            <Row title="Compte" icon="user-regular" onPress={() => {}} />
            <Row title="Lecture et apparence" icon="play-regular" selected onPress={() => {}} />
            <Row title="Vos couleurs" icon="palette-regular" onPress={() => {}} />
            <Row title="Hors ligne" icon="arrow_line_down-regular" onPress={() => {}} />
          </Panel>
        </GutterProvider>
      </View>
      <View style={st.pane}>
        <GutterProvider left={0} right={0} room={Math.min(640, width - left - right - side - gap)}>{settings}</GutterProvider>
      </View>
    </Gutter>
  );
}

const st = StyleSheet.create({
  apart: { marginTop: 14 },
  menu: { marginTop: 12 },
  pane: { flex: 1, maxWidth: 640 },
});
