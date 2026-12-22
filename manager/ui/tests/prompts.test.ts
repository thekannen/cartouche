import { test } from "node:test";
import assert from "node:assert/strict";
import {
  afterUpdate,
  askAfterInstall,
  installedTag,
  leftOff,
  startNoticeDone,
  START_WAIT_MS,
} from "../src/prompts.ts";

const row = { enabled: false, status: "off", blocked: null, asks_notice: false };

test("a new mod is asked about once, by the notice when that is due", () => {
  assert.equal(askAfterInstall(row, false), "turn-on");
  assert.equal(askAfterInstall({ ...row, asks_notice: true }, false), "notice");
});

test("an update, or a mod that is on or can't be, is not asked about", () => {
  assert.equal(askAfterInstall(row, true), "nothing");
  assert.equal(askAfterInstall({ ...row, enabled: true }, false), "nothing");
  assert.equal(askAfterInstall({ ...row, blocked: "bad" }, false), "nothing");
  assert.equal(askAfterInstall({ ...row, status: "broken" }, false), "nothing");
  assert.equal(askAfterInstall(undefined, false), "nothing");
});

test("a mod that is off is never said to load", () => {
  assert.equal(leftOff("Rivers"), "Rivers is installed, but off. Switch it on in the mod list.");
  assert.equal(afterUpdate("Rivers", false), "Rivers is updated, but off.");
  assert.equal(afterUpdate("Rivers", true), "Changes apply the next time Wonderdraft starts.");
});

test("Browse says when an installed mod is off", () => {
  assert.equal(installedTag(true), "Installed");
  assert.equal(installedTag(false), "Installed, off");
  assert.equal(installedTag(undefined), "Installed");
});

test("the start message goes once Wonderdraft runs, or had time to", () => {
  assert.equal(startNoticeDone(true, true, 0), true);
  assert.equal(startNoticeDone(false, true, 100), false, "it may not be visible yet");
  assert.equal(startNoticeDone(false, true, START_WAIT_MS), true);
});

test("the warning that no mods load stays while Wonderdraft runs", () => {
  assert.equal(startNoticeDone(true, false, 60_000), false);
  assert.equal(startNoticeDone(false, false, START_WAIT_MS), true);
});
