# 交接说明

> 更新时间：2026-12-14（Batch 1 前端全量清债与视觉动效精修完成）。
> 执行清单见 `TODO.md`，界面结构见 `docs/design/07-ui-system.md`。

---

## 一、当前架构总览

后端仿真永远常驻，前端为轻状态实时视图客户端：

```text
BrowserRouter（配合 aic-server / Vite 原生 SPA 回退）
├── /                            游戏主舞台（干净无顶栏，左上 ESC 入口 + 右侧蓝图入口）
├── /blueprints                  全屏蓝图库（图标网格 + 永远常驻右侧栏，默认待机空态）
├── /blueprints/:region/:zone    全屏蓝图预览与编辑页（画布 + HUD 遥测 + 常驻检视面板）
├── /gallery                     全屏图鉴页（统一页头筛选 + 网格 + 永远常驻右侧栏，默认待机空态）
└── /settings                    全屏设置页（本地蓝图刷新与运行概况）

全局跨页面覆盖层（基于 Radix Dialog，不占 URL）：
├── MainMenuOverlay              ESC 地平线风格全屏磁贴主菜单（含交错入场动效）
├── EntityDialog                 实体详情弹窗（Esc 逐层出栈、焦点陷阱与焦点归还）
└── AssetZoomOverlay             图鉴素材大图灯箱
```

---

## 二、Batch 1 已完成（前端全量技术债清扫）

1. **统一覆盖层与动效体系**
   - 引入 `@radix-ui/react-dialog`、`@radix-ui/react-popover`，重写 `MainMenuOverlay`、`EntityDialog`、`AssetZoomOverlay`、`ViewportHud` 图层面板与 `ui/Select`；卸载未用的 `@radix-ui/react-separator`、`@radix-ui/react-slot`，删除死文件 `ui/Separator.tsx`。
   - `index.css` 建立统一 motion token 与入场动效，全局覆盖 `prefers-reduced-motion`，清理未使用 CSS 变量。
2. **永远常驻侧边栏 + 终末地待机空态**
   - 新增 `ui/PanelEmptyState.tsx`；蓝图库与图鉴右侧栏永远显示，且默认选中为 `null`（不再自动选中首项）。
   - 消除 `SidePanel` 与内部 5 个子面板的 `<aside>` 嵌套。
3. **状态解耦、容错与前端 Bug 修复**
   - 拆分 `workspaceStore` 为 `store/galleryStore.ts` 与 `store/blueprintViewStore.ts`；修复 `pipe` 与 `pipeFocus` 联动及切换无管道地区重置。
   - 修复 `blueprintStore.ts`：`loadRegions` 与 `selectBase` 分离 loading/error 通道，强制刷新自增序号防过期回写，返回布尔值让 `SettingsPage` / `MainMenuOverlay` 准确汇报成功或失败。
   - 修复 `Shell.tsx` 快捷键修饰键（`Ctrl/Cmd/Alt`）与无管道地区 `P` 键守卫；新增全局 `ErrorBoundary` 与 `ViewportGuard`。
4. **几何、渲染性能与图标/类型口径修复**
   - `geometry.ts` 修复未知建筑下标错位、负横坐标跨行回绕、`environmentRanges` 忽略 `disabled` 与删除死字段 `powerCovered`；`topology.ts` 改按 `def.role` 识别仓库进出口；`zoneLayer.ts` 裁切环境范围边界。
   - `TopDownViewport.tsx` 抽离独立 `hoverGraphics`（悬停不再整层重建与重跑 BFS）、合并 ticker、捕获 `app.init()` 异常、尊重系统减少动效偏好、移除无用 `itemMap`；`ViewportHud` 新增坐标/角度/缩放遥测；`tween.ts` 修复 `duration <= 0` 的 `NaN`；`preview.ts` 失败允许重试。
   - `catalog.ts` 将 5 个磁盘已有 `.webp` 的建筑恢复显示（仅 `water_purifier_node` 缺图），新增 `ui/BuildingIcon.tsx` 统一防裂图；`AssetImage` 切换 `src` 重置失败态。
   - `BaseOverview` 去重标题并支持 BOM 点击进 `EntityDialog`；`BuildingDetail` 加 `useMemo` 并支持标题点击带实例进 `EntityDialog`；`BuildingRecipeSection` 修复按 `building.mode` 过滤；`PathDetail` 迁移至 `KVGrid` 并删除死组件 `KVRow`。
   - 手工补齐 `domain/types.ts` 的 `PlacementScope` / `BuildingDef.placement` / `RegionSave.runtime`，删除废弃 `CatalogResponse`，修复 `tests/fixtures.ts` 强转，补齐 `BUILDING_CATEGORY_ORDER` 的 `combat_support`。

---

## 三、待推进：Batch 2（Rust 后端、仿真与工程债务，源码实锤）

按优先级依次处理（详细行号已在审计记录与 `TODO.md` 中列明）：

1. **`aic-sim` 仿真 P0**：储液/储气罐存档恢复丢内容 + 运行时未校物态（液罐可进气、气罐可进液）；暗管 8 槽 vs 4 槽；断电终止拍先发区域资源；关闭热能池永久发电；暗管/外部源/机器 `max_output_slots`/反应釜多产物静默丢料；校验缺 `building_limits` 与 `u16` 防溢出；断电发射器残留生效。
2. **`aic-blueprint`**：`rotate_cw` 未更新 `placement.rot` 且只转单点不转多格占地；`capture` 地面/高架同格 `pos_to_id` 互相覆盖。
3. **`aic-planner`**：外层 32 轮不收敛仍返回 `Ok`；环境维持绕过 `disabled_recipes` 与建筑上限；副产专属短路显式覆写；极小正目标被静默吞成空报告；共享腔室多配方 BOM `ceil` 与连续/离散上限不一致。
4. **`aic-server` / `aic-data` / `aic-cli` / `desktop` / 工程**：单区损坏致 `/api/blueprints` 整体 500、async 内同步 IO 无缓存无 `layout_rev`、`CorsLayer::permissive()`、404 泄漏绝对路径；`CATALOG` 热路径线性扫描改 $O(1)$ 索引；`aic-cli` 将 `Some(0.0)` 上限错显为“不限”；`desktop/tauri.conf.json` 重复打两份 `web/dist`；`Cargo.toml` 缺 `[workspace.dependencies]`；`just check` 未跑 `catalog-check`；评估接入 `ts-rs` 自动生成前端类型。

---

## 四、当前验证状态

- 前端 `pnpm typecheck`、`pnpm lint`、`pnpm test`（6 个测试文件 / 26 项）与 `pnpm build` 全部通过。
