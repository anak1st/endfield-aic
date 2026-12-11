/**
 * 桌面端构建前置准备脚本（跨 macOS / Windows / Linux 通用）：
 * 1. 构建 `web/dist` 静态前端产物；
 * 2. 构建 `aic-cli` 与 `aic-server` 可执行文件，并按当前宿主 Rust target triple 复制至
 *    `desktop/binaries/aic-cli-<triple>[.exe]` 与 `desktop/binaries/aic-server-<triple>[.exe]`，
 *    供 Tauri `bundle.externalBin` 随安装包一并封装。
 */

import { execSync } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const desktopDir = path.resolve(__dirname, '..');
const repoRoot = path.resolve(desktopDir, '..');
const webDir = path.join(repoRoot, 'web');
const binariesDir = path.join(desktopDir, 'binaries');

const isDebug = process.argv.includes('--debug');
const profile = isDebug ? 'debug' : 'release';

function run(cmd, cwd) {
  console.log(`\n[desktop/prepare] > ${cmd} (${cwd})`);
  execSync(cmd, { cwd, stdio: 'inherit' });
}

function detectHostTriple() {
  const out = execSync('rustc -vV', { encoding: 'utf8' });
  const match = out.match(/^host:\s*(\S+)/m);
  if (!match) {
    throw new Error('无法从 `rustc -vV` 解析当前宿主 target triple');
  }
  return match[1];
}

// 1. 构建前端静态资源（web/dist）
run('pnpm build', webDir);

// 2. 构建 aic-cli 与 aic-server 并放置到 Tauri externalBin 规定路径
const cargoCmd = isDebug
  ? 'cargo build -p aic-cli -p aic-server'
  : 'cargo build --release -p aic-cli -p aic-server';
run(cargoCmd, repoRoot);

const triple = detectHostTriple();
const exeSuffix = process.platform === 'win32' ? '.exe' : '';

fs.mkdirSync(binariesDir, { recursive: true });

// 清理旧版未区分名称的残留二进制 `aic-<triple>[.exe]`
const legacyBin = path.join(binariesDir, `aic-${triple}${exeSuffix}`);
if (fs.existsSync(legacyBin)) {
  fs.rmSync(legacyBin);
}

const exportedBins = [];
for (const binName of ['aic-cli', 'aic-server']) {
  const srcBin = path.join(repoRoot, 'target', profile, `${binName}${exeSuffix}`);
  const dstBin = path.join(binariesDir, `${binName}-${triple}${exeSuffix}`);
  if (!fs.existsSync(srcBin)) {
    throw new Error(`未找到编译产物：${srcBin}`);
  }
  fs.copyFileSync(srcBin, dstBin);
  if (process.platform !== 'win32') {
    fs.chmodSync(dstBin, 0o755);
  }
  exportedBins.push(dstBin);
}

console.log(
  `[desktop/prepare] 已就绪：web/dist 与随附可执行文件 -> ${exportedBins.join(', ')}`,
);
