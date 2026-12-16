#!/usr/bin/env node
import { spawnSync } from 'node:child_process';
import {
  chmodSync,
  closeSync,
  mkdtempSync,
  openSync,
  readdirSync,
  readSync,
  rmSync,
  writeFileSync,
  readFileSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

function run(cmd, args, options = {}) {
  const result = spawnSync(cmd, args, {
    stdio: 'inherit',
    shell: process.platform === 'win32',
    ...options,
  });
  if (result.error) {
    console.error(`Failed to execute ${cmd}:`, result.error);
    process.exit(1);
  }
  if (result.status !== 0) {
    process.exit(result.status ?? 1);
  }
}

function capture(cmd, args, options = {}) {
  const result = spawnSync(cmd, args, {
    encoding: 'utf8',
    shell: false,
    ...options,
  });
  if (result.error || result.status !== 0) {
    console.error(`Failed to execute ${cmd} ${args.join(' ')}`);
    if (result.stderr) console.error(result.stderr);
    process.exit(result.status ?? 1);
  }
  return result.stdout.trim();
}

function fixLinuxAppImage(appImagePath) {
  console.log(`\n[fix-appimage] Patching ${appImagePath}...`);

  const envWithExtract = {
    ...process.env,
    APPIMAGE_EXTRACT_AND_RUN: '1',
  };

  // Preserve the embedded FUSE3 type2-runtime header from the AppImage
  const offsetRaw = capture(appImagePath, ['--appimage-offset'], {
    env: envWithExtract,
  });
  const offset = Number.parseInt(offsetRaw, 10);
  if (!Number.isFinite(offset) || offset <= 0) {
    console.error(`[fix-appimage] Invalid AppImage offset: ${offsetRaw}`);
    process.exit(1);
  }

  const workDir = mkdtempSync(join(tmpdir(), 'dqs-appimage-fix-'));
  try {
    // Read the embedded runtime header (first `offset` bytes)
    const runtimeBuf = Buffer.allocUnsafe(offset);
    const fd = openSync(appImagePath, 'r');
    try {
      let bytesRead = 0;
      while (bytesRead < offset) {
        const n = readSync(fd, runtimeBuf, bytesRead, offset - bytesRead, bytesRead);
        if (n <= 0) break;
        bytesRead += n;
      }
      if (bytesRead !== offset) {
        throw new Error(`Expected ${offset} runtime bytes, read ${bytesRead}`);
      }
    } finally {
      closeSync(fd);
    }

    // Extract squashfs-root
    run(appImagePath, ['--appimage-extract'], {
      cwd: workDir,
      env: envWithExtract,
    });

    // Remove bundled libwayland-* libraries that conflict with modern host Mesa/EGL
    // (fixes "Could not create default EGL display: EGL_BAD_PARAMETER. Aborting...")
    const usrLibDir = join(workDir, 'squashfs-root', 'usr', 'lib');
    let removedCount = 0;
    for (const entry of readdirSync(usrLibDir)) {
      if (entry.startsWith('libwayland-') && entry.includes('.so')) {
        rmSync(join(usrLibDir, entry), { force: true });
        console.log(`[fix-appimage] Removed conflicting bundled library: ${entry}`);
        removedCount += 1;
      }
    }

    if (removedCount === 0) {
      console.log('[fix-appimage] No bundled libwayland-* libraries found; skipping repack.');
      return;
    }

    // Repack squashfs and concatenate with the preserved type2-runtime
    const squashfsPath = join(workDir, 'app.squashfs');
    run('mksquashfs', ['squashfs-root', squashfsPath, '-root-owned', '-noappend', '-comp', 'gzip'], {
      cwd: workDir,
    });

    const squashfsBuf = readFileSync(squashfsPath);
    writeFileSync(appImagePath, Buffer.concat([runtimeBuf, squashfsBuf]));
    chmodSync(appImagePath, 0o755);
    console.log(`[fix-appimage] Repacked portable AppImage: ${appImagePath}`);

    // Re-sign the repacked AppImage so Tauri updater (.sig + latest.json) stays valid
    if (process.env.TAURI_SIGNING_PRIVATE_KEY) {
      console.log(`[fix-appimage] Re-signing ${appImagePath}...`);
      const signEnv = {
        ...process.env,
        TAURI_PRIVATE_KEY: process.env.TAURI_SIGNING_PRIVATE_KEY,
        ...(process.env.TAURI_SIGNING_PRIVATE_KEY_PASSWORD
          ? { TAURI_PRIVATE_KEY_PASSWORD: process.env.TAURI_SIGNING_PRIVATE_KEY_PASSWORD }
          : {}),
      };
      run('pnpm', ['tauri', 'signer', 'sign', appImagePath], { env: signEnv });
    }
  } finally {
    rmSync(workDir, { recursive: true, force: true });
  }
}

function main() {
  const args = process.argv.slice(2);

  // Support standalone testing mode: node scripts/tauri-build.mjs --fix-only <path-to-AppImage>
  if (args[0] === '--fix-only' && args[1]) {
    fixLinuxAppImage(resolve(args[1]));
    return;
  }

  run('pnpm', ['tauri', ...args]);

  if (process.platform === 'linux' && args.includes('build')) {
    const appImageDir = resolve('src-tauri/target/release/bundle/appimage');
    try {
      const files = readdirSync(appImageDir).filter((f) => f.endsWith('.AppImage'));
      for (const file of files) {
        fixLinuxAppImage(join(appImageDir, file));
      }
    } catch {
      // No AppImage bundle directory produced (e.g., --bundles deb)
    }
  }
}

main();
