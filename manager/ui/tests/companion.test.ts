import { test } from "node:test";
import assert from "node:assert/strict";
import { companionSection, companionOutcome, COMPANION_CHECKBOX, updateText } from "../src/companion.ts";

const offer = (state: string) => ({ repo: "someone/prog", version: "1.2.0", sha256: "ab".repeat(32), state });

const ASK =
  "This mod comes with a separate program from someone/prog. Cartouche checked that it is the file the list approved; that does not make it safe. It runs with your permissions whenever it is started. Cartouche never starts it.";

test("no offer: nothing to show", () => {
  assert.deepEqual(companionSection(null), { lines: [], checkbox: null });
});

test("offer: the question and a ticked box", () => {
  assert.deepEqual(companionSection(offer("offer") as never), {
    lines: [ASK],
    checkbox: { checked: true },
  });
});

test("changed: says it changed, then asks", () => {
  assert.deepEqual(companionSection(offer("changed") as never), {
    lines: ["The program has changed since you last chose.", ASK],
    checkbox: { checked: true },
  });
});

test("declined: unticked, with the same question shown before it can be ticked", () => {
  assert.deepEqual(companionSection(offer("declined") as never), {
    lines: ["You declined its program.", ASK],
    checkbox: { checked: false },
  });
});

test("waiting, blocked, other platform: a line, no box", () => {
  assert.deepEqual(companionSection(offer("waiting") as never), {
    lines: ["Its program is waiting for the list's check. Cartouche will offer it once the check has passed."],
    checkbox: null,
  });
  assert.deepEqual(companionSection(offer("blocked") as never), {
    lines: ["Its program is blocked by the list."],
    checkbox: null,
  });
  assert.deepEqual(companionSection(offer("other_platform") as never), {
    lines: ["Its program is not made for this computer."],
    checkbox: null,
  });
});

test("current: nothing to say", () => {
  assert.deepEqual(companionSection(offer("current") as never), { lines: [], checkbox: null });
});

test("an update row: a program available keeps the mod's version out", () => {
  assert.equal(updateText("newer"), "Update available");
  assert.equal(updateText("newer", "1.2"), "Update available: 1.2");
  assert.equal(updateText("different", "1.2-beta"), "Different version available: 1.2-beta");
  assert.equal(updateText("program"), "Program available");
  assert.equal(updateText("program", "1.1"), "Program available");
});

test("the checkbox label", () => {
  assert.equal(COMPANION_CHECKBOX, "Also install the program");
});

test("the outcome the owner is told", () => {
  assert.equal(companionOutcome(null), null);
  assert.deepEqual(companionOutcome({ installed: true, folder: "C:/x", problem: null }), {
    text: "Its program is installed. Cartouche never starts it.",
    error: false,
  });
  assert.deepEqual(companionOutcome({ installed: false, folder: null, problem: "It was too big." }), {
    text: "The mod is installed, but its program is not: It was too big.",
    error: true,
  });
  // Placed but not recorded: the problem is still shown.
  assert.deepEqual(companionOutcome({ installed: true, folder: "C:/x", problem: "Its program is in place, but Cartouche could not record it: x" }), {
    text: "Its program is in place, but Cartouche could not record it: x",
    error: true,
  });
});

// `display: flex` on the label beats the browser's [hidden] default, so the
// box showed in the states that have none. Pin the rule that hides it.
import { readFileSync } from "node:fs";
test("a hidden checkbox label stays hidden", () => {
  const css = readFileSync(new URL("../src/style.css", import.meta.url), "utf8");
  assert.match(css, /#mod-companion \.check\[hidden\]\s*\{\s*display:\s*none;?\s*\}/);
});
