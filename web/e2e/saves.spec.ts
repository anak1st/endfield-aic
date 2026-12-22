/**
 * 核心旅程 4：存档时间线 CRUD（手动保存、改名持久化、删快照、返回开始界面、删存档）。
 */

import { expect, test } from './fixtures';
import { createNewGameViaUi } from './helpers';

test.describe('存档管理与时间线 CRUD', () => {
  test('手存、改名、删快照、退回开始界面并删除存档', async ({ page }) => {
    await createNewGameViaUi(page, { name: '初始工业线' });

    // 从主菜单进入存档管理
    await page.keyboard.press('Escape');
    await expect(page).toHaveURL(/\/menu$/);
    await page.getByRole('button', { name: /存档管理/ }).click();
    await expect(page).toHaveURL(/\/saves$/);

    // 1. 顶栏输入保存点名称并手动保存
    await page.getByPlaceholder('保存点名称（可选）').fill('阶段节点A');
    await page.getByRole('button', { name: '保存', exact: true }).click();
    await expect(page.getByText('阶段节点A')).toBeVisible();

    // 2. 重命名存档并刷新页面确认已持久化到后端
    await page.getByRole('button', { name: '编辑存档名称' }).click();
    const renameInput = page.locator('section').nth(1).locator('input[type="text"]');
    await renameInput.fill('重命名工业线');
    await page.getByRole('button', { name: '确认名称' }).click();
    await expect(
      page.getByRole('heading', { name: '重命名工业线' }),
    ).toBeVisible();

    await page.reload();
    await expect(
      page.getByRole('heading', { name: '重命名工业线' }),
    ).toBeVisible();
    await expect(page.getByText('阶段节点A')).toBeVisible();

    // 3. 删除「阶段节点A」快照（仅在存在多条记录时可删）
    const snapshotRow = page
      .locator('div', { hasText: '阶段节点A' })
      .filter({ has: page.getByRole('button', { name: '删除此条记录' }) })
      .last();
    await snapshotRow.getByRole('button', { name: '删除此条记录' }).click();

    const confirmDialog = page.getByRole('dialog', { name: '删除保存记录' });
    await expect(confirmDialog).toBeVisible();
    await confirmDialog.getByRole('button', { name: '确认删除' }).click();
    await expect(confirmDialog).toBeHidden();
    await expect(page.getByText('阶段节点A')).toBeHidden();

    // 4. 返回菜单 -> 保存并返回开始界面 -> 首页「继续游戏」展示改名后的存档
    await page.getByRole('button', { name: '返回菜单' }).click();
    await expect(page).toHaveURL(/\/menu$/);
    await page.getByRole('button', { name: /返回开始界面/ }).click();

    const exitDialog = page.getByRole('dialog', { name: '返回开始界面' });
    await expect(exitDialog).toBeVisible();
    await exitDialog.getByRole('button', { name: '保存并返回' }).click();
    await expect(page).toHaveURL(/\/$/);

    const continueBtn = page.getByRole('button', { name: /继续游戏/ });
    await expect(continueBtn).toBeEnabled();
    await expect(continueBtn).toContainText('重命名工业线');

    // 5. 从开始界面进入存档管理并彻底删除该存档
    await page.getByRole('button', { name: /存档管理/ }).click();
    await expect(page).toHaveURL(/\/saves$/);
    await page.getByRole('button', { name: '删除', exact: true }).click();

    const deleteSaveDialog = page.getByRole('dialog', { name: '删除存档' });
    await expect(deleteSaveDialog).toBeVisible();
    await deleteSaveDialog.getByRole('button', { name: '确认删除' }).click();
    await expect(deleteSaveDialog).toBeHidden();
    await expect(page.getByText('暂无存档')).toBeVisible();
  });
});
