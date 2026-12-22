/**
 * 核心旅程 7：设置页帧率偏好持久化（跨刷新）与随包内置蓝图恢复。
 */

import { expect, test } from './fixtures';

test.describe('系统设置持久化与数据恢复', () => {
  test('修改画面帧率持久化并验证恢复内置蓝图流程', async ({ page }) => {
    await page.goto('/');
    await page.getByRole('button', { name: /设置/ }).click();
    await expect(page).toHaveURL(/\/settings$/);

    // 1. 切换画面帧率为 120 FPS 并刷新页面验证已落盘到 config.json
    const fps120 = page.getByRole('button', { name: '120 FPS', exact: true });
    await fps120.click();
    await expect(fps120).toHaveAttribute('aria-pressed', 'true');

    await page.reload();
    await expect(
      page.getByRole('button', { name: '120 FPS', exact: true }),
    ).toHaveAttribute('aria-pressed', 'true');

    // 2. 校验随包内置数据状态正常读取，并完成恢复内置蓝图确认流
    await expect(page.getByText('可恢复的内置内容')).toBeVisible();
    await page.getByRole('button', { name: '恢复内置蓝图' }).click();

    const confirmDialog = page.getByRole('dialog', { name: '恢复内置蓝图' });
    await expect(confirmDialog).toBeVisible();
    await confirmDialog.getByRole('button', { name: '确认恢复' }).click();
    await expect(confirmDialog).toBeHidden();
    await expect(page.getByText(/已恢复 \d+ 份内置蓝图/)).toBeVisible();
  });
});
