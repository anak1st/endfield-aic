# 前后端边界、运行态契约与前端目录归属

> 回答三个问题：**谁是真值**、**什么跨过边界**、**每个能力该放在哪个目录**。
> 2026-12 修订：静态定义改为构建期产物，运行期接口只传 ID 与状态；文中字段、频率与体积仍是当前基线，随实测调整。
> 当前执行清单见 [TODO.md](../../TODO.md)，长期路线见 [01-plan.md](../01-plan.md)。

---

## 一、一条总原则

1. **定义在构建期**：物品、建筑、配方、地区、端口、覆盖范围等静态定义，随 Rust 二进制与前端构建一起产出，不走运行期接口。
2. **内容在磁盘**：蓝图与存档是用户资产，由服务端读写与校验，接口传 ID 与状态。
3. **计算在服务端**：校验、规划、仿真时钟是厚内核，结果过线。
4. **表现在前端**：几何展开、静态拓扑、配色与文案由前端推导。

一句话：**前端可以重算「怎么画」，不能重算「世界怎么走」；定义也不该像状态一样搬运。**

---

## 二、四类数据

| 类别 | 例子 | 真值位置 | 到前端的方式 | 变化时机 |
| :--- | :--- | :--- | :--- | :--- |
| **定义** | 物品、建筑、配方、地区、基地规格、端口、范围、默认优先级 | `aic-data` 编译期常量 | 构建期生成 JSON，作为静态资源随前端托管 | 随版本 |
| **内容** | 蓝图纸、地区存档 | `data_dir` 磁盘 | 接口传 `RegionSave`（ID + 状态）与校验报告 | 用户编辑 |
| **计算** | 校验报告、规划报告、2Hz 帧 | 服务端内核 | HTTP 结果 / WS 帧 | 每次请求、每拍 |
| **表现** | `ResolvedBaseLayout`、`StaticTopology`、配色、文案 | 前端 | 内存 | 交互时 |

### 划分：生成产物与前端自有常量

生成产物（`web/src/generated/`，按类别分为 `items.json`、`buildings.json`、`recipes.json`、`regions.json`，内容全部来自 `aic-data`）：

- 物品、建筑、配方的全部定义字段：ID、中文名、分类、尺寸、运行模式、端口、覆盖范围、功耗、配方输入输出、激活消耗、环境要求、引入版本；
- 地区与基地规格：仓库容量、资源上限、建筑上限、基地尺寸与外围规则、默认配方优先级。

前端自有常量（`web/src/domain`，手写且**不应**进入生成产物）：

- 分类的展示顺序与中文名、`CATEGORY_STYLES` 配色与强调色；
- 图标 URL 约定、无面板图标的固定设施排除集合、默认图层可见性；
- 端口方向/流向、物态、配方类别等界面文案，单位与数字格式。

理由：这些是“怎么展示”的选择，与玩法数值无关；写进 Rust 数据会让表现细节污染数据底座。前端派生索引（`itemMap` / `buildingMap` / `recipeIndex`）与布局/拓扑仍由前端计算。

---

## 三、为什么静态定义不走运行期接口

此前用 `/api/catalog` 把「定义」当成「运行状态」传输，问题不在大小，而在类别：

1. **它不是状态**：没有写路径、不按请求变化、不需要版本协商。
2. **首屏被拖住**：目录与地区接口共用一次 `Promise.all`，任何一个失败都会让整个工作台不可用。
3. **重复解析**：同一份 JSON 每次启动传一遍、解析一遍，前端再建 `itemMap` / `buildingMap` / `recipeIndex`。
4. **类型双写**：Rust 结构与 `web/src/domain/types.ts` 手工镜像，已经出现漂移（`placement`、`runtime`）。
5. **桌面端同源**：`web/dist` 与 `aic-server` 出自同一次构建，目录再走业务接口只多一个失败点。

结论：静态目录应像 JS bundle 一样作为构建产物；服务端内部继续使用同一份 `CATALOG`，但不再对外提供目录业务接口。

---

## 四、静态目录的当前做法

```text
aic-data（唯一真值）
   │  aic-cli data export（确定性导出：固定顺序、固定缩进、无时间戳）
   ▼
web/src/generated/{items,buildings,recipes,regions}.json（不入库）
   │  import（构建期打进 bundle）
   ▼
domain/catalogData：模块加载即得到数组、索引与 ID 映射，无网络、无加载态
```

约定：

1. 产物不入库（`web/.gitignore` 忽略 `src/generated/`）；`just web` / `just web-build` 内部先生成，`web-check` 也依赖生成步骤，构建与类型检查永远看到当前数据；单独刷新用 `just catalog`，核对过期用 `just catalog-check`。
2. `GET /api/catalog` 已下线；未来若出现第三方消费者，从同一生成器产出独立协议包，而不是恢复“服务端一份、前端一份”的双真值。
3. 数据是构建产物：漏生成会直接导致构建失败，而不是发出一个缺数据的 `dist`；代价是 bundle 增加约 12 kB gzip。
4. 类型同源是下一步：先生成 JSON 让数据同源，再生成 `.d.ts` 并纳入门禁，替代手抄 `types.ts`。

---

## 五、跨边界只传 ID 与状态

- 运行期响应只带 `zone`、`item`、`recipe` 等 ID 与数值状态；中文名、尺寸、端口由前端用本地定义 join。
- 现状反例：`ValidationReport` 带 `zone_name / base_name / width / height`，这些属于定义，理论上只需 `zone` 与 issue 列表；保留与否不影响正确性，但会形成第二个来源。
- 例外：校验 `issues[].message` 是终端与 UI 共用的人话，可以由服务端给出（含网格坐标），前端不再自行拼装。
- 理由：同一定义只留一个来源，避免“服务端说 `24×18`、前端按 `30×20` 画”的漂移。

---

## 六、当前实现与目标

| 能力 | 当前实现 | 目标 |
| :--- | :--- | :--- |
| 静态目录 | 构建期导入 `src/generated/*.json`（四类文件），接口已下线 | 保持；类型改为生成 |
| 类型 | 手抄 `web/src/domain/types.ts` | 生成类型 + 新鲜度门禁 |
| 蓝图读取 | `GET /api/blueprints/{region}` 全量 `RegionSave` + 报告，无 rev | 带 `layout_rev`，按文件 mtime 缓存，逐地区隔离错误 |
| 蓝图列表 | 每次全量装配并校验全部地区（实测 33 ms，响应仅 1.4 kB） | 与详情共用缓存，或只回轻量摘要 |
| 错误处理 | 单区文件损坏 → 整个列表 500 | 逐地区降级，健康地区照常可用 |
| 刷新 | 无；`regionCache` 会话内不失效 | rev/ETag + 手动刷新，兼顾桌面端可写数据目录 |
| 校验 | 服务端权威判定，前端另算连通与覆盖用于绘制 | 服务端权威不变，补 Rust↔TS 对拍 |
| 写入 | 无 | `POST /api/plan`，后续为会话命令 |

---

## 七、布局与拓扑：唯一保留的“前端重算”

- 现状：`domain/geometry.ts` + `domain/topology.ts` 约 1,056 行，对齐 `aic-sim` 的几何与 wiring 语义。
- 风险：端口连通、供电覆盖既由服务端判定，又被前端重画；两边漂移会出现“界面显示已接 3/4、报告却说端口未对接”。
- 当前选择：保留前端推导（hover、选择、高亮需要本地即时计算）；过渡期以服务端校验结果为准，改任一侧的连通规则时同步核对界面表现。
- 收敛方向：会话落地后服务端本就有编译图，可把“语义连通”随 `layout_rev` 一起下发，前端只做几何与绘制，避免长期双实现。

---

## 八、三条数据流

```text
A. 读定义   构建期 JSON ───────────────────► domain/catalogData（模块常量）
B. 读结构   GET /api/blueprints/{region} ──► resolveBaseLayout + buildStaticTopology
             （未来：rev + save + 报告，字段收窄为 ID 与状态）
C. 读运行态 WS /ws/session（2Hz 帧）───────► simFrameBuffer ──► 渲染循环插值
```

关键点：

1. B 与 C 用 `layout_rev` 绑定：帧只对生成它的布局版本有效，编辑后旧帧一律丢弃。
2. B 的返回即权威：结构编辑后服务端回全量布局与校验，前端不合并本地推导结果。
3. 定义随版本变化，不做运行期协商；静态数据只增不改语义。

---

## 九、帧与命令契约（草案，可演进）

```text
Frame {
  seq, tick, layout_rev, power_outage,
  warehouse: [{item, count}],
  devices:  [{dev, state, recipe?, progress?, outputs?}],
  nodes:    [{node, cells: [{offset, item, cooldown}]}],
  formations: [{area, accum, active}],
}
```

- 索引与版本：`dev` / `node` 为布局内稠密下标，由 `layout_rev` 保证两侧一致；越界即请求全量布局。
- 频率与体积：默认跟随 2Hz；初期“逐帧全量 + 稀疏槽位”，不合算时再引入关键帧 + delta。
- 命令：`POST /api/session/commands { idempotency_key, command } → { layout_rev, validation[], frame_seq, result }`；结构类命令“暂停 → 应用 → 重编译 → 恢复”，失败返回结构化错误码与坐标。

---

## 十、两层校验

1. 前端：即时提示，关注交互体验（越界、端口未接、供电未覆盖、路径冲突）。
2. 服务端：最终裁判，关注存档合法性与仿真安全。
3. 冲突时以服务端为准，前端不静默保留自己的结论；UI 展示 `ValidationReport`。
4. 前端可以比服务端宽松（允许暂时悬空、未供电），但不因更严格而阻止合法操作。

---

## 十一、前端目录归属

| 能力 | 归属 | 时机 |
| :--- | :--- | :--- |
| 静态目录导入与索引（四类文件） | `domain/catalogData` | 已完成 |
| 一级页面路由（主界面 / 图鉴） | `App.tsx`、`shell/Shell.tsx` | 已完成；蓝图预览是主界面弹窗，地区/基地留在 `blueprintStore` |
| 蓝图运行态（地区缓存 / 当前基地） | `store/blueprintStore` | 已完成 |
| 展示用常量（分类顺序/文案/样式/图标约定） | `domain/catalog`、`domain/palette` | 前端自有 |
| 配方卡与一跳配方 | `features/recipe/`（已建） | 已落地 |
| 实体弹窗与互跳 | `features/entity/`（已建） | 已落地 |
| 合成链 / 全部配方 | `features/recipe/chain/` | 下一步 |
| 会话协议（rev 校验、帧解码） | `domain/session.ts` | 会话阶段 |
| 会话状态（连接/播放/倍速） | `store/sessionStore.ts` | 会话阶段 |
| 运行时控制条 | `features/runtime/` | 出现第二个消费者时 |
| 存档库与导入导出 | `features/save/` | 顶栏菜单接入时 |
| 规划工作台 | `pages/plan/` | 计划页 |
| 3D 视口 | `engine/` | 3D 阶段 |

依赖方向：`pages → features → store → domain`，`ui` 可被任意层使用。
体量取向：组件明显变长时按「容器 / 卡片 / 子视图 / 纯函数」拆分；纯逻辑下沉 `domain/`；同一目录不混放纯逻辑与 React 组件。

---

## 十二、服务端目录规划（草案）

```text
crates/aic-sim/src/session/     # SimSession：Arc<CompiledRegion> + SimWorld + 编辑恢复
crates/aic-server/src/routes/   # blueprints / plan / session（catalog 已下线）
```

原则：`aic-sim` 只依赖 `aic-data` 与标准库；会话层不进 `aic-server`，保证 CLI 复用同一套“可编辑世界”。

---

## 十三、当前阶段的不变量（可修订）

1. 前端永不推进 tick。
2. 帧不得脱离 `layout_rev` 使用。
3. 写命令必须经服务端校验后才落盘。
4. 当前内容真值是 `blueprints/`；写入能力落地后，`saves/` 才是唯一持久化真值。
5. 客户端不直接写 `data_dir`。
6. 静态定义只增不改语义，且与前端构建产物同版本。
7. **定义不通过运行期接口传输：跨边界只传 ID 与状态。**
