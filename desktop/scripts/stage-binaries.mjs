/**
 * 桌面端二进制搬运脚本（纯跨平台文件搬运，不触发 cargo / pnpm 编译）。
 *
 * 职责：
 * 1. 自动识别当前宿主 Rust target triple 与平台可执行文件后缀；
 * 2. 将主工作区已编好的 `target/<profile>/aic-cli` 与 `aic-server` 复制到
 *    `desktop/binaries/<name>-<triple>[.exe]`，供 Tauri `bundle.externalBin` 打包；
 * 3. 清理历史上未区分名称的旧文件（如 `aic-<triple>`）。
 *
 * 用法（由根 `justfile` 编排调用）：
 *   node desktop/scripts/stage-binaries.mjs --debug
 *   node desktop/scripts/stage-binaries.mjs --release
 */

import { execSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const desktopDir = path.resolve(__dirname, '..');
const repoRoot = path.resolve(desktopDir, '..');
const binariesDir = path.join(desktopDir, 'binaries');

const isRelease = process.argv.includes('--release');
const profile = isRelease ? 'release' : 'debug';

function detectHostTriple() {
  const out = execSync('rustc -vV', { encoding: 'utf8' });
  const match = out.match(/^host:\s*(\S+)/m);
  if (!match) {
    throw new Error('无法从 `rustc -vV` 解析当前宿主 target triple');
  }
  return match[1];
}

const triple = detectHostTriple();
const exeSuffix = process.platform === 'win32' ? '.exe' : '';

fs.mkdirSync(binariesDir, { recursive: true });

// 清理旧版未区分名称的残留二进制
const legacyBin = path.join(binariesDir, `aic-${triple}${exeSuffix}`);
if (fs.existsSync(legacyBin)) {
  fs.rmSync(legacyBin);
}

const staged = [];
for (const binName of ['aic-cli', 'aic-server']) {
  const srcBin = path.join(repoRoot, 'target', profile, `${binName}${exeSuffix}`);
  const dstBin = path.join(binariesDir, `${binName}-${triple}${exeSuffix}`);
  if (!fs.existsSync(srcBin)) {
    throw new Error(
      `未找到已编译产物：${srcBin}（请先通过 just 编译对应 profile 的 aic-cli 与 aic-server）`,
    );
  }
  fs.copyFileSync(srcBin, dstBin);
  if (process.platform !== 'win32') {
    fs.chmodSync(dstBin, 0o755);
  }
  staged.push(path.relative(repoRoot, dstBin));
}

console.log(`[stage-binaries] 已搬运（${profile}）：${staged.join(', ')}`);
