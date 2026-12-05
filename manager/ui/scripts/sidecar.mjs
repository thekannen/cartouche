// Copies the release `cartouche.exe` to where Tauri's externalBin expects the
// sidecar (`binaries/cartouche-<target triple>.exe`); Tauri then places it beside
// the manager exe as `cartouche.exe`, where `elevate.rs` looks for it.
import { copyFileSync, mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const repo = join(here, "..", "..", "..");
const out = join(repo, "manager", "src-tauri", "binaries");
mkdirSync(out, { recursive: true });
copyFileSync(join(repo, "target", "release", "cartouche.exe"), join(out, "cartouche-x86_64-pc-windows-msvc.exe"));
console.log(`sidecar: ${join(out, "cartouche-x86_64-pc-windows-msvc.exe")}`);
