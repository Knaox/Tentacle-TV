import type { SkinFace } from "./roles";

// « Encre », la peau d'office, et le graphite d'une vidéo, FIGÉS : les valeurs du bureau (`repaint.rs`,
// `action.rs`) pour `mue-298-68-330-150-77`. Le moteur rend la même forme pour n'importe quelle peau ;
// celle-ci sert avant sa première réponse, et si elle n'arrive pas.
export const INK: SkinFace = {
  id: "ink",
  dark: {
    bg: "#180a2c",
    bg1: "#211338",
    bg2: "#2d1f46",
    bg3: "#3a2c56",
    line: "#ede7fd1f",
    fill: "#ede7fd13",
    fill2: "#ede7fd26",
    ink: "#f7f5fe",
    ink2: "#d3cee0",
    ink3: "#b2abc3",
    key: "#e98fe1",
    onKey: "#220c21",
    soft: "#e98fe12b",
    glass: "#251a3b80",
    glassBar: "#2b1e429e",
    glassSolid: "#1e1333ed",
    rim: "#ffffff42",
    rim2: "#ffffff1a",
    scrim: "#05010e9e",
    badge: "#0a0710c7",
    ok: "#6fdea7",
    okBg: "#4bc98f2e",
    warn: "#f5cb70",
    warnBg: "#edb3452e",
    bad: "#ffa098",
    badBg: "#f75d5933",
    stage: "#180a2c",
    onAction: "#ffffff",
    action: [
      "#7c3aed",
      "#9d31d8",
      "#b72abb",
      "#cc259b",
      "#d72274"
    ]
  },
  light: {
    bg: "#e8e3f7",
    bg1: "#f1edfd",
    bg2: "#e0daf2",
    bg3: "#d7cfec",
    line: "#241d3224",
    fill: "#241d3211",
    fill2: "#241d321f",
    ink: "#1a1524",
    ink2: "#3d364d",
    ink3: "#534b66",
    key: "#8a3785",
    onKey: "#fef8fd",
    soft: "#8a378524",
    glass: "#fbf9ff9e",
    glassBar: "#fbf9ffb3",
    glassSolid: "#fbf9fff2",
    rim: "#ffffffcc",
    rim2: "#2f2b3b1f",
    scrim: "#241d3366",
    badge: "#0a0710c7",
    ok: "#005636",
    okBg: "#4bc98f2e",
    warn: "#6c4200",
    warnBg: "#edb3452e",
    bad: "#9b0f1b",
    badBg: "#f75d5933",
    stage: "#180a2c",
    onAction: "#ffffff",
    action: [
      "#7c3aed",
      "#9d31d8",
      "#b72abb",
      "#cc259b",
      "#d72274"
    ]
  }
};

/** Ce qui se pose sur une VIDÉO : du graphite, jamais une couleur. */
export const GRAPHITE: SkinFace = {
  id: "graphite",
  dark: {
    bg: "#131315",
    bg1: "#1c1c1e",
    bg2: "#28282a",
    bg3: "#353538",
    line: "#ebebee1f",
    fill: "#ebebee13",
    fill2: "#ebebee26",
    ink: "#f6f6f9",
    ink2: "#d0d1d3",
    ink3: "#afafb2",
    key: "#e7e7ea",
    onKey: "#161618",
    soft: "#e7e7ea2b",
    glass: "#21212380",
    glassBar: "#2626289e",
    glassSolid: "#1a1a1ced",
    rim: "#ffffff42",
    rim2: "#ffffff1a",
    scrim: "#0303049e",
    badge: "#09090bc7",
    ok: "#6fdea7",
    okBg: "#4bc98f2e",
    warn: "#f5cb70",
    warnBg: "#edb3452e",
    bad: "#ffa098",
    badBg: "#f75d5933",
    stage: "#131315",
    onAction: "#ffffff",
    action: [
      "#626269",
      "#65656b",
      "#68686d",
      "#6b6b6f",
      "#6e6e71"
    ]
  }
};
