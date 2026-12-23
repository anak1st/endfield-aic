/**
 * 四号谷地全区（4 座基地）空白存档逐件搭建 E2E 测试与实时动画演示：
 *
 * - 常规无头模式（`AIC_STEP_DELAY_MS=0`）：高速验证 4 座基地 543 台建筑、453 条传送带、
 *   78 项配置、协议核心移位与启动料手动塞入全流程零报错，并验证通电运行与仿真推进；
 * - 实时演示模式（`just e2e-demo-valley`）：自动最大化适配本机屏幕、每步约 0.1 秒节奏，
 *   全图缩放居中、保留侧边栏，直观观赏整个四号谷地从零建起并点火运转。
 */

import { REGION_MAP } from '@/domain/catalog/data';
import {
  buildBaseBlueprintInBrowser,
  loadBuiltinBlueprint,
  seedWarehouseViaDialog,
} from './blueprintBuilder';
import { expect, test } from './fixtures';
import {
  createNewGameViaUi,
  fetchSessionReport,
  waitViewportReady,
} from './helpers';

const STEP_DELAY_MS = Number(process.env.AIC_STEP_DELAY_MS ?? '0');

/** 四号谷地全部 4 座基地对应的内置蓝图列表（按主基地 → 3 座副基地顺序）。 */
const VALLEY_IV_BASES = [
  { zone: 'hub', file: 'valley_iv_hub.json' },
  { zone: 'originium_park', file: 'valley_iv_originium_park.json' },
  { zone: 'pass', file: 'valley_iv_pass.json' },
  { zone: 'power_plateau', file: 'valley_iv_power_plateau.json' },
] as const;

// 演示模式下不固定超屏视口，交由浏览器窗口自适应当前屏幕工作区最大化；无头回归保持标准视口。
if (STEP_DELAY_MS > 0) {
  test.use({
    viewport: null,
    launchOptions: {
      args: ['--start-maximized'],
    },
  });
}

test.describe('四号谷地全区逐件搭建闭环', () => {
  test('从空白存档逐件重建四号谷地全部 4 座基地并通电运行', async ({
    page,
    request,
    server,
  }) => {
    // 慢速实时观赏模式需要更长超时，高速回归给 3 分钟兜底
    test.setTimeout(STEP_DELAY_MS > 0 ? 600_000 : 180_000);

    // 实时观看模式下通过 CDP 将窗口精确最大化到当前显示器可用工作区（避免 macOS 下仅用启动参数未撑满或超屏）
    if (STEP_DELAY_MS > 0) {
      const cdp = await page.context().newCDPSession(page);
      const { windowId } = await cdp.send('Browser.getWindowForTarget');
      await cdp.send('Browser.setWindowBounds', {
        windowId,
        bounds: { windowState: 'maximized' },
      });
      await page.waitForTimeout(150);
    }

    const valley = REGION_MAP.get('valley_iv');
    expect(valley, '静态目录中应存在四号谷地地区定义').toBeDefined();

    // 预加载 4 张内置蓝图，并汇总全区启动库存（矿石 + 各基地种植机种子与热能池冷启动电池）
    const loaded = VALLEY_IV_BASES.map(({ zone, file }) => {
      const baseDef = valley!.bases.find((b) => b.zone === zone);
      expect(baseDef, `四号谷地应存在基地 ${zone}`).toBeDefined();
      return {
        zone,
        baseDef: baseDef!,
        blueprint: loadBuiltinBlueprint(file),
      };
    });

    const totalWarehouseSeed: Record<string, number> = {};
    for (const { blueprint } of loaded) {
      for (const [item, qty] of Object.entries(
        blueprint.requirements?.initial_stock ?? {},
      )) {
        totalWarehouseSeed[item] = (totalWarehouseSeed[item] ?? 0) + qty;
      }
      for (const stash of blueprint.requirements?.stash ?? []) {
        for (const [item, qty] of Object.entries(stash.items)) {
          totalWarehouseSeed[item] = (totalWarehouseSeed[item] ?? 0) + qty;
        }
      }
    }

    // 1. 从空白存档开局并先暂停，待 4 座基地全部建成后统一通电点火
    await createNewGameViaUi(page, {
      name: '四号谷地全区逐件搭建',
      valleySeed: 'blank',
      wulingSeed: 'blank',
    });

    const pauseBtn = page.getByRole('button', { name: '暂停', exact: true });
    if (await pauseBtn.isVisible().catch(() => false)) {
      await pauseBtn.click();
      await expect(
        page.getByRole('button', { name: '继续', exact: true }),
      ).toBeVisible();
    }

    // 2. 通过仓库弹窗备齐四号谷地启动矿石、种子与冷启动电池
    await seedWarehouseViaDialog(page, totalWarehouseSeed, STEP_DELAY_MS);

    // 3. 逐座基地完整搭建（枢纽区 → 源石研究园 → 谷地通道 → 供能高地）
    for (let i = 0; i < loaded.length; i++) {
      const { baseDef, blueprint } = loaded[i];
      if (i > 0) {
        const zoneSelect = page.getByRole('combobox', {
          name: '选择基地',
          exact: true,
        });
        await zoneSelect.click();
        await page
          .getByRole('option', {
            name: `${baseDef.zone_name} · ${baseDef.name}`,
            exact: true,
          })
          .click();
        await waitViewportReady(page);
      }

      await buildBaseBlueprintInBrowser(page, 'valley_iv', baseDef, blueprint, {
        stepDelayMs: STEP_DELAY_MS,
      });
    }

    // 4. 切回枢纽区，点击「继续」与「4x」展示整片四号谷地通电运转
    const hubDef = loaded[0].baseDef;
    const zoneSelect = page.getByRole('combobox', {
      name: '选择基地',
      exact: true,
    });
    await zoneSelect.click();
    await page
      .getByRole('option', {
        name: `${hubDef.zone_name} · ${hubDef.name}`,
        exact: true,
      })
      .click();
    await waitViewportReady(page);

    await page.getByRole('button', { name: '继续', exact: true }).click();
    await page.getByRole('button', { name: '4x', exact: true }).click();

    const startSnap = await fetchSessionReport(
      request,
      server.baseUrl,
      'valley_iv',
    );
    await expect
      .poll(
        async () =>
          (await fetchSessionReport(request, server.baseUrl, 'valley_iv')).tick,
        { message: '全区建成恢复运行后世界 tick 应持续推进' },
      )
      .toBeGreaterThan(startSnap.tick + 12);

    // 确认顶部实时电网已点亮并具备正发电功率
    await expect(page.getByText(/功率\s+[1-9]\d*\s*\/\s*[1-9]\d*\s*W/)).toBeVisible();

    // 实时观看模式下多停留 5 秒，方便欣赏建成后的全区产线运转动画
    if (STEP_DELAY_MS > 0) {
      await page.waitForTimeout(5_000);
    }
  });
});
