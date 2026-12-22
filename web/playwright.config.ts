import { defineConfig } from '@playwright/test';

/**
 * 显式禁用 Playwright 浏览器自动下载，确保全程仅复用本机已安装的 Google Chrome。
 */
process.env.PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD = '1';

export default defineConfig({
  testDir: './e2e',
  fullyParallel: true,
  forbidOnly: Boolean(process.env.CI),
  retries: 0,
  workers: process.env.CI ? 2 : 3,
  timeout: 45_000,
  expect: {
    timeout: 10_000,
  },
  reporter: [
    ['list'],
    ['html', { open: 'never', outputFolder: 'playwright-report' }],
  ],
  outputDir: 'test-results',
  use: {
    // 严格指定使用本机 Chrome，不拉取自带 Chromium；缺失时直接报错失败。
    channel: 'chrome',
    viewport: { width: 1366, height: 840 },
    locale: 'zh-CN',
    trace: 'retain-on-failure',
    screenshot: 'only-on-failure',
    video: 'off',
  },
});
