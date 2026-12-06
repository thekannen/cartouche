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
