/**
 * 核心旅程 1~3：首启建档与实时运行、局内画布/仓库/报表/实体弹窗栈、菜单自动暂停与双窗口 4001 接管。
 */

import { attachPageGuard, expect, test } from './fixtures';
import {
  clickBuildingOnCanvas,
  createNewGameViaUi,
  fetchSessionReport,
  waitViewportReady,
} from './helpers';

test.describe('游戏实时会话与局内交互', () => {
  test('首启建档、切换地区与实时推进/暂停/单步闭环', async ({
    page,
    request,
    server,
  }) => {
    await page.goto('/');
    await expect(page.getByRole('heading', { name: '终末地集成工业' })).toBeVisible();
    await expect(page.getByRole('button', { name: /继续游戏/ })).toBeDisabled();
    await expect(page.getByText('暂无可用存档')).toBeVisible();

    await createNewGameViaUi(page, {
      name: '武陵开局验证',
      wulingSeed: 'blueprint',
    });

    // 切换到武陵地区，确认顶部电网功率读数与画布渲染正常
    await page.getByRole('button', { name: '武陵', exact: true }).click();
    await waitViewportReady(page);
    await expect(page.getByText(/功率\s+\d+\s*\/\s*\d+\s*W/)).toBeVisible();

    // 切到 4x 倍速，验证真实后端 tick 持续推进
    await page.getByRole('button', { name: '4x', exact: true }).click();
    const firstSnap = await fetchSessionReport(request, server.baseUrl, 'wuling');
    expect(firstSnap.paused).toBe(false);

    await expect
      .poll(
        async () => (await fetchSessionReport(request, server.baseUrl, 'wuling')).tick,
        { message: '运行状态下世界 tick 应持续推进' },
      )
      .toBeGreaterThan(firstSnap.tick + 2);

    // 暂停后验证单步推进恰好前进 1 拍
    await page.getByRole('button', { name: '暂停', exact: true }).click();
    await expect(page.getByRole('button', { name: '继续', exact: true })).toBeVisible();

    await expect
      .poll(
        async () =>
          (await fetchSessionReport(request, server.baseUrl, 'wuling')).paused,
        { message: '点击暂停后后端会话应进入暂停态' },
      )
      .toBe(true);

    const pausedTick = (
      await fetchSessionReport(request, server.baseUrl, 'wuling')
    ).tick;
    await page.getByRole('button', { name: '单步推进', exact: true }).click();

    await expect
      .poll(
        async () => (await fetchSessionReport(request, server.baseUrl, 'wuling')).tick,
        { message: '单步推进应使世界 tick 精确加 1' },
      )
      .toBe(pausedTick + 1);
  });

  test('局内画布点选设备、仓库调整与实体弹窗栈、生产报表联动', async ({
    page,
  }) => {
    await createNewGameViaUi(page, {
      name: '局内交互验证',
      valleySeed: 'blueprint',
    });

    // 1. 真实鼠标点击画布中的建筑，打开右侧设备侧栏并切换「设备」页签
    const clicked = await clickBuildingOnCanvas(page);
    const picker = page.getByRole('dialog');
    if (await picker.isVisible().catch(() => false)) {
      await picker.getByRole('button').first().click();
    }

    const closeSidebarBtn = page.getByRole('button', { name: '关闭侧栏' });
    await expect(closeSidebarBtn).toBeVisible();
    await expect(page.getByText(clicked.id)).toBeVisible();
    await page.getByRole('tab', { name: '设备', exact: true }).click();
    await expect(
      page.getByRole('tab', { name: '设备', exact: true }),
    ).toHaveAttribute('aria-selected', 'true');
    await closeSidebarBtn.click();
    await expect(closeSidebarBtn).toBeHidden();

    // 2. 打开仓库弹窗 -> 筛选物品并 +500 -> 打开实体详情弹窗 -> Esc 逐层退栈
    await page.getByRole('button', { name: '仓库', exact: true }).click();
    const warehouseDialog = page.getByRole('dialog', { name: /仓库/ });
    await expect(warehouseDialog).toBeVisible();

    const searchInput = warehouseDialog.getByPlaceholder('搜索物品…');
    await searchInput.fill('紫晶矿');
    await expect(warehouseDialog.getByText('紫晶矿')).toBeVisible();

    await warehouseDialog
      .getByRole('button', { name: '+500', exact: true })
      .first()
      .click();
    const countBtn = warehouseDialog.getByTitle('点击输入精确数量').first();
    await expect(countBtn).not.toHaveText('0');

    // 编辑库存数量时按 Esc 仅退出编辑，不关闭整个仓库弹窗
    await countBtn.click();
    await expect(warehouseDialog.locator('input[type="number"]')).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(warehouseDialog.locator('input[type="number"]')).toBeHidden();
    await expect(warehouseDialog).toBeVisible();

    // 点击物品名称弹出顶层实体详情弹窗，验证 Esc 只关闭顶层弹窗而不关仓库
    await warehouseDialog.getByTitle('查看物品详情与合成树').first().click();
    const entityDialog = page.getByRole('dialog', { name: /详情/ });
    await expect(entityDialog).toBeVisible();

    await page.keyboard.press('Escape');
    await expect(entityDialog).toBeHidden();
    await expect(warehouseDialog).toBeVisible();

    await page.keyboard.press('Escape');
    await expect(warehouseDialog).toBeHidden();

    // 3. 打开生产报表弹窗，确认汇总数据渲染并通过 Esc 关闭
    await page.getByRole('button', { name: '报表', exact: true }).click();
    const reportDialog = page.getByRole('dialog', { name: /生产报表/ });
    await expect(reportDialog).toBeVisible();
    await expect(reportDialog.getByRole('table')).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(reportDialog).toBeHidden();
  });

  test('进入主菜单自动暂停、返回恢复与双窗口 4001 会话接管', async ({
    page,
    browser,
    request,
    server,
  }) => {
    await createNewGameViaUi(page, { name: '暂停与接管验证' });

    // 按 Esc 进入主菜单：自动暂停
    await page.keyboard.press('Escape');
    await expect(page).toHaveURL(/\/menu$/);
    await expect(page.getByText('主菜单')).toBeVisible();

    await expect
      .poll(
        async () => (await fetchSessionReport(request, server.baseUrl)).paused,
        { message: '离开游戏主舞台进入主菜单时应自动暂停' },
      )
      .toBe(true);

    // 返回游戏：自动恢复运行
    await page.getByRole('button', { name: '返回游戏' }).click();
    await expect(page).toHaveURL(/\/game$/);
    await expect
      .poll(
        async () => (await fetchSessionReport(request, server.baseUrl)).paused,
        { message: '从主菜单返回游戏时应恢复运行' },
      )
      .toBe(false);

    // 打开第二个独立浏览器上下文，接入同一服务触发 4001 会话接管
    const secondContext = await browser.newContext({
      viewport: { width: 1366, height: 840 },
      locale: 'zh-CN',
    });
    const secondPage = await secondContext.newPage();
    const secondGuard = attachPageGuard(secondPage);

    try {
      await secondPage.goto(`${server.baseUrl}/game`);
      await waitViewportReady(secondPage);

      // 原窗口收到 4001 接管提示
      const supersededText = '游戏已在其他窗口打开，本窗口的实时同步已暂停。';
      await expect(page.getByText(supersededText)).toBeVisible();
      await expect(secondPage.getByText(supersededText)).toBeHidden();

      // 原窗口点击「重新接管」后，角色互换
      await page.getByRole('button', { name: '重新接管' }).click();
      await expect(page.getByText(supersededText)).toBeHidden();
      await expect(secondPage.getByText(supersededText)).toBeVisible();

      await secondGuard.assertClean();
    } finally {
      await secondContext.close();
    }
  });
});
