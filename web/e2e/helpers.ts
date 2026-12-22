/**
 * E2E 剧本共用操作与读数辅助函数。
 *
 * 封装画布就绪等待、通过只读坐标探针真实鼠标点击建筑、新建存档及服务端会话查询。
 */

import { type APIRequestContext, expect, type Page } from '@playwright/test';
import type { ViewportProbe } from '@/engine/TopDownViewport';

/** 服务端 `/api/session/report` 返回的权威会话状态读数。 */
export interface SessionReportProbe {
  session_id: string;
  region: string;
  tick: number;
  paused: boolean;
}

/** 建筑坐标信息。 */
export interface CanvasBuildingEntry {
  index: number;
  id: string;
  x: number;
  y: number;
  w: number;
  h: number;
}

type ViewportHostElement = HTMLDivElement & {
  aicViewportProbe?: ViewportProbe;
};

/** 从真实后端查询当前活跃会话的权威 tick 与暂停状态。 */
export async function fetchSessionReport(
  request: APIRequestContext,
  baseUrl: string,
  region = 'valley_iv',
): Promise<SessionReportProbe> {
  const response = await request.get(
    `${baseUrl}/api/session/report?region=${encodeURIComponent(region)}`,
  );
  expect(response.ok(), '查询当前会话报表接口应成功').toBe(true);
  return (await response.json()) as SessionReportProbe;
}

/** 等待 PixiJS 俯视画布完成初始化并挂载出非空 canvas。 */
export async function waitViewportReady(page: Page): Promise<void> {
  const host = page.locator('[data-viewport="topdown"]');
  await expect(host).toHaveAttribute('data-viewport-ready', 'true');
  const canvas = host.locator('canvas');
  await expect(canvas).toBeVisible();
  const box = await canvas.boundingBox();
  expect(box, '画布应具有有效渲染尺寸').not.toBeNull();
  expect(box!.width).toBeGreaterThan(200);
  expect(box!.height).toBeGreaterThan(200);
  await expect(page.getByText('VIEWPORT FAULT')).toHaveCount(0);
}

/**
 * 通过画布只读坐标探针将指定建筑的网格中心换算为视口坐标，并执行真实鼠标点击。
 * 若点击位置存在重叠对象弹出候选对话框，自动在候选中确认第一个。
 */
export async function clickBuildingOnCanvas(
  page: Page,
  preferredBuildingId?: string,
): Promise<CanvasBuildingEntry> {
  await waitViewportReady(page);
  const target = await page.evaluate((preferredId) => {
    const host = document.querySelector<ViewportHostElement>(
      '[data-viewport="topdown"]',
    );
    const probe = host?.aicViewportProbe;
    if (!probe) return null;
    const buildings = probe.listBuildings();
    if (buildings.length === 0) return null;
    const chosen =
      (preferredId
        ? buildings.find((item) => item.id === preferredId)
        : undefined) ?? buildings[0];
    const gx = chosen.x + Math.floor(chosen.w / 2);
    const gy = chosen.y + Math.floor(chosen.h / 2);
    const point = probe.gridToClient(gx, gy);
    if (!point) return null;
    return { building: chosen, point };
  }, preferredBuildingId);

  expect(target, '当前画布布局中应能定位到可点击的建筑').not.toBeNull();
  await page.mouse.click(target!.point.x, target!.point.y);
  return target!.building;
}

/** 在开始界面通过完整表单流程创建新存档并进入 `/game`。 */
export async function createNewGameViaUi(
  page: Page,
  options: {
    name?: string;
    valleySeed?: 'blueprint' | 'blank';
    wulingSeed?: 'blueprint' | 'blank';
  } = {},
): Promise<void> {
  await page.goto('/');
  await page.getByRole('button', { name: /开始新游戏/ }).click();

  const dialog = page.getByRole('dialog');
  await expect(dialog).toBeVisible();

  if (options.name !== undefined) {
    await dialog.getByLabel('存档名称').fill(options.name);
  }

  if (options.valleySeed === 'blueprint') {
    await dialog.getByLabel('四号谷地').click();
    await page.getByRole('option', { name: '内置蓝图开局' }).click();
  }

  if (options.wulingSeed === 'blueprint') {
    await dialog.getByLabel('武陵').click();
    await page.getByRole('option', { name: '内置蓝图开局' }).click();
  }

  await dialog.getByRole('button', { name: '开始游戏' }).click();
  await expect(page).toHaveURL(/\/game$/);
  await waitViewportReady(page);
}
