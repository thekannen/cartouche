// Browse's sort orders and the stars-and-downloads line. No imports:
// tests/browse-sort.test.ts runs it under plain Node.

export type SortMode = "popular" | "newest" | "name";

export interface Sortable {
  name: string;
  /** YYYY-MM-DD, as the community list writes it. */
  listed: string;
  stars: number | null;
  downloads: number | null;
}

const byName = (a: Sortable, b: Sortable): number =>
  a.name.localeCompare(b.name, "en", { sensitivity: "base" });

/** A sorted copy. Popular: downloads, then stars, then name, and mods the
 * stats don't name last. Newest: the date listed, newest first. */
export function sortEntries<T extends Sortable>(entries: readonly T[], mode: SortMode): T[] {
  const copy = [...entries];
  if (mode === "name") return copy.sort(byName);
  if (mode === "newest") {
    return copy.sort((a, b) => b.listed.localeCompare(a.listed) || byName(a, b));
  }
  return copy.sort((a, b) => {
    const known = Number(b.downloads !== null) - Number(a.downloads !== null);
    return (
      known ||
      (b.downloads ?? 0) - (a.downloads ?? 0) ||
      (b.stars ?? 0) - (a.stars ?? 0) ||
      byName(a, b)
    );
  });
}

const count = (n: number): string => n.toLocaleString("en-US");

/** "★ 3 · 41 downloads", or "" when the stats don't name the mod. */
export function statsText(entry: Sortable): string {
  if (entry.stars === null || entry.downloads === null) return "";
  const noun = entry.downloads === 1 ? "download" : "downloads";
  return `★ ${count(entry.stars)} · ${count(entry.downloads)} ${noun}`;
}
