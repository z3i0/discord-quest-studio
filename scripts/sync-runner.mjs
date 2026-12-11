#!/usr/bin/env node
import { spawnSync } from "node:child_process";
import { copyFileSync, mkdirSync } from "node:fs";
import { dirname, resolve } from "node:path";

const platformConfig = {
  win32: {
    dir: "src-win",
    source: "src-win/target/release/src-win.exe",
    dest: "src-tauri/resources/src-win.exe",
  },
  darwin: {
    dir: "src-darwin",
    source: "src-darwin/target/release/src-darwin",
    dest: "src-tauri/resources/src-darwin",
  },
  linux: {
    dir: "src-linux",
    source: "src-linux/target/release/src-linux",
    dest: "src-tauri/resources/src-linux",
  },
};

const target = platformConfig[process.platform];

if (!target) {
  console.error(`Unsupported platform for runner sync: ${process.platform}`);
  process.exit(1);
}

const buildResult = spawnSync("cargo", ["build", "--release"], {
  cwd: resolve(target.dir),
  stdio: "inherit",
  shell: false,
});

if (buildResult.status !== 0) {
  process.exit(buildResult.status ?? 1);
}

const sourcePath = resolve(target.source);
const destPath = resolve(target.dest);
mkdirSync(dirname(destPath), { recursive: true });
copyFileSync(sourcePath, destPath);
console.log(`Synced runner: ${target.source} -> ${target.dest}`);
