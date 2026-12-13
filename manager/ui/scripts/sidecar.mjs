// Builds the release `cartouche` helper for the target Tauri is building
// (TAURI_ENV_TARGET_TRIPLE, else the host) and copies it to where Tauri's
// externalBin expects the sidecar (`binaries/cartouche-<target triple>[.exe]`).
// Tauri then places it beside the manager as `cartouche[.exe]`: beside
// `cartouche-manager.exe` on Windows, where `elevate.rs` looks for it, and in
// `Cartouche.app/Contents/MacOS` on macOS, where the loader's Restart looks for
// it. For `universal-apple-darwin` it builds both Mac architectures and joins
// them with `lipo`, so one Cartouche.app runs on Intel and Apple Silicon.
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const repo = join(here, "..", "..", "..");
const out = join(repo, "manager", "src-tauri", "binaries");
const run = (cmd, args) => execFileSync(cmd, args, { cwd: repo, stdio: "inherit" });

const hostLine = /^host: (\S+)$/m.exec(execFileSync("rustc", ["-vV"], { encoding: "utf8" }));
if (!hostLine) throw new Error("rustc -vV named no host target");
const host = hostLine[1];
const triple = process.env.TAURI_ENV_TARGET_TRIPLE || host;
const suffix = triple.includes("windows") ? ".exe" : "";
const target = join(out, `cartouche-${triple}${suffix}`);
mkdirSync(out, { recursive: true });

/** Builds the helper for `t` and returns its path. */
function build(t) {
  if (t === host) {
    run("cargo", ["build", "--locked", "--release", "-p", "cartouche-cli"]);
    return join(repo, "target", "release", `cartouche${suffix}`);
  }
  run("cargo", ["build", "--locked", "--release", "-p", "cartouche-cli", "--target", t]);
  return join(repo, "target", t, "release", `cartouche${suffix}`);
}

if (triple === "universal-apple-darwin") {
  // Tauri builds the manager once per architecture and checks each one's
  // sidecar too, so write those beside the joined one.
  const arches = ["aarch64-apple-darwin", "x86_64-apple-darwin"];
  const parts = arches.map(build);
  arches.forEach((t, i) => copyFileSync(parts[i], join(out, `cartouche-${t}`)));
  run("lipo", ["-create", "-output", target, ...parts]);
} else {
  copyFileSync(build(triple), target);
}
console.log(`sidecar: ${target}`);
