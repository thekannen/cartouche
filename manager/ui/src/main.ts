// The mod manager window (spec §10). Every button calls one Rust command,
// which saves settings, rewrites plan.json and returns the whole overview;
// the window then redraws from it. The network is read only by the Rust
// side (the community list, release manifests and downloads).

import "@fontsource/ibm-plex-sans/latin-400.css";
import "@fontsource/ibm-plex-sans/latin-500.css";
import "@fontsource/ibm-plex-mono/latin-400.css";
import "@fontsource/ibm-plex-mono/latin-500.css";
import "@fontsource/newsreader/latin-500.css";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { bindDeveloperView } from "./developer";
import { bindBrowse, bindTerms, hostOf, type BrowseEntry } from "./browse";
import {
  companionOutcome,
  companionSection,
  COMPANION_CHECKBOX,
  updateText,
  type CompanionOffer,
  type CompanionResult,
} from "./companion";
import {
  afterUpdate,
  askAfterInstall,
  installedOff,
  installedTag,
  leftOff,
  startNoticeDone,
  START_WAIT_MS,
} from "./prompts";
import { platformOf, setupStep, showSetup } from "./setup";
import pkg from "../package.json";

type LoaderState =
  | { kind: "absent" }
  | { kind: "ours" }
  | { kind: "foreign"; head: string };

interface Row {
  id: string;
  name: string;
  version: string | null;
  supports: string[];
  enabled: boolean;
  status: string;
  status_text: string;
  can_force: boolean;
  forced_for: string | null;
  problem: string | null;
  last_start: string | null;
  /** Where it was installed from: Browse, GitHub link, Web link, ZIP file · name, Added by hand. */
  installed_from: string;
  /** How it ran, read with its switch. */
  run_state: "loaded" | "forced" | "next-start" | "skipped" | "failed" | "off-loaded" | "off";
  /** Why it was skipped or failed at the last start. */
  run_detail: string | null;
  /** The community list removed it: the reason. It can't be switched on. */
  blocked: string | null;
  /** Its GitHub owner/name: where it came from, else its mod.json `repo`. */
  repo: string | null;
  /** The host `repo` is on ("GitHub"). */
  repo_host: string | null;
  /** Its mod.json `docs` page (https only). */
  docs: string | null;
  /** Its mod.json icon as a data:image/png URL. */
  icon: string | null;
  /** Why its declared icon can't be shown (it runs without one). */
  icon_problem: string | null;
  /** A companion program of this mod is installed. */
  has_companion: boolean;
  /** Switching it on shows the first-use notice first. */
  asks_notice: boolean;
}

/** The mod's icon, or its first letter on a plain tile. */
function modIcon(row: Row, size: "small" | "large"): HTMLElement {
  if (row.icon) {
    return el("img", { className: `mod-icon ${size}`, src: row.icon, alt: "" });
  }
  const letter = (row.name.trim()[0] ?? "?").toUpperCase();
  return el("span", { className: `mod-icon ${size} placeholder`, textContent: letter });
}

interface UpdateInfo {
  id: string;
  installed: string;
  available: string;
  kind: "newer" | "different" | "program";
}

interface LastRun {
  time: number;
  plan_matched: boolean;
}

interface Overview {
  state_dir: string;
  install_dir: string | null;
  default_install_dir: string | null;
  target: string | null;
  loader: LoaderState;
  loader_current: boolean;
  loader_older: boolean;
  installed_loader_version: string | null;
  loader_version: string | null;
  refusal: string | null;
  exe_known: boolean;
  version: string | null;
  version_changed: boolean;
  rows: Row[];
  last_run: LastRun | null;
  notice: string | null;
  /** A macOS app: mods load only when Cartouche starts Wonderdraft. */
  start_needed: boolean;
  /** Start would start Wonderdraft with Cartouche. */
  can_start: boolean;
  /** Wonderdraft is running now. */
  running: boolean;
  /** Nothing changed: the first-use notice must be accepted first. */
  needs_notice: boolean;
}

const $ = <T extends HTMLElement>(id: string): T => {
  const el = document.getElementById(id);
  if (!el) throw new Error(`missing #${id}`);
  return el as T;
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

let busy = false;
/** When "Starting Wonderdraft…" was said, while it is still showing. */
let startSaid: number | null = null;

function say(text: string | null, kind: "error" | "notice" = "notice"): void {
  startSaid = null;
  const box = $("message");
  box.hidden = !text;
  box.textContent = text ?? "";
  box.className = `message ${kind}`;
}

/** Commands that change what Wonderdraft loads. */
const CHANGES = new Set(["set_enabled", "force", "unforce", "install", "uninstall", "install_mod", "remove_mod"]);

/** Runs one command; draws the overview it returns, or shows its refusal.
 * Returns the overview, or null when it was refused or another command ran. */
async function run(command: string, args: Record<string, unknown> = {}): Promise<Overview | null> {
  if (busy) return null;
  busy = true;
  document.body.classList.add("busy");
  try {
    const o = await invoke<Overview>(command, args);
    draw(o);
    const changed = CHANGES.has(command) && !o.needs_notice;
    const setUp = justSetUp;
    justSetUp = false;
    say(o.notice ?? (setUp ? SET_UP : changed ? "Changes apply the next time you start Wonderdraft." : null), "notice");
    if (command === "start_wonderdraft") startSaid = Date.now();
    return o;
  } catch (e) {
    say(String(e), "error");
    // Redraw from disk so the window never shows a change that didn't happen.
    try {
      draw(await invoke<Overview>("overview"));
    } catch {
      /* the refusal above says enough */
    }
    return null;
  } finally {
    busy = false;
    document.body.classList.remove("busy");
  }
}

const PLATFORM = platformOf(navigator.userAgent);
/** macOS: Wonderdraft is an app, which the folder picker shows as a file. */
const MAC = PLATFORM === "mac";
const WINDOWS = PLATFORM === "windows";
/** What the owner chooses: an app on macOS, a folder elsewhere. */
const PLACE = MAC ? "Wonderdraft app" : "Wonderdraft folder";
const SEP = WINDOWS ? "\\" : "/";

const showTerms = bindTerms();
const noticeDialog = $<HTMLDialogElement>("notice-dialog");
$("notice-terms").addEventListener("click", () => void showTerms());

/** The first-use notice (spec §10), after `lead` when there is something to
 * say first. Resolves true on "Turn it on". */
function askNotice(lead = ""): Promise<boolean> {
  $("notice-lead").textContent = lead;
  $("notice-lead").hidden = !lead;
  return new Promise((resolve) => {
    let answer = false;
    $("notice-yes").onclick = () => {
      answer = true;
      noticeDialog.close();
    };
    $("notice-no").onclick = () => noticeDialog.close();
    noticeDialog.addEventListener("close", () => resolve(answer), { once: true });
    noticeDialog.showModal();
  });
}

/** Switches a mod on (or forces it). When the backend asks for the notice
 * first, nothing has changed yet: show it, and on "Turn it on" accept it and
 * ask again. Resolves false only when the owner declined the notice. */
async function turnOn(command: "set_enabled" | "force", args: Record<string, unknown>, lead = ""): Promise<boolean> {
  const o = await run(command, args);
  if (!o?.needs_notice) return true;
  if (!(await askNotice(lead))) return false;
  if (await run("accept_notice")) await run(command, args);
  return true;
}

const turnOnDialog = $<HTMLDialogElement>("turn-on-dialog");

/** Asks whether to switch on a mod just installed. Closing it leaves the mod
 * off, and that button has the focus. */
function askTurnOn(name: string): Promise<boolean> {
  $("turn-on-title").textContent = installedOff(name);
  return new Promise((resolve) => {
    let answer = false;
    $("turn-on-yes").onclick = () => {
      answer = true;
      turnOnDialog.close();
    };
    $("turn-on-no").onclick = () => turnOnDialog.close();
    turnOnDialog.addEventListener("close", () => resolve(answer), { once: true });
    turnOnDialog.showModal();
  });
}

/** After an install: asks whether to switch a new mod on, then says how it
 * was left and what became of its program. */
async function finishInstall(o: Overview, preview: PackagePreview): Promise<void> {
  const row = o.rows.find((r) => r.id === preview.id);
  const answer = o as Overview & { companion?: CompanionResult | null; news?: string | null };
  const outcome = companionOutcome(answer.companion);
  // Said besides the install, some of it only once: kept in what is said last.
  const also = [answer.news, outcome?.text].filter(Boolean).join(" ");
  const kind = outcome?.error ? "error" : "notice";
  const ask = askAfterInstall(row, preview.replacing);
  if (!row || ask === "nothing") {
    if (outcome) say(outcome.error ? also : `${afterUpdate(preview.name, row?.enabled ?? false)} ${also}`, kind);
    return;
  }
  const on =
    (ask === "notice" || (await askTurnOn(row.name))) &&
    (await turnOn("set_enabled", { id: row.id, on: true }, installedOff(row.name)));
  if (!on) {
    say(`${leftOff(row.name)} ${also}`.trim(), kind);
  } else if (also) {
    // run() has said how switching it on went: keep that, and its colour.
    const box = $("message");
    const failed = outcome?.error || box.classList.contains("error");
    say(`${box.textContent} ${also}`.trim(), failed ? "error" : "notice");
  }
}

async function chooseFolder(): Promise<void> {
  const picked = await open(
    MAC
      ? {
          directory: false,
          multiple: false,
          title: "Choose Wonderdraft",
          defaultPath: "/Applications",
          filters: [{ name: "Applications", extensions: ["app"] }],
        }
      : { directory: true, multiple: false, title: "Choose the Wonderdraft folder" },
  );
  if (typeof picked === "string") await run("set_install_dir", { path: picked });
}

interface PackagePreview {
  id: string;
  name: string;
  version: string;
  supported_wonderdraft: string[];
  replacing: boolean;
  source: string;
  /** The ZIP a release manifest pointed at, when it differs from `source`. */
  download: string | null;
  /** Browse · owner/name, GitHub · owner/name, a link's host, or a ZIP's file name. */
  from: string;
  download_file: string | null;
  download_host: string | null;
  /** It came from the community list. */
  listed: boolean;
  /** The whole warning when it replaces a mod installed from another source. */
  replaces_source: string | null;
  /** The program the release offers alongside the mod. */
  companion: CompanionOffer | null;
}

let currentVersion: string | null = null;
/** The package the install dialog shows, once it is checked. */
let staged: PackagePreview | null = null;
/** An install is under way: closing its dialog then discards nothing, and
 * must not make the window busy just when the next question is due. */
let installing = false;
const modDialog = $<HTMLDialogElement>("install-mod-dialog");
const modPreview = $("mod-preview");
const modConfirm = $<HTMLButtonElement>("mod-confirm");
const modUrl = $<HTMLInputElement>("mod-url");
const modWarning = $("mod-warning");
const modCompanion = $("mod-companion");
const modCompanionLines = $("mod-companion-lines");
const modCompanionBox = $<HTMLInputElement>("mod-companion-box");

function packageMessage(text: string, error = false): void {
  modPreview.hidden = !text;
  modPreview.textContent = text;
  modPreview.classList.toggle("warn-text", error);
}

/** The staged package as labelled lines. */
function packageLines(title: string, lines: [string, string][]): void {
  modPreview.hidden = false;
  modPreview.classList.remove("warn-text");
  modPreview.replaceChildren(
    el("strong", { textContent: title }),
    ...lines.map(([label, value]) =>
      el(
        "div",
        { className: "preview-line" },
        el("span", { className: "muted", textContent: label }),
        el("span", { textContent: value }),
      ),
    ),
  );
}

/** The companion question, or nothing when the release has no program. */
function drawCompanion(offer: CompanionOffer | null): void {
  const section = companionSection(offer);
  modCompanion.hidden = section.lines.length === 0 && !section.checkbox;
  modCompanionLines.replaceChildren(...section.lines.map((text) => el("p", { textContent: text })));
  modCompanionBox.parentElement!.hidden = !section.checkbox;
  $("mod-companion-label").textContent = COMPANION_CHECKBOX;
  modCompanionBox.checked = section.checkbox?.checked ?? false;
}

function warnMessage(lines: string[]): void {
  modWarning.hidden = lines.length === 0;
  modWarning.textContent = lines.join("\n");
}

/** Stages a package (download and checks run in Rust) and previews it. */
async function stage(work: () => Promise<PackagePreview>, waiting: string, update = false): Promise<void> {
  if (busy) return;
  busy = true;
  staged = null;
  modConfirm.disabled = true;
  warnMessage([]);
  drawCompanion(null);
  packageMessage(waiting);
  try {
    const preview = await work();
    if (!modDialog.open) return;
    const supports = currentVersion
      ? preview.supported_wonderdraft.includes(currentVersion)
        ? `supports Wonderdraft ${currentVersion}`
        : `support for Wonderdraft ${currentVersion} is undeclared`
      : `supports ${preview.supported_wonderdraft.join(", ") || "no declared Wonderdraft versions"}`;
    const lines: [string, string][] = [
      ["Version", `${preview.version}, ${supports}`],
      ["From", preview.from],
    ];
    if (preview.download_file) {
      const host = preview.download_host ? `, from ${preview.download_host}` : "";
      lines.push(["Download", `${preview.download_file}${host}, checked against its sha256`]);
    }
    packageLines(preview.name, lines);
    const warnings: string[] = [];
    if (!preview.listed) warnings.push("Not on the list. Install it only if you trust its author.");
    if (preview.replaces_source) warnings.push(preview.replaces_source);
    warnMessage(warnings);
    drawCompanion(preview.companion);
    modConfirm.textContent = update ? "Update" : preview.replacing ? "Replace installed version" : "Install";
    staged = preview;
    modConfirm.disabled = false;
  } catch (e) {
    packageMessage(String(e), true);
  } finally {
    if (!modDialog.open) await invoke("discard_mod").catch(() => {});
    busy = false;
  }
}

function previewMod(kind: "zip" | "url", value: string): Promise<void> {
  return stage(
    () => invoke<PackagePreview>("prepare_mod", { source: { kind, value } }),
    kind === "url" ? "Downloading and checking the package…" : "Checking the package…",
  );
}

/** Opens the install dialog. With `work`, the package is already chosen
 * (a listed entry or an update), so the URL and ZIP pickers are hidden. */
function openInstall(title: string, work?: () => Promise<PackagePreview>, update = false): void {
  if (busy) return;
  $("install-mod-title").textContent = title;
  $("mod-pick").hidden = !!work;
  modUrl.value = "";
  modConfirm.textContent = update ? "Update" : "Install";
  modConfirm.disabled = true;
  packageMessage("");
  warnMessage([]);
  drawCompanion(null);
  modDialog.showModal();
  if (work) void stage(work, "Downloading and checking the package…", update);
}

function installListed(entry: BrowseEntry): void {
  openInstall(`Install ${entry.name}`, () =>
    invoke<PackagePreview>("prepare_mod", { source: { kind: "listed", value: entry.repo } }),
  );
}

function updateMod(row: Row): void {
  // The same version, offered for its program: say so in the title.
  const title = updateFor(row)?.kind === "program" ? `${row.name}: program available` : `Update ${row.name}`;
  openInstall(title, () => invoke<PackagePreview>("prepare_update", { id: row.id }), true);
}

$("add-mod").addEventListener("click", () => openInstall("Install Mod"));
$("browse-install").addEventListener("click", () => openInstall("Install Mod"));
$("start-wonderdraft").addEventListener("click", () => void run("start_wonderdraft"));
$("mod-url-form").addEventListener("submit", (event) => {
  event.preventDefault();
  void previewMod("url", modUrl.value);
});
$("mod-zip").addEventListener("click", async () => {
  if (busy) return;
  try {
    const picked = await open({
      multiple: false,
      title: "Choose a mod ZIP",
      filters: [{ name: "Mod ZIP", extensions: ["zip"] }],
    });
    if (typeof picked === "string" && modDialog.open) await previewMod("zip", picked);
  } catch (e) {
    packageMessage(String(e), true);
  }
});
$("mod-cancel").addEventListener("click", () => modDialog.close());
modDialog.addEventListener("close", async () => {
  if (busy || installing) return;
  busy = true;
  try {
    await invoke("discard_mod");
  } catch (e) {
    say(String(e), "error");
  } finally {
    busy = false;
  }
});
modConfirm.addEventListener("click", () => {
  const preview = staged;
  if (busy || !preview) return;
  // Only a shown, ticked box asks for the program.
  const withCompanion = !modCompanionBox.parentElement!.hidden && modCompanionBox.checked;
  installing = true;
  void run("install_mod", { withCompanion }).then(async (o) => {
    if (!o) return;
    browse.draw();
    await finishInstall(o, preview);
    installing = false;
    browse.draw();
    await checkUpdates();
  }).finally(() => {
    installing = false;
  });
  modDialog.close();
});

function drawDir(o: Overview): void {
  const line = $("dir-line");
  line.replaceChildren(el("span", { className: "label", textContent: "Wonderdraft:" }));
  if (o.install_dir) {
    line.append(
      el("span", { className: "path", textContent: o.install_dir }),
      o.target && o.target !== "Wonderdraft"
        ? el("span", { className: "tag", textContent: o.target })
        : "",
      button("Change", chooseFolder),
    );
    return;
  }
  line.append(el("span", { className: "muted", textContent: MAC ? "not chosen yet." : "no folder chosen yet." }));
  if (o.default_install_dir) {
    const dir = o.default_install_dir;
    line.append(button(`Use ${dir}`, () => run("set_install_dir", { path: dir })));
  }
  line.append(button(MAC ? "Choose Wonderdraft…" : "Choose folder…", chooseFolder));
}

function drawLoader(o: Overview): void {
  const line = $("loader-line");
  line.replaceChildren(el("span", { className: "label", textContent: "Loader:" }));
  if (!o.install_dir) {
    line.append(el("span", { className: "muted", textContent: `choose the ${PLACE} first.` }));
    return;
  }
  switch (o.loader.kind) {
    case "ours":
      if (o.loader_current) {
        line.append(
          el("span", { className: "ok", textContent: "installed ✓" }),
          button("Uninstall", () => run("uninstall")),
          button("Reinstall", () => run("install"), "quiet"),
        );
      } else {
        // An older (or other) Cartouche installed the copy Wonderdraft runs.
        line.append(
          el("span", { className: "warn-text", textContent: loaderUpdateText(o) }),
          button("Update Loader", () => run("install"), "primary"),
          button("Uninstall", () => run("uninstall"), "quiet"),
        );
      }
      break;
    case "absent":
      line.append(el("span", { textContent: "not installed" }), button("Install", () => run("install")));
      break;
    case "foreign":
      // The refusal (spec §7) explains it; there is no Install button.
      break;
  }
  if (o.refusal) line.append(el("div", { className: "refusal", textContent: o.refusal }));
}

function drawVersion(o: Overview): void {
  const line = $("version-line");
  line.replaceChildren(el("span", { className: "label", textContent: "Version:" }));
  if (!o.install_dir) {
    line.append(el("span", { className: "muted", textContent: "unknown" }));
    return;
  }
  if (!o.exe_known) {
    line.append(
      el("span", {
        className: "muted",
        textContent: `unknown: no Wonderdraft executable is known for this ${MAC ? "app" : "folder"}.`,
      }),
    );
    return;
  }
  if (o.version) {
    line.append(
      el("span", { className: "value", textContent: o.version }),
      el("span", {
        className: "muted",
        textContent: ` (changed since last start? ${o.version_changed ? "yes" : "no"})`,
      }),
    );
    return;
  }
  line.append(
    el("span", {
      className: "muted",
      textContent: "Start Wonderdraft to detect its version. Enabled compatible mods will load the next time Wonderdraft starts.",
    }),
  );
  // Fallback when detection finds nothing: name it by hand (from Wonderdraft's
  // Help box). Saved for this exact executable only, as detection does.
  const input = el("input", {
    type: "text",
    placeholder: "e.g. 1.1.8.2",
    size: 10,
    title: "The version in Wonderdraft's Help box",
  });
  input.setAttribute("aria-label", "Wonderdraft version");
  const form = el(
    "form",
    { className: "version-form" },
    el("span", { className: "muted", textContent: " Or enter it: " }),
    input,
    el("button", { type: "submit", textContent: "Save", className: "small" }),
  );
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    if (input.value.trim()) void run("set_version", { version: input.value });
  });
  line.append(form);
}

function confirmForce(row: Row, version: string): void {
  const dialog = $<HTMLDialogElement>("force-dialog");
  $("force-text").textContent =
    `This turns on ${row.name} for Wonderdraft ${version}, which it hasn't declared support for. ` +
    "It may break or misbehave. It turns itself off at the next Wonderdraft update.";
  const yes = $<HTMLButtonElement>("force-yes");
  const no = $<HTMLButtonElement>("force-no");
  const close = () => dialog.close();
  yes.onclick = () => {
    close();
    void turnOn("force", { id: row.id });
  };
  no.onclick = close;
  dialog.showModal();
}

function confirmRemove(row: Row): void {
  const dialog = $<HTMLDialogElement>("remove-dialog");
  $("remove-title").textContent = `Remove ${row.name}?`;
  const withData = $<HTMLInputElement>("remove-data");
  withData.checked = false;
  const yes = $<HTMLButtonElement>("remove-yes");
  const close = () => dialog.close();
  yes.onclick = () => {
    close();
    void run("remove_mod", { id: row.id, withData: withData.checked });
  };
  $<HTMLButtonElement>("remove-no").onclick = close;
  dialog.showModal();
}

/** What the loader did with the mod at the last start, in words. */
/** How the mod ran, read with its switch and the last start's time. */
function runText(row: Row, o: Overview): string {
  const when = o.last_run
    ? ` (${new Date(o.last_run.time * 1000).toLocaleString(undefined, { dateStyle: "medium", timeStyle: "short" })})`
    : "";
  const why = row.run_detail ? `: ${row.run_detail}` : "";
  switch (row.run_state) {
    case "loaded":
      return `Loaded at the last start${when}`;
    case "forced":
      return `Loaded at the last start, forced${when}`;
    case "next-start":
      return "Loads the next time Wonderdraft starts";
    case "skipped":
      return `Skipped at the last start${why}`;
    case "failed":
      return `Failed at the last start${why}`;
    case "off-loaded":
      return "Off from the next start (still loaded now)";
    case "off":
      return "Off";
  }
}

/** Repo and Docs buttons for a mod, when it names them. */
function linkButtons(row: Row): HTMLElement | null {
  if (!row.repo && !row.docs) return null;
  const links = el("div", { className: "detail-links" });
  if (row.repo) {
    const repo = row.repo;
    const label = `${row.repo_host ?? "GitHub"} · ${repo}`;
    const b = button(label, () => void invoke("open_repo", { repo }).catch((e) => say(String(e), "error")), "quiet");
    b.title = `Opens github.com/${repo} in your browser`;
    links.append(b);
  }
  if (row.docs) {
    const url = row.docs;
    const b = button("Docs", () => void invoke("open_docs", { url }).catch((e) => say(String(e), "error")), "quiet");
    b.title = `Opens ${hostOf(url)} in your browser`;
    links.append(b);
  }
  return links;
}

let lastOverview: Overview | null = null;
let selectedId: string | null = null;
let searchText = "";
/** Offers from the last `check_updates`, by mod id. */
let updates = new Map<string, UpdateInfo>();

function statusChip(row: Row): HTMLElement {
  return el("span", { className: `chip status ${row.status}`, textContent: row.status_text });
}

/** The offer for this row, if it still matches the installed version. */
function updateFor(row: Row): UpdateInfo | null {
  const offer = updates.get(row.id);
  return offer && offer.installed === row.version ? offer : null;
}

function drawRows(o: Overview): void {
  const list = $("rows");
  list.replaceChildren();
  const needle = searchText.trim().toLowerCase();
  const shown = o.rows.filter((r) => r.name.toLowerCase().includes(needle));
  if (!o.rows.some((r) => r.id === selectedId)) selectedId = null;
  if (!shown.some((r) => r.id === selectedId)) selectedId = shown[0]?.id ?? null;

  for (const row of shown) {
    const toggle = el("input", {
      type: "checkbox",
      checked: row.enabled,
      disabled: row.status === "broken" && !row.enabled,
      title: row.enabled ? "On: click to switch it off" : "Off: click to switch it on",
    });
    toggle.setAttribute("aria-label", `${row.name} on`);
    toggle.addEventListener("click", (event) => event.stopPropagation());
    // A blocked row's toggle stays clickable so the backend's refusal, with
    // the reason, is shown.
    toggle.addEventListener("change", () =>
      toggle.checked ? void turnOn("set_enabled", { id: row.id, on: true }) : void run("set_enabled", { id: row.id, on: false }),
    );

    const meta = el("div", { className: "row-meta" }, el("span", { className: "mono muted", textContent: row.version ?? "–" }));
    const offer = updateFor(row);
    if (offer) meta.append(el("span", { className: "chip status update", textContent: updateText(offer.kind) }));

    const item = el(
      "div",
      { className: `mod-row${row.enabled ? "" : " is-off"}${row.id === selectedId ? " selected" : ""}`, tabIndex: 0 },
      modIcon(row, "small"),
      el(
        "div",
        { className: "mod-main" },
        el("div", { className: "name", textContent: row.name }),
        meta,
      ),
      statusChip(row),
      el("span", { className: "toggle" }, toggle),
    );
    const select = () => {
      selectedId = row.id;
      drawRows(o);
    };
    item.addEventListener("click", select);
    item.addEventListener("keydown", (event) => {
      if (event.target === item && (event.key === "Enter" || event.key === " ")) {
        event.preventDefault();
        select();
      }
    });
    list.append(item);
  }
  const installed = o.rows.length;
  $("mod-count").textContent = `${installed} installed · ${o.rows.filter((r) => r.enabled).length} enabled`;
  $("rows-hint").textContent =
    o.rows.length === 0
      ? `No mods yet. Put each mod in its own folder in ${o.state_dir}${SEP}mods.`
      : shown.length === 0
        ? "No mod matches the search."
        : "";
  drawDetails(o, o.rows.find((r) => r.id === selectedId) ?? null);
}

function detailLine(label: string, value: string): HTMLElement {
  return el(
    "div",
    { className: "detail-line" },
    el("span", { className: "mono muted", textContent: label }),
    el("span", { className: "mono", textContent: value }),
  );
}

function drawDetails(o: Overview, row: Row | null): void {
  const pane = $("details");
  pane.replaceChildren();
  if (!row) {
    pane.append(el("p", { className: "muted", textContent: "Select a mod to see its details." }));
    return;
  }
  pane.append(
    el("div", { className: "detail-title" }, modIcon(row, "large"), el("h3", { textContent: row.name })),
    statusChip(row),
    detailLine("Version", row.version ?? "–"),
    detailLine("Supports", row.supports.join(", ") || "–"),
    detailLine("In Wonderdraft", runText(row, o)),
    detailLine("Installed from", row.installed_from),
  );
  if (row.icon_problem) pane.append(detailLine("Icon", `${row.icon_problem} (the mod runs without one)`));
  const links = linkButtons(row);
  if (links) pane.append(links);
  if (row.blocked) {
    pane.append(
      el("div", { className: "message error", textContent: `Removed from the community list: ${row.blocked}` }),
    );
  }
  if (row.problem) pane.append(el("div", { className: "message error", textContent: row.problem }));
  const offer = updateFor(row);
  if (offer) {
    pane.append(
      el("span", { className: "chip status update", textContent: updateText(offer.kind, offer.available) }),
      button("Update", () => updateMod(row)),
    );
  }
  if (row.has_companion) {
    const id = row.id;
    pane.append(
      button("Program folder", () => void invoke("open_companion_folder", { id }).catch((e) => say(String(e), "error")), "quiet"),
    );
  }
  if (row.can_force && o.version) {
    const version = o.version;
    pane.append(button("Force", () => confirmForce(row, version), "warn"));
  }
  if (row.forced_for) {
    pane.append(button("Unforce", () => run("unforce", { id: row.id })));
  }
  pane.append(el("div", { className: "detail-remove" }, button("Remove…", () => confirmRemove(row), "quiet")));
}

function loaderUpdateText(o: Overview): string {
  const had = o.installed_loader_version;
  const has = o.loader_version;
  if (!o.loader_older) {
    return `a newer Cartouche's loader is installed${had ? ` (${had})` : ""}. Update Loader puts this version's back.`;
  }
  if (had && has && had !== has) return `update ready (${had} → ${has}). It installs itself once Wonderdraft is closed.`;
  return "update ready. It installs itself once Wonderdraft is closed.";
}

const SET_UP =
  "Cartouche is set up. Pick a mod below, or use Install Mod… on the Mods page for a ZIP. Mods start the next time Wonderdraft starts.";
/** "Skip for now": setup stays hidden until the manager restarts. */
let setupSkipped = false;
let setupShown = false;
/** Setup just finished: run() says SET_UP instead of its usual line. */
let justSetUp = false;

/** The first-run setup screen: it replaces the workspace until the folder is chosen and the loader installed. */
function drawSetup(o: Overview): void {
  const on = showSetup(o, setupSkipped);
  $("setup").hidden = !on;
  document.querySelector<HTMLElement>(".workspace")!.hidden = on;
  // The message box goes with whichever is showing, so refusals are seen.
  const home = on ? $("setup-body") : document.querySelector("main")!;
  if ($("message").parentElement !== home) home.prepend($("message"));
  if (setupShown && !on && !setupSkipped) {
    showView("browse");
    // Inside run(), its own message line follows; say it there instead.
    if (busy) justSetUp = true;
    else say(SET_UP, "notice");
  }
  setupShown = on;
  if (!on) return;

  const step = setupStep(o);
  const folder = $("setup-folder-line");
  folder.replaceChildren();
  if (o.install_dir) {
    folder.append(
      el("span", { className: "ok", textContent: "✓" }),
      el("span", { className: "path", textContent: o.install_dir }),
      button("Change", chooseFolder, "quiet"),
    );
  } else if (o.default_install_dir) {
    const dir = o.default_install_dir;
    folder.append(
      el("span", { textContent: "Found:" }),
      el("span", { className: "path", textContent: dir }),
      button(MAC ? "Use this app" : "Use this folder", () => run("set_install_dir", { path: dir }), "primary"),
      button("Choose another…", chooseFolder, "quiet"),
    );
  } else {
    folder.append(
      el("span", {
        className: "muted",
        textContent: MAC
          ? "Choose Wonderdraft.app."
          : `Choose the folder that has ${WINDOWS ? "Wonderdraft.exe" : "Wonderdraft.x86_64"}.`,
      }),
      button("Choose folder…", chooseFolder, "primary"),
    );
  }

  $("setup-loader").classList.toggle("waiting", step === "folder");
  const loader = $("setup-loader-line");
  loader.replaceChildren();
  if (step === "folder") {
    loader.append(el("span", { className: "muted", textContent: MAC ? "Choose Wonderdraft first." : "Choose the folder first." }));
  } else if (o.loader.kind === "absent") {
    loader.append(button("Install loader", () => run("install"), "primary"));
  }
  if (step !== "folder" && o.refusal) loader.append(el("div", { className: "refusal", textContent: o.refusal }));
}

function drawChip(o: Overview): void {
  const chip = $("loader-chip");
  let text: string;
  let kind: string;
  if (!o.install_dir) {
    text = `${PLACE} not chosen`;
    kind = "unknown";
  } else if (o.loader.kind === "ours" && !o.loader_current) {
    text = "Loader update available";
    kind = "update";
  } else if (o.loader.kind === "ours") {
    text = "Loader installed";
    kind = "planned";
  } else if (o.loader.kind === "absent") {
    text = "Loader not installed";
    kind = "unsupported";
  } else {
    text = "Another loader is present";
    kind = "broken";
  }
  chip.className = `chip status ${kind}`;
  chip.textContent = text;
}

function drawLastRun(o: Overview): void {
  const p = $("last-run");
  p.textContent = o.last_run
    ? `Last start: ${new Date(o.last_run.time * 1000).toLocaleString(undefined, { dateStyle: "short", timeStyle: "short" })}`
    : "Last start: none";
}

let runningTimer: number | undefined;

/** Cartouche is how Wonderdraft starts with mods: one button, on every view. */
function drawStart(o: Overview): void {
  const start = $<HTMLButtonElement>("start-wonderdraft");
  const hint = $("start-hint");
  start.hidden = !o.install_dir;
  start.disabled = o.running || !o.can_start;
  if (!o.install_dir) {
    hint.textContent = "";
  } else if (o.running) {
    hint.textContent = "Wonderdraft is running";
  } else if (!o.can_start) {
    hint.textContent = "Wonderdraft's executable was not found";
  } else if (o.loader.kind !== "ours") {
    hint.textContent = "Install the loader to start with mods";
  } else {
    hint.textContent = "";
  }
  // While Wonderdraft runs, look again now and then, so the button comes back
  // when it quits even if this window never gets the focus.
  window.clearTimeout(runningTimer);
  if (o.running || startSaid !== null) runningTimer = window.setTimeout(refresh, START_WAIT_MS);
  start.title = o.start_needed
    ? "On macOS, mods load only when Wonderdraft is started from Cartouche."
    : "Starts Wonderdraft with your mods.";
}

function draw(o: Overview): void {
  lastOverview = o;
  if (startSaid !== null && startNoticeDone(o.running, o.loader.kind === "ours", Date.now() - startSaid)) say(null);
  currentVersion = o.version;
  drawSetup(o);
  drawChip(o);
  drawStart(o);
  drawDir(o);
  drawLoader(o);
  drawVersion(o);
  drawRows(o);
  drawLastRun(o);
  $("about-version").textContent =
    `Version ${pkg.version}` + (o.version ? ` · Wonderdraft ${o.version}` : "");
}

/** Asks every recorded source for its latest version. On start it stays
 * quiet; on demand it says what it found. */
async function checkUpdates(manual = false): Promise<void> {
  const check = $<HTMLButtonElement>("check-updates");
  check.disabled = true;
  try {
    const offers = await invoke<UpdateInfo[]>("check_updates");
    updates = new Map(offers.map((u) => [u.id, u]));
    if (lastOverview) drawRows(lastOverview);
    if (manual) {
      say(
        offers.length === 0
          ? "No updates found."
          : offers.length === 1
            ? "1 mod has an update available."
            : `${offers.length} mods have updates available.`,
        "notice",
      );
    }
  } catch (e) {
    if (manual) say(String(e), "error");
  } finally {
    check.disabled = false;
  }
}

type AppUpdate = { current: string; available: string | null; can_update_now: boolean };

/** Asks whether a newer Cartouche is released. On start it stays quiet unless
 * it finds one; on demand it says what it found. The notice offers Update now
 * (downloads the release, checks it, swaps the files and restarts) and the
 * release page. */
async function checkAppUpdate(manual = false): Promise<void> {
  const check = $<HTMLButtonElement>("check-app-update");
  const status = $("app-update-status");
  check.disabled = true;
  try {
    const found = await invoke<AppUpdate>("check_app_update");
    const notice = $("app-update");
    // Hidden by the user: stays hidden until restart, unless asked again.
    notice.hidden = !found.available || (notice.dataset.dismissed === "1" && !manual);
    if (found.available) {
      const version = found.available;
      $("app-update-text").textContent = `Cartouche ${version} is out.`;
      $<HTMLButtonElement>("app-update-now").onclick = () => confirmAppUpdate(version);
      // Update now needs an installed Cartouche: the folder on Windows,
      // Cartouche.app on macOS, the .deb on Linux. Otherwise only the
      // release page is offered.
      $("app-update-now").hidden = !found.can_update_now;
      $<HTMLButtonElement>("app-update-page").onclick = () =>
        void invoke("open_release", { version }).catch((e) => say(String(e), "error"));
      status.textContent = `Cartouche ${version} is available (you have ${found.current}).`;
    } else {
      status.textContent = `You have the latest version (${found.current}).`;
    }
    if (manual) say(status.textContent, "notice");
  } catch (e) {
    status.textContent = "Could not check for updates.";
    if (manual) say(`Could not check for updates: ${String(e)}`, "error");
  } finally {
    check.disabled = false;
  }
}

/** What the system may ask during Update now. */
const UPDATE_ASKS: Record<typeof PLATFORM, string> = {
  windows: "Windows may ask for administrator rights.",
  mac: "Cartouche.app is replaced in its folder.",
  linux: "Linux asks for your password to install the package.",
};

function confirmAppUpdate(version: string): void {
  const dialog = $<HTMLDialogElement>("update-dialog");
  $("update-text").textContent =
    `Update Cartouche to ${version}? It downloads the release, checks it and restarts Cartouche. ` +
    UPDATE_ASKS[PLATFORM];
  const close = () => dialog.close();
  $<HTMLButtonElement>("update-yes").onclick = () => {
    close();
    void updateApp(version);
  };
  $<HTMLButtonElement>("update-no").onclick = close;
  dialog.showModal();
}

/** Downloads and checks the release, then applies it. The window is busy for
 * the whole flow, so no other change runs meanwhile. On success the app
 * restarts itself, so it stays busy; on failure the buttons come back. */
async function updateApp(version: string): Promise<void> {
  if (busy) return;
  busy = true;
  document.body.classList.add("busy");
  const now = $<HTMLButtonElement>("app-update-now");
  const page = $<HTMLButtonElement>("app-update-page");
  now.disabled = true;
  page.disabled = true;
  try {
    say(`Downloading and checking Cartouche ${version}…`, "notice");
    await invoke<string>("download_app_update", { version });
    // The window exits when this resolves, so say it before.
    say("Installing and restarting Cartouche…", "notice");
    await invoke("apply_app_update");
  } catch (e) {
    say(String(e), "error");
    now.disabled = false;
    page.disabled = false;
    busy = false;
    document.body.classList.remove("busy");
  }
}

function dialogOpen(): boolean {
  return [
    modDialog,
    noticeDialog,
    turnOnDialog,
    $<HTMLDialogElement>("force-dialog"),
    $<HTMLDialogElement>("terms-dialog"),
    $<HTMLDialogElement>("remove-dialog"),
    $<HTMLDialogElement>("update-dialog"),
  ].some(
    (d) => d.open,
  );
}

/** Redraws from a fresh overview, unless a command or dialog is in the way. */
async function refreshOverview(): Promise<void> {
  if (busy || dialogOpen()) return;
  try {
    const o = await invoke<Overview>("overview");
    if (busy) return;
    draw(o);
    if (o.notice) say(o.notice, "notice");
  } catch (e) {
    say(String(e), "error");
  }
}

const browse = bindBrowse(
  {
    install: installListed,
    installedTag: (id) => {
      const row = lastOverview?.rows.find((r) => r.id === id);
      return row ? installedTag(row.enabled) : null;
    },
    afterBrowse: refreshOverview,
    say,
  },
  () => void showTerms(),
);

$("check-updates").addEventListener("click", () => void checkUpdates(true));
$("check-app-update").addEventListener("click", () => void checkAppUpdate(true));
$("app-update-hide").addEventListener("click", () => {
  const notice = $("app-update");
  notice.dataset.dismissed = "1";
  notice.hidden = true;
});
$("app-version").textContent = `Cartouche v${pkg.version}`;
// On macOS mods load only when Cartouche starts Wonderdraft; elsewhere
// override.cfg loads them however Wonderdraft starts.
$("install-subtitle").textContent = MAC ? "Wonderdraft app and loader" : "Install folder and loader";
if (!WINDOWS && !MAC) {
  $("setup-loader-hint").textContent =
    "Adds one file, override.cfg, beside Wonderdraft; it changes no program file. Close Wonderdraft first.";
}
if (MAC) {
  $("setup-folder-name").textContent = "Wonderdraft app";
  $("setup-loader-hint").textContent =
    "Writes override.cfg into Cartouche's own folder; nothing inside Wonderdraft.app changes. " +
    "Mods then load when you start Wonderdraft from Cartouche.";
}
$("about-start").textContent = MAC
  ? "On macOS, start Wonderdraft from Cartouche to play with your mods: opening it from the Dock or Finder starts it without mods."
  : "Start Wonderdraft from Cartouche or as usual: your mods load either way.";
$<HTMLInputElement>("mod-search").addEventListener("input", (event) => {
  searchText = (event.target as HTMLInputElement).value;
  if (lastOverview) drawRows(lastOverview);
});
const showDeveloper = bindDeveloperView();
// Client-side only: Mods, Wonderdraft and About are views of the same overview;
// Browse and Developer load their own data when shown.
function showView(view: string): void {
  for (const nav of document.querySelectorAll<HTMLButtonElement>(".nav-item[data-view]")) {
    const on = nav.dataset.view === view;
    nav.classList.toggle("selected", on);
    if (on) nav.setAttribute("aria-current", "page");
    else nav.removeAttribute("aria-current");
    $(`view-${nav.dataset.view}`).hidden = !on;
  }
  if (view === "browse") void browse.load();
  if (view === "developer") showDeveloper();
}
document.querySelectorAll<HTMLButtonElement>(".nav-item[data-view]").forEach((nav) =>
  nav.addEventListener("click", () => showView(nav.dataset.view ?? "mods")),
);
$("setup-skip").addEventListener("click", () => {
  setupSkipped = true;
  if (lastOverview) drawSetup(lastOverview);
});
// Links go through one Rust command with a fixed allowlist of keys.
document.querySelectorAll<HTMLButtonElement>("button[data-link]").forEach((link) =>
  link.addEventListener("click", () =>
    invoke("open_link", { key: link.dataset.link }).catch((e) => say(String(e), "error")),
  ),
);
$("open-log").addEventListener("click", () => run("open_log"));
$("open-mods").addEventListener("click", () => run("open_mods_folder"));
// Pick up a new last_run.json when the owner comes back to the window.
// Redraws only: a message on screen stays until the next action.
/** Redraws from a fresh overview, unless something is in progress. While
 * Wonderdraft runs, it looks again every 5 s so the Start button comes back. */
async function refresh(): Promise<void> {
  if (busy || dialogOpen()) {
    window.clearTimeout(runningTimer);
    if (lastOverview?.running || startSaid !== null) runningTimer = window.setTimeout(refresh, START_WAIT_MS);
    return;
  }
  try {
    const o = await invoke<Overview>("overview");
    draw(o);
    // Overview may have news (the loader refreshed after Wonderdraft quit);
    // the same notice again is not repeated.
    if (o.notice && o.notice !== lastRefreshNotice) say(o.notice, "notice");
    lastRefreshNotice = o.notice ?? null;
  } catch (e) {
    say(String(e), "error");
    // Keep looking while Wonderdraft runs: draw, which re-arms, did not run.
    window.clearTimeout(runningTimer);
    if (lastOverview?.running) runningTimer = window.setTimeout(refresh, 5000);
  }
}
let lastRefreshNotice: string | null = null;
window.addEventListener("focus", () => void refresh());

/** The list refresh at start can finish after the first draw and block (or
 * unblock) a mod: wait for it, then redraw once nothing is in the way. */
async function redrawAfterStartList(): Promise<void> {
  await invoke("wait_start_list").catch(() => {});
  while (busy || dialogOpen()) await new Promise((resolve) => window.setTimeout(resolve, 500));
  await refreshOverview();
}

void run("overview").then(async () => {
  void redrawAfterStartList();
  void checkAppUpdate();
  await checkUpdates();
  await refreshOverview();
});
