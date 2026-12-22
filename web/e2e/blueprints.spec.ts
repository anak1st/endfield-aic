/**
 * 核心旅程 5：蓝图库浏览、搜索筛选、单图 PixiJS 预览与画布点选检视。
 */

import { expect, test } from './fixtures';
import { clickBuildingOnCanvas, waitViewportReady } from './helpers';

test.describe('蓝图库与俯视预览', () => {
  test('浏览内置蓝图、搜索筛选并进入 PixiJS 预览交互', async ({ page }) => {
    await page.goto('/');
    await page.getByRole('button', { name: /蓝图库/ }).click();
    await expect(page).toHaveURL(/\/blueprints$/);

    // 内置蓝图从 --bundled-dir 同步后应完整可见
    await expect(page.getByText('等待选择蓝图')).toBeVisible();
    await expect(page.getByText('全部通过')).toBeVisible();

    // 按关键词搜索武陵蓝图并选中首张卡片
    const searchInput = page.getByRole('textbox', { name: '搜索蓝图' });
    await searchInput.fill('武陵');

    const firstBlueprintCard = page.locator('button[title*="×"]').first();
    await expect(firstBlueprintCard).toBeVisible();
    await firstBlueprintCard.click();

    // 右侧详情栏显示规格并激活「打开预览」
    await expect(page.getByText('基础信息')).toBeVisible();
    const previewButton = page.getByRole('button', { name: '打开预览' });
    await expect(previewButton).toBeEnabled();
    await previewButton.click();

    await expect(page).toHaveURL(/\/blueprints\/builtin\//);
    await waitViewportReady(page);

    // 真实鼠标点击画布中的建筑，确认右侧检视面板响应，再按 Esc 清除选中与返回蓝图库
    const building = await clickBuildingOnCanvas(page);
    const picker = page.getByRole('dialog');
    if (await picker.isVisible().catch(() => false)) {
      await picker.getByRole('button').first().click();
    }
    await expect(page.getByText(building.id)).toBeVisible();

    await page.keyboard.press('Escape');
    await page.keyboard.press('Escape');
    await expect(page).toHaveURL(/\/blueprints$/);
  });
});
