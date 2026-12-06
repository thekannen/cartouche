// The terms are compiled into the window: Tauri serves `.md` files as
// text/html and the CSP's connect-src has no 'self', so a run-time fetch of
// TERMS.md failed in the built app ("The terms couldn't be loaded.").
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, existsSync } from "node:fs";

const browse = readFileSync(new URL("../src/browse.ts", import.meta.url), "utf8");

test("the terms are bundled, not fetched", () => {
  assert.ok(existsSync(new URL("../src/TERMS.md", import.meta.url)), "src/TERMS.md is missing");
  assert.ok(!existsSync(new URL("../public/TERMS.md", import.meta.url)), "public/TERMS.md should be gone");
  assert.match(browse, /from "\.\/TERMS\.md\?raw"/);
  assert.doesNotMatch(browse, /fetch\(\s*["']\/TERMS\.md/);
});
