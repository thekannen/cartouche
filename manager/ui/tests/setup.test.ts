// Run: node --test tests/  (Node strips the types itself.)
import { test } from "node:test";
import assert from "node:assert/strict";
import { setupStep, showSetup } from "../src/setup.ts";

const absent = { kind: "absent" } as const;
const ours = { kind: "ours" } as const;
const foreign = { kind: "foreign", head: "[autoload]" } as const;

test("no folder chosen: the folder step", () => {
  assert.equal(setupStep({ install_dir: null, loader: absent }), "folder");
});

test("folder chosen, no loader: the loader step", () => {
  assert.equal(setupStep({ install_dir: "C:/WD", loader: absent }), "loader");
});

test("another tool's override.cfg: the loader step, where its refusal shows", () => {
  assert.equal(setupStep({ install_dir: "C:/WD", loader: foreign }), "loader");
});

test("our loader installed, even an older one: done", () => {
  assert.equal(setupStep({ install_dir: "C:/WD", loader: ours }), "done");
});

test("setup shows until done, unless skipped", () => {
  assert.equal(showSetup({ install_dir: null, loader: absent }, false), true);
  assert.equal(showSetup({ install_dir: null, loader: absent }, true), false);
  assert.equal(showSetup({ install_dir: "C:/WD", loader: ours }, false), false);
});
