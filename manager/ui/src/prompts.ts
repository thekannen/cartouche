// What the window asks and says after a mod is installed or Wonderdraft is
// started. No imports: tests/prompts.test.ts runs it under plain Node.

export interface InstalledRow {
  enabled: boolean;
  status: string;
  blocked: string | null;
  /** Switching it on shows the first-use notice first. */
  asks_notice: boolean;
}

/** What to ask once a mod is installed. Mods install switched off, which is
 * easy to miss, so a new one is asked about. An update keeps its switch. The
 * first-use notice has its own "Turn it on", so it is never a second dialog. */
export function askAfterInstall(row: InstalledRow | undefined, replacing: boolean): "nothing" | "turn-on" | "notice" {
  if (!row || replacing || row.enabled || row.blocked || row.status === "broken") return "nothing";
  return row.asks_notice ? "notice" : "turn-on";
}

export function installedOff(name: string): string {
  return `${name} is installed, but off.`;
}

/** Said when the mod was left off. */
export function leftOff(name: string): string {
  return `${installedOff(name)} Switch it on in the mod list.`;
}

/** The first words after an update that also installed a program. */
export function afterUpdate(name: string, enabled: boolean): string {
  return enabled ? "Changes apply the next time Wonderdraft starts." : `${name} is updated, but off.`;
}

/** Browse's tag for a mod that is already installed. */
export function installedTag(enabled: boolean | undefined): string {
  return enabled === false ? "Installed, off" : "Installed";
}

/** How long Wonderdraft gets to show up after Start. */
export const START_WAIT_MS = 5000;

/** Whether "Starting Wonderdraft…" has served its purpose: Wonderdraft runs,
 * or it had time to and doesn't. Without the loader the message also warns
 * that no mods load, so that one stays until Wonderdraft quits. */
export function startNoticeDone(running: boolean, withLoader: boolean, elapsedMs: number): boolean {
  return running ? withLoader : elapsedMs >= START_WAIT_MS;
}
