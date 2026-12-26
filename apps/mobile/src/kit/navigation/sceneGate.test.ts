import { describe, expect, it } from "vitest";
import { createSceneGate, LIMIT_MS, PATIENCE_MS } from "./sceneGate";

function clock() {
  let now = 0;
  const due: { at: number; run: () => void }[] = [];
  return {
    later: (run: () => void, ms: number) => {
      const one = { at: now + ms, run };
      due.push(one);
      return () => { due.splice(due.indexOf(one), 1); };
    },
    to: (ms: number) => {
      now = ms;
      for (const one of due.filter((d) => d.at <= now).sort((a, b) => a.at - b.at)) { due.splice(due.indexOf(one), 1); one.run(); }
    },
  };
}

function open() {
  const time = clock();
  const gate = createSceneGate(time.later);
  let revealed = 0;
  const stop = gate.wait(() => { revealed += 1; });
  return { time, gate, stop, count: () => revealed };
}

describe("l'affiche ne se lève que sur un décor affiché", () => {
  it("décor rapide : elle se lève sur lui, tout de suite et une seule fois", () => {
    const { gate, time, count } = open();
    expect(count()).toBe(0);
    gate.shown();
    expect(count()).toBe(1);
    time.to(LIMIT_MS * 2);
    gate.shown();
    expect(count()).toBe(1);
  });
  it("décor déjà là quand la page arrive : rien à attendre", () => {
    const gate = createSceneGate(clock().later);
    gate.shown();
    let revealed = 0;
    gate.wait(() => { revealed += 1; });
    expect(revealed).toBe(1);
  });
  it("décor lent : l'affiche nette tient un instant, puis la page paraît sur l'affiche floutée", () => {
    const { gate, time, count } = open();
    gate.standsIn();
    expect(count()).toBe(0);
    time.to(PATIENCE_MS - 1);
    expect(count()).toBe(0);
    time.to(PATIENCE_MS);
    expect(count()).toBe(1);
  });
  it("vignette large, qui ne remplit pas la scène : dès que sa copie floutée est là, sans attendre", () => {
    const gate = createSceneGate(clock().later);
    let revealed = 0;
    gate.wait(() => { revealed += 1; }, 0);
    expect(revealed).toBe(0);
    gate.standsIn();
    expect(revealed).toBe(1);
  });
  it("rien n'est encore affiché : la patience passée ne lève pas l'affiche sur du vide", () => {
    const { gate, time, count } = open();
    time.to(PATIENCE_MS + 100);
    expect(count()).toBe(0);
    gate.standsIn();
    expect(count()).toBe(1);
  });
  it("une image qui ne dit jamais rien ne bloque pas l'écran", () => {
    const { time, count } = open();
    time.to(LIMIT_MS);
    expect(count()).toBe(1);
  });
  it("l'écran parti en route n'est plus levé", () => {
    const { gate, stop, time, count } = open();
    stop();
    gate.shown();
    time.to(LIMIT_MS);
    expect(count()).toBe(0);
  });
});
