// Run: node --test tests/  (Node strips the types itself.)
import { test } from "node:test";
import assert from "node:assert/strict";
import { platformOf, setupStep, showSetup } from "../src/setup.ts";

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

test("platformOf tells Windows, macOS and Linux apart", () => {
  assert.equal(platformOf("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15"), "mac");
  assert.equal(platformOf("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Edg/131.0"), "windows");
  assert.equal(platformOf("Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/605.1.15"), "linux");
  // WebKitGTK 2.52's own default, read on Ubuntu 24.04 (2026-12-12).
  assert.equal(
    platformOf(
      "Mozilla/5.0 (X11; Ubuntu; Linux x86_64) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/60.5 Safari/605.1.15",
    ),
    "linux",
  );
});
