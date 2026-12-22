/**
 * Playwright E2E 公共夹具：
 *
 * - 为每条测试创建独立的临时 `--data-dir`，启动真实 `aic-server --port 0` 托管 `web/dist`；
 * - 从服务 stdout 解析真实随机监听端口，测试结束通过 `SIGTERM` 优雅回收进程并清理临时目录；
 * - 为每个页面挂载全局异常守卫，零容忍未捕获异常、控制台报错、5xx 响应与画布初始化故障。
 */

import { type ChildProcess, spawn } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { test as base, expect, type Page } from '@playwright/test';

const CURRENT_DIR = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(CURRENT_DIR, '../..');
const WEB_DIST_DIR = path.join(REPO_ROOT, 'web', 'dist');
const BUNDLED_DATA_DIR = path.join(REPO_ROOT, 'data');

/** 单条测试独享的真实后端实例信息。 */
export interface IsolatedServer {
  /** 本次测试绑定的根地址（如 `http://127.0.0.1:54321`）。 */
  baseUrl: string;
  /** 本次测试独享的临时数据目录。 */
  dataDir: string;
}

/** 挂在页面上的运行时异常记录器。 */
export interface PageGuard {
  /** 断言页面未出现任何运行时异常、控制台错误、服务端 5xx 与画布故障。 */
  assertClean: () => Promise<void>;
}

/** 定位已编译的 `aic-server` 可执行文件。 */
function resolveServerBinary(): string {
  if (process.env.AIC_SERVER_BIN) {
    if (!fs.existsSync(process.env.AIC_SERVER_BIN)) {
      throw new Error(
        `环境变量 AIC_SERVER_BIN 指向的文件不存在：${process.env.AIC_SERVER_BIN}`,
      );
    }
    return process.env.AIC_SERVER_BIN;
  }

  const binName =
    process.platform === 'win32' ? 'aic-server.exe' : 'aic-server';
  const candidates = [
    path.join(REPO_ROOT, 'target', 'release', binName),
    path.join(REPO_ROOT, 'target', 'debug', binName),
  ];
  for (const candidate of candidates) {
    if (fs.existsSync(candidate)) {
      return candidate;
    }
  }
  throw new Error(
    `找不到 aic-server 可执行文件（已检查 ${candidates.join('、')}），请先运行 just rust-build 或 just e2e。`,
  );
}

/** 启动单测试隔离的 `aic-server`，等待真实端口就绪后返回停止句柄。 */
async function startIsolatedServer(): Promise<
  IsolatedServer & { stop: () => Promise<void> }
> {
  const serverBin = resolveServerBinary();
  if (!fs.existsSync(path.join(WEB_DIST_DIR, 'index.html'))) {
    throw new Error(
      `找不到前端构建产物 ${path.join(WEB_DIST_DIR, 'index.html')}，请先运行 just web-build 或 just e2e。`,
    );
  }

  const dataDir = fs.mkdtempSync(path.join(os.tmpdir(), 'aic-e2e-'));
  const child = spawn(
    serverBin,
    [
      '--host',
      '127.0.0.1',
      '--port',
      '0',
      '--data-dir',
      dataDir,
      '--bundled-dir',
      BUNDLED_DATA_DIR,
      '--web-dir',
      WEB_DIST_DIR,
    ],
    {
      cwd: REPO_ROOT,
      stdio: ['ignore', 'pipe', 'pipe'],
    },
  );

  const logs: string[] = [];
  const pushLog = (chunk: Buffer) => {
    const text = chunk.toString('utf8');
    logs.push(text);
    if (logs.length > 40) logs.shift();
  };

  let baseUrl: string;
  try {
    baseUrl = await waitServerReady(child, pushLog, 15_000);
  } catch (err) {
    await terminateProcess(child);
    fs.rmSync(dataDir, { recursive: true, force: true });
    throw new Error(
      `启动隔离 aic-server 失败：${err instanceof Error ? err.message : String(err)}\n日志输出：\n${logs.join('')}`,
      { cause: err },
    );
  }

  const stop = async () => {
    await terminateProcess(child);
    fs.rmSync(dataDir, { recursive: true, force: true });
  };

  return { baseUrl, dataDir, stop };
}

/** 监听子进程 stdout，解析 `http://127.0.0.1:<port>` 真实监听地址。 */
function waitServerReady(
  child: ChildProcess,
  onChunk: (chunk: Buffer) => void,
  timeoutMs: number,
): Promise<string> {
  return new Promise((resolve, reject) => {
    let buffer = '';
    let settled = false;

    const timer = setTimeout(() => {
      if (settled) return;
      settled = true;
      reject(new Error(`等待 aic-server 输出监听地址超时（${timeoutMs}ms）`));
    }, timeoutMs);

    const finish = (fn: () => void) => {
      if (settled) return;
      settled = true;
      clearTimeout(timer);
      fn();
    };

    child.stdout?.on('data', (chunk: Buffer) => {
      onChunk(chunk);
      buffer += chunk.toString('utf8');
      const match = /http:\/\/127\.0\.0\.1:(\d+)/.exec(buffer);
      if (match) {
        finish(() => resolve(`http://127.0.0.1:${match[1]}`));
      }
    });

    child.stderr?.on('data', (chunk: Buffer) => {
      onChunk(chunk);
    });

    child.once('error', (err) => {
      finish(() => reject(err));
    });

    child.once('exit', (code, signal) => {
      finish(() =>
        reject(
          new Error(
            `aic-server 在就绪前退出（code=${code ?? 'null'}, signal=${signal ?? 'null'}）`,
          ),
        ),
      );
    });
  });
}

/** 优雅终止子进程，超时后强制回收。 */
async function terminateProcess(child: ChildProcess): Promise<void> {
  if (child.exitCode !== null || child.signalCode !== null) return;

  await new Promise<void>((resolve) => {
    const forceTimer = setTimeout(() => {
      try {
        child.kill('SIGKILL');
      } catch {
        // 进程已退出时忽略
      }
    }, 4_000);

    child.once('exit', () => {
      clearTimeout(forceTimer);
      resolve();
    });

    try {
      child.kill(process.platform === 'win32' ? undefined : 'SIGTERM');
    } catch {
      clearTimeout(forceTimer);
      resolve();
    }
  });
}

/** 为指定页面挂载全局错误与 5xx 监听器。 */
export function attachPageGuard(page: Page): PageGuard {
  const pageErrors: string[] = [];
  const consoleErrors: string[] = [];
  const serverErrors: string[] = [];

  page.on('pageerror', (error) => {
    pageErrors.push(error.stack ?? error.message);
  });

  page.on('console', (message) => {
    if (message.type() === 'error') {
      consoleErrors.push(message.text());
    }
  });

  page.on('response', (response) => {
    if (response.status() >= 500) {
      serverErrors.push(`${response.status()} ${response.url()}`);
    }
  });

  return {
    assertClean: async () => {
      if (!page.isClosed()) {
        const faultCount = await page
          .getByText('VIEWPORT FAULT', { exact: false })
          .count();
        expect(
          faultCount,
          '页面不应出现 PixiJS 渲染器故障（VIEWPORT FAULT）',
        ).toBe(0);
      }
      expect(pageErrors, `页面出现未捕获异常：${pageErrors.join('\n')}`).toEqual(
        [],
      );
      expect(
        consoleErrors,
        `控制台出现 error 日志：${consoleErrors.join('\n')}`,
      ).toEqual([]);
      expect(
        serverErrors,
        `后端返回 5xx 错误：${serverErrors.join('\n')}`,
      ).toEqual([]);
    },
  };
}

interface E2EFixtures {
  /** 本条测试独享的隔离 `aic-server`。 */
  server: IsolatedServer;
}

export const test = base.extend<E2EFixtures>({
  server: async ({ browserName }, provide) => {
    void browserName;
    const instance = await startIsolatedServer();
    try {
      await provide({ baseUrl: instance.baseUrl, dataDir: instance.dataDir });
    } finally {
      await instance.stop();
    }
  },
  baseURL: async ({ server }, provide) => {
    await provide(server.baseUrl);
  },
  page: async ({ page }, provide) => {
    const guard = attachPageGuard(page);
    await provide(page);
    await guard.assertClean();
  },
});

export { expect };
