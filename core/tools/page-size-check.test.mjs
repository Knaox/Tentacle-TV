// Les essais de la garde des pages de 16 Ko : des ELF fabriqués, aucun NDK demandé.
//   node --test core/tools/page-size-check.test.mjs
import { test } from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { pageSizeProblem, readElf } from "./page-size-check.mjs";

const script = fileURLToPath(new URL("./page-size-check.mjs", import.meta.url));

/** Un ELF réduit à ses en-têtes : une suite de segments `{ align, offset, address, type }`. */
function elf(bits, segments) {
  const wide = bits === 64;
  const header = wide ? 64 : 52;
  const entry = wide ? 56 : 32;
  const bytes = Buffer.alloc(header + entry * segments.length);
  bytes.writeUInt32BE(0x7f454c46, 0);
  bytes[4] = wide ? 2 : 1;
  bytes[5] = 1;
  const word = (value, at) => (wide ? bytes.writeBigUInt64LE(BigInt(value), at) : bytes.writeUInt32LE(value, at));
  word(header, wide ? 32 : 28);
  bytes.writeUInt16LE(entry, wide ? 54 : 42);
  bytes.writeUInt16LE(segments.length, wide ? 56 : 44);
  segments.forEach(({ type = 1, offset = 0, address = 0, align }, i) => {
    const at = header + entry * i;
    bytes.writeUInt32LE(type, at);
    word(offset, at + (wide ? 8 : 4));
    word(address, at + (wide ? 16 : 8));
    word(align, at + (wide ? 48 : 28));
  });
  return bytes;
}

const problem = (bits, segments) => pageSizeProblem(readElf(elf(bits, segments)));

test("une bibliothèque 64 bits alignée sur 16 Ko ou plus passe", () => {
  assert.equal(problem(64, [{ align: 16_384 }, { align: 16_384, offset: 0x1000, address: 0x5000 }]), null);
  assert.equal(problem(64, [{ align: 65_536 }]), null);
});

test("un seul segment aligné sur 4 Ko suffit à la refuser", () => {
  assert.match(problem(64, [{ align: 16_384 }, { align: 4_096 }]), /4096/);
});

test("un segment dont la place n'est pas congrue à l'adresse est refusé", () => {
  assert.match(problem(64, [{ align: 16_384, offset: 0x1000, address: 0x3000 }]), /congrue/);
});

test("les autres segments (type ≠ PT_LOAD) et les 32 bits ne comptent pas", () => {
  assert.equal(problem(64, [{ align: 16_384 }, { type: 2, align: 8 }]), null);
  assert.equal(problem(32, [{ align: 4_096 }]), null);
  assert.match(problem(64, [{ type: 2, align: 8 }]), /PT_LOAD/);
});

test("la commande : 0 si tout va, 1 sur une mauvaise, une illisible, ou rien à lire", () => {
  const root = mkdtempSync(join(tmpdir(), "tentacle-pages-essai-"));
  const run = (path) => spawnSync(process.execPath, [script, path], { encoding: "utf8" });
  try {
    for (const abi of ["arm64-v8a", "armeabi-v7a", "vide"]) mkdirSync(join(root, "ok", abi), { recursive: true });
    writeFileSync(join(root, "ok/arm64-v8a/a.so"), elf(64, [{ align: 16_384 }]));
    writeFileSync(join(root, "ok/armeabi-v7a/a.so"), elf(32, [{ align: 4_096 }]));
    assert.equal(run(join(root, "ok")).status, 0);
    assert.equal(run(join(root, "ok/vide")).status, 1);
    assert.equal(run(join(root, "absent")).status, 1);

    writeFileSync(join(root, "bad.so"), elf(64, [{ align: 4_096 }]));
    assert.equal(run(join(root, "bad.so")).status, 1);
    writeFileSync(join(root, "junk.so"), "pas un ELF");
    assert.match(run(join(root, "junk.so")).stderr, /illisible/);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});
