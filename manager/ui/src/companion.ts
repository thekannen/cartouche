// What the install dialog says about a mod's companion program, and what the
// owner is told afterwards. Pure, so `node --test` can check the wording.

export type OfferState = "offer" | "changed" | "waiting" | "blocked" | "other_platform" | "declined" | "current";

/** `Preview.companion`, as the backend serialises it. */
export interface CompanionOffer {
  repo: string;
  version: string;
  sha256: string;
  state: OfferState;
}

/** What became of a companion the owner chose to install. */
export interface CompanionResult {
  installed: boolean;
  folder: string | null;
  problem: string | null;
}

export const COMPANION_CHECKBOX = "Also install the program";

const CHANGED = "The program has changed since you last chose.";

function ask(repo: string): string {
  return (
    `This mod comes with a separate program from ${repo}. Cartouche checked that it is the file the list ` +
    "approved; that does not make it safe. It runs with your permissions whenever it is started. " +
    "Cartouche never starts it."
  );
}

export function companionSection(offer: CompanionOffer | null): {
  lines: string[];
  checkbox: { checked: boolean } | null;
} {
  if (!offer) return { lines: [], checkbox: null };
  switch (offer.state) {
    case "offer":
      return { lines: [ask(offer.repo)], checkbox: { checked: true } };
    case "changed":
      return { lines: [CHANGED, ask(offer.repo)], checkbox: { checked: true } };
    case "declined":
      // Ticking it installs the program, so the question is shown again.
      return { lines: ["You declined its program.", ask(offer.repo)], checkbox: { checked: false } };
    case "waiting":
      return {
        lines: [
          "Its program is waiting for the list's check. Cartouche will offer it once the check has passed.",
        ],
        checkbox: null,
      };
    case "blocked":
      return { lines: ["Its program is blocked by the list."], checkbox: null };
    case "other_platform":
      return { lines: ["Its program is not made for this computer."], checkbox: null };
    case "current":
      return { lines: [], checkbox: null };
  }
}

/** What an update row says: "program" is the same version with a program
 * waiting to be asked about, so it shows no version. */
export function updateText(kind: "newer" | "different" | "program", available?: string): string {
  if (kind === "program") return "Program available";
  const text = kind === "newer" ? "Update available" : "Different version available";
  return available ? `${text}: ${available}` : text;
}

/** The line to show after an install that carried a companion, if any. */
export function companionOutcome(result: CompanionResult | null | undefined): { text: string; error: boolean } | null {
  if (!result) return null;
  // Placed but not recorded: the problem already says so.
  if (result.problem && result.installed) return { text: result.problem, error: true };
  if (result.problem) {
    return { text: `The mod is installed, but its program is not: ${result.problem}`, error: true };
  }
  if (result.installed) return { text: "Its program is installed. Cartouche never starts it.", error: false };
  return null;
}
