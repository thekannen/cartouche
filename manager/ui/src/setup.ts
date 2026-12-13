// When the first-run setup screen shows, and which step it is on. No imports:
// tests/setup.test.ts runs it under plain Node.

export interface SetupInput {
  install_dir: string | null;
  loader: { kind: "absent" | "ours" | "foreign" };
}

export type SetupStep = "folder" | "loader" | "done";

/** No folder: choose one. No loader of ours (absent, or another tool's
 * override.cfg): install it. Any loader of ours, even an older one, is done:
 * the Wonderdraft page's Update Loader covers that. */
export function setupStep(o: SetupInput): SetupStep {
  if (!o.install_dir) return "folder";
  return o.loader.kind === "ours" ? "done" : "loader";
}

/** Setup replaces the workspace until it is done, unless skipped this session. */
export function showSetup(o: SetupInput, skipped: boolean): boolean {
  return !skipped && setupStep(o) !== "done";
}

export type Platform = "windows" | "mac" | "linux";

/** The platform from the web view's user agent. Anything not Windows or
 * macOS is Linux, the only other one Cartouche runs on. */
export function platformOf(userAgent: string): Platform {
  if (/Mac/.test(userAgent)) return "mac";
  if (/Windows/.test(userAgent)) return "windows";
  return "linux";
}
