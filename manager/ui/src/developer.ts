import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";

interface Options {
  project: string | null;
  map: string | null;
  include_other_mods: boolean;
}

interface DeveloperOverview {
  preferences: Options;
  report: string;
  has_logs: boolean;
}

const $ = <T extends HTMLElement>(id: string): T => {
  const element = document.getElementById(id);
  if (!element) throw new Error(`Missing #${id}`);
  return element as T;
};

/** Binds the Developer view; returns the function that reloads it (called
 * when the view is shown). */
export function bindDeveloperView(): () => void {
  const view = $("view-developer");
  const controls = Array.from(view.querySelectorAll("button:not([data-link]), input")) as (
    | HTMLButtonElement
    | HTMLInputElement
  )[];
  const report = $("developer-report");
  const message = $("developer-message");
  const include = $<HTMLInputElement>("developer-include");
  let current: DeveloperOverview | null = null;
  let busy = false;

  function draw(): void {
    const preferences = current?.preferences;
    $("developer-project-path").textContent = preferences?.project ?? "No project selected";
    $("developer-map-path").textContent = preferences?.map ?? "Start screen";
    $("developer-clear-map").hidden = !preferences?.map;
    include.checked = preferences?.include_other_mods ?? false;
    report.textContent = current?.report ?? "";
    $<HTMLButtonElement>("developer-run").disabled = busy || !preferences?.project;
    $<HTMLButtonElement>("developer-logs").disabled = busy || !current?.has_logs;
    $<HTMLButtonElement>("developer-copy").disabled = busy || !current?.has_logs;
  }

  async function action(work: () => Promise<void>, done = ""): Promise<void> {
    if (busy) return;
    busy = true;
    for (const control of controls) control.disabled = true;
    message.textContent = "";
    try {
      await work();
      message.textContent = done;
    } catch (error) {
      message.textContent = String(error);
    } finally {
      busy = false;
      for (const control of controls) control.disabled = false;
      draw();
    }
  }

  async function refresh(): Promise<void> {
    current = await invoke<DeveloperOverview>("developer_overview");
  }

  async function save(change: Partial<Options>): Promise<void> {
    const options = {
      project: null, map: null, include_other_mods: false,
      ...current?.preferences, ...change,
    };
    current = await invoke<DeveloperOverview>("set_developer_options", {
      project: options.project,
      map: options.map,
      includeOtherMods: options.include_other_mods,
    });
  }

  $("developer-project").addEventListener("click", () => void action(async () => {
    const picked = await open({ directory: true, multiple: false, title: "Choose a local mod project" });
    if (typeof picked === "string") await save({ project: picked });
  }));
  $("developer-map").addEventListener("click", () => void action(async () => {
    const picked = await open({
      multiple: false, title: "Choose a throwaway Wonderdraft map",
      filters: [{ name: "Wonderdraft map", extensions: ["wonderdraft_map"] }],
    });
    if (typeof picked === "string") await save({ map: picked });
  }));
  $("developer-clear-map").addEventListener("click", () => void action(() => save({ map: null })));
  include.addEventListener("change", () => void action(() => save({ include_other_mods: include.checked })));
  $("developer-run").addEventListener("click", () => void action(async () => {
    current = await invoke<DeveloperOverview>("run_developer");
  }, "Development run launched."));
  $("developer-refresh").addEventListener("click", () => void action(refresh));
  $("developer-logs").addEventListener("click", () => void action(() => invoke("open_developer_logs")));
  $("developer-copy").addEventListener("click", () => void action(async () => {
    report.setAttribute("tabindex", "-1");
    report.focus();
    const selection = window.getSelection();
    const range = document.createRange();
    range.selectNodeContents(report);
    selection?.removeAllRanges();
    selection?.addRange(range);
    if (!document.execCommand("copy")) throw new Error("Select the report and press Ctrl+C to copy.");
    selection?.removeAllRanges();
  }, "Report copied."));
  window.addEventListener("focus", () => {
    if (!view.hidden) void action(refresh);
  });
  return () => void action(refresh);
}
