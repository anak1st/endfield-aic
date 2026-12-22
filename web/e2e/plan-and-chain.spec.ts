/**
 * 核心旅程 6：产线规划求解、四表切换与 ReactFlow 横向合成树交互。
 */

import { expect, test } from './fixtures';

test.describe('配方分析与横向合成树', () => {
  test('真实求解产线、切换视图与地区并渲染 ReactFlow 合成树', async ({
    page,
  }) => {
    await page.goto('/');
    await page.getByRole('button', { name: /配方分析/ }).click();
    await expect(page).toHaveURL(/\/plan$/);

    // 默认毕业配方应通过真实 Rust 后端求解并呈现能耗与设备数
    const sidebar = page.locator('aside');
    await expect(sidebar.getByText('总功率')).toBeVisible();
    await expect(sidebar.getByText('实建设备')).toBeVisible();
    await expect(sidebar.getByText(/^\d+\s*台$/)).toBeVisible();

    // 依次切换四张分析页签，确保全部正常渲染
    for (const tabName of ['依赖树', '设备清单', '资源与副产', '配方汇总']) {
      await page.getByRole('tab', { name: tabName, exact: true }).click();
      await expect(
        page.getByRole('tab', { name: tabName, exact: true }),
      ).toHaveAttribute('aria-selected', 'true');
    }

    // 切换到武陵地区触发重新求解
    await page.getByRole('button', { name: '武陵', exact: true }).click();
    await expect(
      page.getByRole('button', { name: '武陵', exact: true }),
    ).toHaveAttribute('aria-pressed', 'true');
    await expect(sidebar.getByText(/^\d+\s*台$/)).toBeVisible();

    // 点击侧栏第一个目标产物 -> 打开物品实体弹窗 -> 进入 ReactFlow 横向合成树
    const firstTargetBtn = page
      .locator('aside')
      .locator('section')
      .nth(1)
      .locator('button')
      .first();
    await firstTargetBtn.click();

    const entityDialog = page.getByRole('dialog', { name: /详情/ });
    await expect(entityDialog).toBeVisible();
    await entityDialog.getByRole('button', { name: '合成树' }).click();

    // ReactFlow 合成树应渲染出多个真实节点
    const flowNodes = entityDialog.locator('.react-flow__node');
    await expect(flowNodes.first()).toBeVisible();
    expect(await flowNodes.count()).toBeGreaterThan(1);

    // 连续按两次 Esc：先退回物品详情，再关闭实体弹窗
    await page.keyboard.press('Escape');
    await expect(entityDialog.getByRole('button', { name: '合成树' })).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(entityDialog).toBeHidden();
  });
});
