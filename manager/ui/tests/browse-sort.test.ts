// Run: node --test tests/  (Node strips the types itself.)
import { test } from "node:test";
import assert from "node:assert/strict";
import { sortEntries, statsText } from "../src/browse-sort.ts";

const e = (name: string, listed: string, stars: number | null, downloads: number | null) => ({
  name,
  listed,
  stars,
  downloads,
});

const entries = [
  e("Bravo", "2026-12-01", 5, 10),
  e("alpha", "2026-12-05", 1, 300),
  e("Charlie", "2026-12-03", null, null),
  e("Delta", "2026-12-02", 9, 10),
];

const names = (list: { name: string }[]) => list.map((x) => x.name);

test("popular: downloads, then stars, then name; no stats last", () => {
  assert.deepEqual(names(sortEntries(entries, "popular")), ["alpha", "Delta", "Bravo", "Charlie"]);
});

test("newest: listed date, newest first", () => {
  assert.deepEqual(names(sortEntries(entries, "newest")), ["alpha", "Charlie", "Delta", "Bravo"]);
});

test("name: case-insensitive A to Z", () => {
  assert.deepEqual(names(sortEntries(entries, "name")), ["alpha", "Bravo", "Charlie", "Delta"]);
});

test("sorting leaves the input alone", () => {
  const before = names(entries);
  sortEntries(entries, "name");
  assert.deepEqual(names(entries), before);
});

test("card text: stars and downloads, singular, thousands", () => {
  assert.equal(statsText(e("x", "", 3, 41)), "★ 3 · 41 downloads");
  assert.equal(statsText(e("x", "", 0, 1)), "★ 0 · 1 download");
  assert.equal(statsText(e("x", "", 1200, 15300)), "★ 1,200 · 15,300 downloads");
});

test("card text: nothing when the stats don't name the mod", () => {
  assert.equal(statsText(e("x", "", null, null)), "");
});
