// The Browse tab (spec §10): the community list's Wonderdraft entries, read
// through the `browse` command. Versions are read lazily, only for rows that
// come into view. Every piece of text goes in through `textContent`.

import { invoke } from "@tauri-apps/api/core";
import { sortEntries, statsText, type SortMode } from "./browse-sort";

export interface BrowseEntry {
  id: string;
  name: string;
  author: string;
  description: string;
  repo: string;
  installed: boolean;
  /** YYYY-MM-DD, from the community list. */
  listed: string;
  /** From the list's daily stats; null when they don't name the mod. */
  stars: number | null;
  downloads: number | null;
}

interface BrowseView {
  entries: BrowseEntry[];
  notice: string | null;
}

interface ReleaseInfo {
  version: string;
  supported_wonderdraft: string[];
  /** The release's `mod.json` documentation page (https only). */
  docs: string | null;
}

/** The host a link goes to, shown before it is opened. */
export function hostOf(url: string): string {
  try {
    return new URL(url).host;
  } catch {
    return url;
  }
}

export interface BrowseHooks {
  /** Opens the install preview for a listed entry. */
  install(entry: BrowseEntry): void;
  /** Ids installed right now (the overview may be newer than the list). */
  installedIds(): Set<string>;
  /** Runs after every list read: the overview may have changed under it. */
  afterBrowse(): Promise<void>;
  say(text: string, kind: "error" | "notice"): void;
}

const $ = <T extends HTMLElement>(id: string): T => {
  const element = document.getElementById(id);
  if (!element) throw new Error(`Missing #${id}`);
  return element as T;
};

function el<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  props: Partial<HTMLElementTagNameMap[K]> = {},
  ...children: (Node | string)[]
): HTMLElementTagNameMap[K] {
  const node = Object.assign(document.createElement(tag), props);
  node.append(...children);
  return node;
}

function button(label: string, onClick: () => void, cls = ""): HTMLButtonElement {
  const b = el("button", { type: "button", textContent: label, className: cls });
  b.addEventListener("click", onClick);
  return b;
}

const TERMS_FAILED = "The terms couldn't be loaded.";

/** TERMS.md ships in `public/`, which Vite serves at the root. */
async function loadTerms(): Promise<string | null> {
  try {
    const response = await fetch("/TERMS.md", { cache: "no-store" });
    // A missing file may come back as the app's own index.html.
    const type = response.headers.get("content-type") ?? "";
    if (!response.ok || type.includes("text/html")) return null;
    const text = (await response.text()).trim();
    if (!text || text.slice(0, 15).toLowerCase().startsWith("<!doctype")) return null;
    return text;
  } catch {
    return null;
  }
}

/** Text with `**bold**` spans, as nodes (never HTML). */
function inline(parent: HTMLElement, text: string): void {
  text.split("**").forEach((part, i) => {
    if (!part) return;
    if (i % 2 === 1) parent.append(el("strong", {}, part));
    else parent.append(document.createTextNode(part));
  });
}

/**
 * The little Markdown TERMS.md uses: a `#` title (dropped, the dialog has
 * one), paragraphs and a numbered list whose items wrap onto indented lines.
 */
function renderTerms(target: HTMLElement, markdown: string): void {
  target.replaceChildren();
  let list: HTMLOListElement | null = null;
  for (const block of markdown.replace(/\r\n/g, "\n").split(/\n\s*\n/)) {
    const lines = block.split("\n");
    if (lines[0].startsWith("# ")) lines.shift();
    if (lines.length === 0) continue;
    if (/^\d+\.\s/.test(lines[0])) {
      list = list ?? (target.appendChild(el("ol")) as HTMLOListElement);
      let item = "";
      const flush = () => {
        if (!item) return;
        const li = el("li");
        inline(li, item);
        list?.append(li);
        item = "";
      };
      for (const line of lines) {
        const start = line.match(/^\d+\.\s+(.*)$/);
        if (start) {
          flush();
          item = start[1];
        } else {
          item += " " + line.trim();
        }
      }
      flush();
    } else {
      list = null;
      const p = el("p");
      inline(p, lines.map((l) => l.trim()).join(" "));
      target.append(p);
    }
  }
}

/** Binds the terms dialog; returns the function that shows it. */
export function bindTerms(): () => Promise<void> {
  const dialog = $<HTMLDialogElement>("terms-dialog");
  const text = $("terms-text");
  let terms: string | null = null;
  $("terms-close").addEventListener("click", () => dialog.close());
  return async () => {
    if (!dialog.open) dialog.showModal();
    if (terms === null) {
      text.textContent = "Loading the terms…";
      terms = await loadTerms();
    }
    if (terms === null) text.textContent = TERMS_FAILED;
    else renderTerms(text, terms);
  };
}

/** How many release manifests are read at once. */
const PARALLEL = 4;

export function bindBrowse(hooks: BrowseHooks, showTerms: () => void): { load(): Promise<void>; draw(): void } {
  const list = $("browse-rows");
  const hint = $("browse-hint");
  const count = $("browse-count");
  const noticeBox = $("browse-notice");
  const search = $<HTMLInputElement>("browse-search");
  const sort = $<HTMLSelectElement>("browse-sort");

  let entries: BrowseEntry[] = [];
  let notice: string | null = null;
  let loaded = false;
  let loading = false;

  // Lazy versions: one read per repo, only once its row has been seen.
  const details = new Map<string, ReleaseInfo | "failed" | "pending">();
  const metaFor = new Map<string, HTMLElement[]>();
  const docsFor = new Map<string, HTMLElement[]>();
  const repoOf = new WeakMap<Element, string>();
  const queue: string[] = [];
  let running = 0;

  function setMeta(meta: HTMLElement, info: ReleaseInfo | "failed" | "pending" | undefined): void {
    if (info === undefined || info === "pending") {
      meta.textContent = "Checking the latest version…";
    } else if (info === "failed") {
      meta.textContent = "Latest version unavailable";
    } else {
      const supports = info.supported_wonderdraft.join(", ") || "no declared Wonderdraft versions";
      meta.textContent = `${info.version} · supports ${supports}`;
    }
  }

  /** A Docs button once the release names a docs page. */
  function setDocs(slot: HTMLElement, info: ReleaseInfo | "failed" | "pending" | undefined): void {
    slot.replaceChildren();
    if (info === undefined || typeof info === "string" || !info.docs) return;
    const url = info.docs;
    const docs = button(
      "Docs",
      () => invoke("open_docs", { url }).catch((e) => hooks.say(String(e), "error")),
      "quiet",
    );
    docs.title = `Opens ${hostOf(url)} in your browser`;
    slot.append(docs);
  }

  function pump(): void {
    while (running < PARALLEL && queue.length > 0) {
      const repo = queue.shift() as string;
      running += 1;
      invoke<ReleaseInfo>("browse_details", { repo })
        .then((info) => details.set(repo, info))
        .catch(() => details.set(repo, "failed"))
        .finally(() => {
          running -= 1;
          for (const meta of metaFor.get(repo) ?? []) setMeta(meta, details.get(repo));
          for (const slot of docsFor.get(repo) ?? []) setDocs(slot, details.get(repo));
          pump();
        });
    }
  }

  const observer = new IntersectionObserver(
    (seen) => {
      for (const item of seen) {
        if (!item.isIntersecting) continue;
        const repo = repoOf.get(item.target);
        observer.unobserve(item.target);
        if (!repo || details.has(repo)) continue;
        details.set(repo, "pending");
        queue.push(repo);
      }
      pump();
    },
    { root: document.querySelector("main"), rootMargin: "200px 0px" },
  );

  function draw(): void {
    observer.disconnect();
    metaFor.clear();
    docsFor.clear();
    list.replaceChildren();

    noticeBox.hidden = !notice;
    noticeBox.textContent = notice ?? "";

    const needle = search.value.trim().toLowerCase();
    const shown = sortEntries(
      entries.filter((e) =>
        [e.name, e.author, e.description].some((field) => field.toLowerCase().includes(needle)),
      ),
      sort.value as SortMode,
    );
    const installed = hooks.installedIds();

    for (const entry of shown) {
      const meta = el("div", { className: "mono muted" });
      setMeta(meta, details.get(entry.repo));
      metaFor.set(entry.repo, [...(metaFor.get(entry.repo) ?? []), meta]);

      const actions = el("div", { className: "browse-actions" });
      if (entry.installed || installed.has(entry.id)) {
        actions.append(el("span", { className: "tag", textContent: "Installed" }));
      } else {
        actions.append(button("Install", () => hooks.install(entry)));
      }
      const repoButton = button(
        "Repo",
        () => invoke("open_repo", { repo: entry.repo }).catch((e) => hooks.say(String(e), "error")),
        "quiet",
      );
      repoButton.title = `Opens github.com/${entry.repo} in your browser`;
      const docsSlot = el("span", { className: "docs-slot" });
      setDocs(docsSlot, details.get(entry.repo));
      docsFor.set(entry.repo, [...(docsFor.get(entry.repo) ?? []), docsSlot]);
      actions.append(repoButton, docsSlot);

      const row = el(
        "div",
        { className: "browse-row" },
        el(
          "div",
          { className: "browse-main" },
          el(
            "div",
            { className: "browse-title" },
            el("span", { className: "name", textContent: entry.name }),
            el("span", { className: "muted", textContent: `by ${entry.author}` }),
            el("span", { className: "stats muted", textContent: statsText(entry) }),
          ),
          meta,
          el("p", { className: "browse-desc", textContent: entry.description }),
        ),
        actions,
      );
      repoOf.set(row, entry.repo);
      list.append(row);
      if (!details.has(entry.repo)) observer.observe(row);
    }

    count.textContent = loaded ? `${entries.length} listed` : "";
    hint.textContent = !loaded
      ? loading
        ? "Reading the community list…"
        : ""
      : entries.length === 0
        ? notice
          ? "The community list isn't available yet."
          : "No mods are on the community list yet."
        : shown.length === 0
          ? "No community mod matches the search."
          : "";
  }

  async function load(): Promise<void> {
    if (loading) return;
    loading = true;
    draw();
    try {
      const view = await invoke<BrowseView>("browse");
      entries = view.entries;
      notice = view.notice;
      loaded = true;
      // Try failed reads again on the next look.
      for (const [repo, info] of details) if (info === "failed") details.delete(repo);
    } catch (e) {
      notice = String(e);
      loaded = true;
    } finally {
      loading = false;
      draw();
    }
    await hooks.afterBrowse();
  }

  search.addEventListener("input", draw);
  sort.addEventListener("change", draw);
  $("browse-terms").addEventListener("click", () => showTerms());

  return { load, draw };
}
