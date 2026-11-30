import { EventEmitter } from "events";
import type { Socket } from "dgram";
import { describe, expect, it, vi } from "vitest";
import { DISCOVERY_PORT, ReplyBudget, discoveryPort, isDiscoveryQuestion, publishedHttpPort, startDiscoveryResponder } from "./discoveryResponder";

class FakeSocket extends EventEmitter {
  sent: Array<{ payload: string; port: number; address: string }> = [];
  bound: number | null = null;
  bind(port: number, _host: string, done: () => void) {
    this.bound = port;
    done();
  }
  send(payload: string, port: number, address: string) {
    this.sent.push({ payload, port, address });
  }
  unref() {}
  close() {}
}

const reply = async () => ({ Id: "serveur-1", Name: "Maison", Version: "1.50.0", Port: 3000 });
const ask = (socket: FakeSocket, text: string, address: string) => socket.emit("message", Buffer.from(text), { address, port: 40_000, family: "IPv4", size: text.length });
const settle = () => new Promise((resolve) => setImmediate(resolve));

function responder(enabled = true) {
  const socket = new FakeSocket();
  vi.spyOn(console, "log").mockImplementation(() => undefined);
  startDiscoveryResponder({ port: 7360, createSocket: () => socket as unknown as Socket, reply, enabled: () => enabled });
  return socket;
}

describe("le répondeur de détection du réseau local", () => {
  it("répond à la question, à qui la pose, par le port publié — jamais par une adresse", async () => {
    const socket = responder();
    ask(socket, "who is TentacleServer?", "192.168.1.42");
    ask(socket, "WHO IS tentacleserver?", "::ffff:10.0.0.7");
    await settle();
    expect(socket.bound).toBe(7360);
    expect(socket.sent.map((sent) => [sent.address, sent.port])).toEqual([["192.168.1.42", 40_000], ["::ffff:10.0.0.7", 40_000]]);
    expect(JSON.parse(socket.sent[0].payload)).toEqual({ Id: "serveur-1", Name: "Maison", Version: "1.50.0", Port: 3000 });
  });

  it("se tait devant une autre question, une adresse publique, une question trop longue, ou coupé", async () => {
    const socket = responder();
    ask(socket, "who is JellyfinServer?", "192.168.1.42");
    ask(socket, "who is TentacleServer?", "203.0.113.9");
    ask(socket, `who is TentacleServer?${"x".repeat(600)}`, "192.168.1.42");
    const off = responder(false);
    ask(off, "who is TentacleServer?", "192.168.1.42");
    await settle();
    expect(socket.sent).toHaveLength(0);
    expect(off.sent).toHaveLength(0);
  });

  it("bride son débit : cinq par adresse et vingt en tout, par seconde", () => {
    const budget = new ReplyBudget();
    const answers = (address: string, count: number, at: number) => Array.from({ length: count }, () => budget.allow(address, at)).filter(Boolean).length;
    expect(answers("192.168.1.2", 9, 1_000)).toBe(5);
    expect(answers("192.168.1.3", 5, 1_000) + answers("192.168.1.4", 5, 1_000) + answers("192.168.1.5", 9, 1_999)).toBe(15);
    expect(answers("192.168.1.6", 5, 1_500)).toBe(0);
    expect(answers("192.168.1.2", 9, 2_000)).toBe(5);
  });

  it("lit ses ports : le publié d'abord, 7360 d'office, « off » le coupe", () => {
    expect(publishedHttpPort({ TENTACLE_HOST_PORT: "8443", PORT: "3000" })).toBe(8443);
    expect(publishedHttpPort({ PORT: "3000" })).toBe(3000);
    expect(publishedHttpPort({ TENTACLE_HOST_PORT: "abc" })).toBe(3001);
    expect(discoveryPort({})).toBe(DISCOVERY_PORT);
    expect(discoveryPort({ TENTACLE_DISCOVERY_PORT: "5807" })).toBe(5807);
    expect(discoveryPort({ TENTACLE_DISCOVERY_PORT: "off" })).toBeNull();
    expect(discoveryPort({ TENTACLE_DISCOVERY: "off", TENTACLE_DISCOVERY_PORT: "5807" })).toBeNull();
    expect(startDiscoveryResponder({ port: null })).toBeNull();
    expect(isDiscoveryQuestion(Buffer.from("x who is tentacleserver? x"))).toBe(true);
  });
});
