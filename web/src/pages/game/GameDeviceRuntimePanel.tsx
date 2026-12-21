/**
 * 游戏设备侧栏「运行」页签：状态、通道进度、激活状态与输入/输出缓存。
 *
 * 运行态来自服务端随帧下发的 `inspected_device`；静态定义用于判断设备是否需要
 * 显示共享缓存、运行通道和激活信息，避免给物流件等无加工流程的建筑展示空模块。
 */

import { Boxes, CircleSlash, TriangleAlert } from 'lucide-react';
import {
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
  type ReactNode,
} from 'react';
import { ITEM_MAP, RECIPE_INDEX } from '@/domain/catalog/data';
import {
  outputSlotLabel,
  parseOptionalNumberInput,
} from '@/domain/view/deviceConfig';
import {
  canConfigureExternalSupply,
  type ResolvedBaseLayout,
  type ResolvedBuilding,
} from '@/domain/layout/geometry';
import {
  SIM_TICKS_PER_SEC,
  type ChannelHaltReason,
  type ChannelProgressFrame,
  type DeviceEnvironmentFrame,
  type MachineRuntimeDetail,
  type LogisticsRuntimeDetail,
  type LogisticsNodeKind,
  type SlotItemFrame,
} from '@/domain/model/game';
import {
  amountPerMin,
  environmentKindLabel,
  recipesForBuilding,
} from '@/domain/production/recipes';
import { logisticsChannelItemDisplay } from '@/domain/view/logisticsDisplay';
import { sampleSimElapsedTicks } from '@/store/simBuffer';
import { modeZh } from '@/domain/view/palette';
import type {
  AdmissionSpec,
  BuildingRole,
  PortKind,
  PowerProfile,
} from '@/domain/model/catalog';
import { ItemChip } from '@/features/recipe/ItemChip';
import { RecipeOutcomeList } from '@/features/recipe/RecipeOutcomeList';
import { openEntity } from '@/store/entityNavStore';
import { useGameStore } from '@/store/gameStore';
import { Badge } from '@/ui/Badge';
import { Button } from '@/ui/Button';
import { Select, type SelectOption } from '@/ui/Select';
import { ScrollArea } from '@/ui/ScrollArea';
import { Section } from '@/ui/Section';
import { GameEmptySlot, GameItemSlot } from './GameItemSlot';


/** 打开物品图鉴。 */
function openItem(itemId: string): void {
  openEntity({ kind: 'item', id: itemId });
}

/** 判断设备是否有可展示的加工/发电通道。 */
function hasChannelRole(role: BuildingRole): boolean {
  if (typeof role === 'string') {
    return (
      role === 'environment_emitter' ||
      role === 'formation_emitter' ||
      role === 'rebuilding_supply'
    );
  }
  return 'machine' in role || 'reactor' in role || 'thermal_generator' in role;
}

/** 判断设备是否把输入缓存作为共享缓存展示（反应池、储存箱、储罐、暗管）。 */
function usesSharedBuffer(role: BuildingRole): boolean {
  if (typeof role !== 'object') return false;
  if ('reactor' in role || 'conduit' in role) return true;
  if ('warehouse' in role) {
    const warehouse = role.warehouse;
    return (
      typeof warehouse === 'object' &&
      ('stash' in warehouse || 'tank' in warehouse)
    );
  }
  return false;
}

/** 各缓存池的总槽位数；未知时返回 undefined，仅展示已占用槽位。 */
function getBufferSlotCounts(building: ResolvedBuilding): {
  input?: number;
  output?: number;
  shared?: number;
} {
  const role = building.def.role;
  if (role === 'rebuilding_supply') return { input: 3 };
  if (typeof role !== 'object') return {};
  if ('machine' in role) {
    const layout = role.machine.slot_layouts.find(
      (entry) => entry.mode === building.mode,
    );
    if (!layout) return {};
    return {
      input: layout.input.solid + layout.input.fluid,
      output: layout.output.solid + layout.output.fluid,
    };
  }
  if ('reactor' in role) {
    return { shared: role.reactor.shared_slots };
  }
  if ('thermal_generator' in role) {
    return { input: 1 };
  }
  if ('warehouse' in role) {
    const warehouse = role.warehouse;
    if (typeof warehouse === 'object') {
      if ('stash' in warehouse) return { shared: warehouse.stash.slot_count };
      if ('tank' in warehouse) return { shared: 1 };
    }
    return {};
  }
  if ('conduit' in role) {
    return { shared: 1 };
  }
  return {};
}

/** 判断该设备是否有可显示的启停开关。 */
function canDisableDevice(power: PowerProfile): boolean {
  return (
    power === 'switchable_passive' ||
    power === 'generator' ||
    (typeof power === 'object' && 'consumer' in power)
  );
}

/** 判断建筑是否为仓库取货口。 */
function isUnloaderRole(role: BuildingRole): boolean {
  return (
    typeof role === 'object' &&
    'warehouse' in role &&
    role.warehouse === 'unloader'
  );
}

/** 获取物流准入口的静态配置规格。 */
function getAdmissionSpec(role: BuildingRole): AdmissionSpec | null {
  if (typeof role === 'object' && 'logistics' in role) {
    return role.logistics.admission ?? null;
  }
  return null;
}

/** 判断建筑是否为物流准入口。 */
function isAdmissionRole(role: BuildingRole): boolean {
  return (
    typeof role === 'object' &&
    'logistics' in role &&
    role.logistics.kind === 'admission'
  );
}

/** 当前配置字段：可选项用下拉框，布尔项用开关，数值项用只读输入框。 */
type ConfigField =
  | {
      kind: 'select';
      key: string;
      label: string;
      value: string;
      options: SelectOption[];
    }
  | { kind: 'switch'; key: string; label: string; checked: boolean }
  | {
      kind: 'number';
      key: string;
      label: string;
      /** `undefined` 表示该功能未启用。 */
      value: number | undefined;
      placeholder?: string;
      suffix?: string;
      min?: number;
      max?: number;
      step?: number;
    };

/** 按端口形态生成可选物品列表。 */
function itemOptionsForPortKind(kind: PortKind): SelectOption[] {
  const options: SelectOption[] = [{ value: '', label: '未选择' }];
  for (const item of ITEM_MAP.values()) {
    const solid = item.matter === 'solid';
    if (kind === 'belt' ? !solid : solid) continue;
    options.push({ value: item.id, label: item.name });
  }
  return options;
}

/** 当前值不在候选列表中时补一个选项，保证只读展示不会丢失已选值。 */
function withCurrentOption(
  options: SelectOption[],
  value: string,
): SelectOption[] {
  if (!value || options.some((option) => option.value === value)) {
    return options;
  }
  return [...options, { value, label: ITEM_MAP.get(value)?.name ?? value }];
}

/** 判断建筑是否为暗管入口。 */
function isConduitInletRole(role: BuildingRole): boolean {
  return (
    typeof role === 'object' &&
    'conduit' in role &&
    role.conduit.flow === 'inlet'
  );
}

/** 把设备当前的可选配置整理为下拉框、开关与数值框字段。 */
function buildConfigFields(
  building: ResolvedBuilding,
  layout: ResolvedBaseLayout,
): ConfigField[] {
  const placement = building.placement;
  const role = building.def.role;
  const fields: ConfigField[] = [];
  if (building.def.modes.length > 1) {
    fields.push({
      kind: 'select',
      key: 'mode',
      label: '运行模式',
      value: building.mode,
      options: building.def.modes.map((mode) => ({
        value: mode,
        label: `${modeZh(mode)}模式`,
      })),
    });
  }

  const unloader = isUnloaderRole(role);
  const admission = isAdmissionRole(role);
  const admissionChannel =
    typeof role === 'object' && 'logistics' in role
      ? role.logistics.channel
      : null;

  if (placement.item !== undefined || unloader || admission) {
    const value = placement.item ?? '';
    const portKind: PortKind = unloader
      ? 'belt'
      : (admissionChannel ?? 'belt');
    fields.push({
      kind: 'select',
      key: 'item',
      label: unloader ? '出货物品' : '过滤物品',
      value,
      options: withCurrentOption(itemOptionsForPortKind(portKind), value),
    });
  }

  const outputSlots = Array.from(
    new Set(
      building.ports
        .filter((port) => port.flow === 'output' && port.slot)
        .map((port) => port.slot!),
    ),
  );
  for (const slot of outputSlots) {
    const portKind =
      building.ports.find(
        (port) => port.flow === 'output' && port.slot === slot,
      )?.kind ?? 'belt';
    const value = placement.outputs?.[slot] ?? '';
    fields.push({
      kind: 'select',
      key: `output-${slot}`,
      label: outputSlotLabel(slot),
      value,
      options: withCurrentOption(itemOptionsForPortKind(portKind), value),
    });
  }

  if (
    typeof role === 'object' &&
    'reactor' in role &&
    role.reactor.auto_clear_blocked_channels !== null
  ) {
    fields.push({
      kind: 'switch',
      key: 'auto_clear',
      label: '自动清槽',
      checked: Boolean(placement.auto_clear),
    });
  }
  if (
    typeof role === 'object' &&
    'warehouse' in role &&
    typeof role.warehouse === 'object' &&
    'stash' in role.warehouse
  ) {
    fields.push({
      kind: 'switch',
      key: 'storage_mode',
      label: '仓储模式',
      checked: Boolean(placement.storage_mode),
    });
  }

  const admissionSpec = getAdmissionSpec(role);
  const itemSelected = admission && placement.item !== undefined;
  if (itemSelected) {
    fields.push({
      kind: 'number',
      key: 'rate',
      label: '限速通行',
      value: placement.rate,
      placeholder: '未启用',
      suffix: '/min',
      min: admissionSpec?.min_rate_per_min,
      max: admissionSpec?.max_rate_per_min,
      step: admissionSpec?.rate_step_per_min,
    });
  }
  if (itemSelected && admissionSpec?.supports_limit) {
    fields.push({
      kind: 'number',
      key: 'limit',
      label: '定量通行',
      value: placement.limit,
      placeholder: '未启用',
      suffix: '件',
      min: 1,
      step: 1,
    });
  }
  if (canConfigureExternalSupply(layout, building)) {
    const value = placement.source ?? '';
    const portKind: PortKind = admission
      ? (admissionChannel ?? 'belt')
      : 'pipe';
    fields.push({
      kind: 'select',
      key: 'source',
      label: '外部供料',
      value,
      options: withCurrentOption(itemOptionsForPortKind(portKind), value),
    });
  }
  if (placement.sink || isConduitInletRole(role)) {
    fields.push({
      kind: 'switch',
      key: 'sink',
      label: '外部排污',
      checked: Boolean(placement.sink),
    });
  }

  const formationSlots = Array.from(
    new Set(
      building.def.ranges.flatMap((range) =>
        typeof range.effect === 'object' && 'formation_zone' in range.effect
          ? [range.effect.formation_zone.slot]
          : [],
      ),
    ),
  ).sort((a, b) => a - b);
  for (const slot of formationSlots) {
    fields.push({
      kind: 'select',
      key: `formation-${slot}`,
      label: formationSlots.length > 1 ? `阵列 ${slot + 1}` : '阵列类型',
      value: placement.formations?.[slot] ?? 'light',
      options: [
        { value: 'light', label: '明' },
        { value: 'dark', label: '晦' },
      ],
    });
  }

  return fields;
}

/** 选项不超过这个数量时使用分段按钮组，避免下拉框在少量选项时显得笨重。 */
const MAX_OPTIONS_FOR_BUTTON_GROUP = 3;

/** 配置行共用两列网格，让下拉框、分段按钮与数值输入的控件区宽度一致。 */
const CONFIG_ROW_CLASS =
  'grid min-h-6 grid-cols-[5.5rem_minmax(0,1fr)] items-center gap-2';
const CONFIG_LABEL_CLASS =
  'min-w-0 truncate text-3xs leading-none text-muted-foreground';

/** 可清空的数值配置输入：空输入在控件状态中就是 `undefined`。 */
function OptionalNumberConfigInput({
  value,
  placeholder,
  suffix,
  label,
  min,
  max,
  step,
}: {
  value: number | undefined;
  placeholder?: string;
  suffix?: string;
  label: string;
  min?: number;
  max?: number;
  step?: number;
}) {
  const [draft, setDraft] = useState<number | undefined>(value);

  useEffect(() => {
    setDraft(value);
  }, [value]);

  return (
    <span className="relative block min-w-0">
      <input
        type="number"
        aria-label={label}
        min={min}
        max={max}
        step={step}
        value={draft ?? ''}
        placeholder={placeholder}
        onChange={(event) => {
          setDraft(parseOptionalNumberInput(event.currentTarget.value));
        }}
        className="h-6 w-full rounded-[2px] border border-border bg-card py-0 pr-9 pl-2 text-left font-mono text-3xs text-foreground [appearance:textfield] [&::-webkit-inner-spin-button]:appearance-none [&::-webkit-outer-spin-button]:appearance-none"
      />
      {suffix && (
        <span className="pointer-events-none absolute inset-y-0 right-2 flex items-center text-3xs text-muted-foreground">
          {suffix}
        </span>
      )}
    </span>
  );
}

/** 单行配置控件：标签在左，右侧是只读的分段按钮组/下拉框/开关或可编辑数值框。 */
function ConfigFieldRow({ field }: { field: ConfigField }) {
  if (field.kind === 'switch') {
    return (
      <div className={CONFIG_ROW_CLASS}>
        <span className={CONFIG_LABEL_CLASS}>{field.label}</span>
        <span className="justify-self-end">
          <ReadonlySwitch
            checked={field.checked}
            label={`${field.label}（当前仅显示）`}
          />
        </span>
      </div>
    );
  }
  if (field.kind === 'number') {
    return (
      <div className={CONFIG_ROW_CLASS}>
        <span className={CONFIG_LABEL_CLASS}>{field.label}</span>
        <OptionalNumberConfigInput
          value={field.value}
          placeholder={field.placeholder}
          suffix={field.suffix}
          label={field.label}
          min={field.min}
          max={field.max}
          step={field.step}
        />
      </div>
    );
  }
  if (field.options.length <= MAX_OPTIONS_FOR_BUTTON_GROUP) {
    return (
      <div className={CONFIG_ROW_CLASS}>
        <span className={CONFIG_LABEL_CLASS}>{field.label}</span>
        <div
          role="radiogroup"
          aria-label={field.label}
          aria-disabled="true"
          title="控制将在后续版本开放"
          className="inline-flex w-full min-w-0 overflow-hidden rounded-[2px] border border-border"
        >
          {field.options.map((option) => {
            const selected = option.value === field.value;
            return (
              <button
                key={option.value}
                type="button"
                role="radio"
                aria-checked={selected}
                disabled
                className={`inline-flex h-6 min-w-0 flex-1 items-center justify-center border-l border-border px-2 text-3xs leading-none whitespace-nowrap first:border-l-0 disabled:cursor-not-allowed ${
                  selected
                    ? 'bg-foreground font-semibold text-card'
                    : 'bg-card text-muted-foreground'
                }`}
              >
                {option.label}
              </button>
            );
          })}
        </div>
      </div>
    );
  }
  return (
    <div className={CONFIG_ROW_CLASS}>
      <span className={CONFIG_LABEL_CLASS}>{field.label}</span>
      <Select
        value={field.value}
        options={field.options}
        onValueChange={() => undefined}
        disabled
        className="h-6 w-full min-w-0 text-3xs"
      />
    </div>
  );
}

/** 只显示当前状态的开关（控制将在后续版本开放）。 */
function ReadonlySwitch({
  checked,
  label = '设备启停（当前仅显示）',
}: {
  checked: boolean;
  label?: string;
}) {
  return (
    <span
      role="switch"
      aria-checked={checked}
      aria-label={label}
      aria-disabled="true"
      title="控制将在后续版本开放"
      className="inline-flex h-6 w-7 shrink-0 items-center"
    >
      <span
        className={`relative inline-flex h-4 w-7 items-center rounded-full border transition-colors ${
          checked
            ? 'border-foreground/40 bg-foreground'
            : 'border-border bg-muted'
        }`}
      >
        <span
          className={`block h-3 w-3 rounded-full bg-card transition-transform ${
            checked ? 'translate-x-3.5' : 'translate-x-0.5'
          }`}
        />
      </span>
    </span>
  );
}

/** 把拍数格式化为玩家可读的秒数。 */
function formatTicks(ticks: number): string {
  const secs = ticks / SIM_TICKS_PER_SEC;
  if (secs >= 60) {
    const minutes = Math.floor(secs / 60);
    const rest = Math.round(secs % 60);
    return `${minutes} 分 ${rest} 秒`;
  }
  return `${secs.toFixed(1)} 秒`;
}

/** 配方输入/产出的一行。 */
function RecipeIoRow({
  label,
  children,
}: {
  label: string;
  children: ReactNode;
}) {
  return (
    <div className="grid grid-cols-[2.25rem_minmax(0,1fr)] items-start gap-1.5">
      <span className="flex h-6 items-center text-3xs text-muted-foreground">{label}</span>
      <div className="flex min-w-0 flex-wrap items-center gap-1">
        {children}
      </div>
    </div>
  );
}

/** 配方空段占位。 */
function EmptyRecipeValue() {
  return (
    <span className="inline-flex h-6 items-center text-3xs text-muted-foreground/70">
      —
    </span>
  );
}

/** 停滞原因对应的中文状态标签、底栏说明与配色。 */
const HALT_META: Record<
  ChannelHaltReason,
  { label: string; detail: string; textClass: string; barClass: string }
> = {
  disabled: {
    label: '已关闭',
    detail: '设备已手动关闭',
    textClass: 'text-muted-foreground',
    barClass: 'bg-muted-foreground/30',
  },
  unpowered: {
    label: '未供电',
    detail: '缺少供电，等待恢复',
    textClass: 'text-destructive',
    barClass: 'bg-destructive/50',
  },
  output_blocked: {
    label: '输出阻塞',
    detail: '加工完成，等待输出',
    textClass: 'text-amber-700',
    barClass: 'bg-amber-500',
  },
  missing_activation: {
    label: '未激活',
    detail: '等待激活供料',
    textClass: 'text-amber-700',
    barClass: 'bg-amber-500/60',
  },
  missing_environment: {
    label: '环境未满足',
    detail: '所需环境未生效',
    textClass: 'text-violet-700',
    barClass: 'bg-violet-500/55',
  },
  missing_inputs: {
    label: '原材料缺失',
    detail: '等待原材料补足',
    textClass: 'text-destructive',
    barClass: 'bg-destructive/45',
  },
};

/** 单条运行通道：配方输入产出、可插值进度条、精确停滞诊断与缺料高亮。 */
export function ChannelProgressRow({
  channel,
  interpolate,
}: {
  channel: ChannelProgressFrame;
  interpolate: boolean;
}) {
  const recipe = RECIPE_INDEX.byId.get(channel.recipe);
  const maintenanceEnv =
    recipe &&
    typeof recipe.kind === 'object' &&
    'environment_maintenance' in recipe.kind
      ? recipe.kind.environment_maintenance.environment
      : null;
  const isFormationMaintenance = recipe?.kind === 'formation_maintenance';
  const emission = maintenanceEnv
    ? environmentKindLabel(maintenanceEnv)
    : isFormationMaintenance
      ? '明晦阵列'
      : null;
  const emissionRowLabel = isFormationMaintenance ? '阵列' : '环境';
  const halt = channel.halt ?? null;
  const haltMeta = halt ? HALT_META[halt] : null;
  const missingInputs = new Set(channel.missing_inputs ?? []);
  const total = Math.max(1, channel.total_ticks);
  const live = interpolate && halt === null;
  const initialRemaining = live
    ? Math.max(
        0,
        channel.remaining_ticks - sampleSimElapsedTicks(performance.now()),
      )
    : Math.max(0, Math.min(total, channel.remaining_ticks));
  const initialProgress =
    halt === 'output_blocked' || (halt === null && initialRemaining === 0)
      ? 1
      : Math.min(1, Math.max(0, (total - initialRemaining) / total));
  const percent = Math.round(initialProgress * 100);
  const barRef = useRef<HTMLDivElement>(null);
  const percentHostRef = useRef<HTMLSpanElement>(null);
  const remainingHostRef = useRef<HTMLSpanElement>(null);

  // 百分比与剩余时间由 rAF 高频更新：React 只拥有空的 span 宿主，
  // 文本节点完全由本 effect 创建和改写，避免 textContent 替换 React 子节点后
  // React 删除旧节点时触发 `removeChild` NotFoundError。
  useLayoutEffect(() => {
    const percentHost = percentHostRef.current;
    const remainingHost = remainingHostRef.current;
    if (!percentHost || !remainingHost) return;
    const percentNode = document.createTextNode(`${percent}%`);
    const remainingNode = document.createTextNode(
      haltMeta ? haltMeta.detail : `剩余 ${formatTicks(initialRemaining)}`,
    );
    percentHost.replaceChildren(percentNode);
    remainingHost.replaceChildren(remainingNode);
    if (!live) {
      return () => {
        percentNode.remove();
        remainingNode.remove();
      };
    }

    let frame = 0;
    const update = () => {
      const elapsed = sampleSimElapsedTicks(performance.now());
      const remaining = Math.max(0, channel.remaining_ticks - elapsed);
      const progress = Math.min(1, Math.max(0, (total - remaining) / total));
      if (barRef.current) {
        barRef.current.style.width = `${progress * 100}%`;
      }
      percentNode.data = `${Math.round(progress * 100)}%`;
      remainingNode.data = `剩余 ${formatTicks(remaining)}`;
      frame = requestAnimationFrame(update);
    };
    frame = requestAnimationFrame(update);
    return () => {
      cancelAnimationFrame(frame);
      percentNode.remove();
      remainingNode.remove();
    };
  }, [channel, haltMeta, initialRemaining, live, percent, total]);

  return (
    <div className="border border-border bg-background/60 px-2 py-2">
      <div className="flex min-h-6 items-center justify-between gap-2">
        {recipe ? (
          <button
            type="button"
            title="查看配方"
            onClick={(event) => {
              event.stopPropagation();
              openEntity({ kind: 'recipe', id: recipe.id });
            }}
            className="min-w-0 truncate text-left text-xs font-medium text-foreground underline-offset-2 hover:underline cursor-pointer"
          >
            {recipe.name}
          </button>
        ) : (
          <span className="min-w-0 truncate text-xs font-medium text-foreground">
            {channel.recipe}
          </span>
        )}
        <span
          ref={percentHostRef}
          className={
            haltMeta
              ? `shrink-0 text-3xs font-medium leading-none ${haltMeta.textClass}`
              : 'font-mono shrink-0 text-3xs leading-none text-muted-foreground'
          }
        />
      </div>
      {recipe && (
        <div className="mt-1.5 space-y-1 border-t border-border/60 pt-1.5">
          {emission ? (
            <>
              <RecipeIoRow label="激活">
                {recipe.inputs.length > 0 ? (
                  recipe.inputs.map((input) => (
                    <ItemChip
                      key={`act-${input.item}`}
                      itemId={input.item}
                      item={ITEM_MAP.get(input.item)}
                      amount={input.amount}
                      perMin={amountPerMin(recipe, input.amount)}
                      trailing="rate"
                      tone={
                        missingInputs.has(input.item) ? 'missing' : 'activation'
                      }
                      onPick={openItem}
                    />
                  ))
                ) : (
                  <EmptyRecipeValue />
                )}
              </RecipeIoRow>
              <RecipeIoRow label={emissionRowLabel}>
                <Badge
                  variant={isFormationMaintenance ? 'formation' : 'environment'}
                  className="px-1.5 py-0 text-3xs"
                >
                  {emission}
                </Badge>
              </RecipeIoRow>
            </>
          ) : (
            <>
              <RecipeIoRow label="输入">
                {recipe.inputs.length > 0 ||
                recipe.activation_inputs.length > 0 ? (
                  <>
                    {recipe.inputs.map((input) => (
                      <ItemChip
                        key={`in-${input.item}`}
                        itemId={input.item}
                        item={ITEM_MAP.get(input.item)}
                        amount={input.amount}
                        perMin={amountPerMin(recipe, input.amount)}
                        tone={
                          missingInputs.has(input.item) ? 'missing' : 'input'
                        }
                        onPick={openItem}
                      />
                    ))}
                    {recipe.activation_inputs.map((input) => (
                      <ItemChip
                        key={`act-${input.item}`}
                        itemId={input.item}
                        item={ITEM_MAP.get(input.item)}
                        perMin={input.per_min}
                        trailing="rate"
                        tone={
                          halt === 'missing_activation'
                            ? 'missing'
                            : 'activation'
                        }
                        prefix="激活"
                        onPick={openItem}
                      />
                    ))}
                  </>
                ) : (
                  <EmptyRecipeValue />
                )}
              </RecipeIoRow>
              <RecipeIoRow label="产出">
                {recipe.outputs.length > 0 ? (
                  <RecipeOutcomeList
                    recipe={recipe}
                    itemMap={ITEM_MAP}
                    onPickItem={openItem}
                  />
                ) : (
                  <EmptyRecipeValue />
                )}
              </RecipeIoRow>
            </>
          )}
        </div>
      )}
      <div className="mt-1.5 h-1.5 overflow-hidden rounded-[1px] bg-muted">
        <div
          ref={barRef}
          className={`h-full ${haltMeta ? haltMeta.barClass : 'bg-signal'}`}
          style={{ width: `${percent}%` }}
        />
      </div>
      <div className="mt-1 flex items-center justify-between gap-2 font-mono text-3xs text-muted-foreground">
        <span ref={remainingHostRef} />
        <span>总时长 {formatTicks(channel.total_ticks)}</span>
      </div>
    </div>
  );
}

/** 输入/输出/共享缓存的物品数量列表。 */
function BufferSection({
  title,
  items,
  slotCount,
}: {
  title: string;
  items: SlotItemFrame[];
  slotCount: number;
}) {
  const emptyCount = Math.max(0, slotCount - items.length);
  return (
    <Section title={title}>
      <div className="flex flex-wrap gap-1.5">
        {items.map((slot) => (
          <GameItemSlot
            key={slot.item}
            itemId={slot.item}
            count={slot.count}
          />
        ))}
        {Array.from({ length: emptyCount }, (_, index) => (
          <GameEmptySlot key={`empty-${index}`} />
        ))}
      </div>
    </Section>
  );
}

/** 设备可受环境影响的类别与当前是否满足，通栏内嵌在运行通道上方，直观表明环境影响配方执行。 */
function EnvironmentStatusRow({
  environments,
}: {
  environments: DeviceEnvironmentFrame[];
}) {
  return (
    <div className="flex w-full gap-1.5">
      {environments.map((environment) => (
        <Badge
          key={environment.kind}
          variant={environment.active ? 'environment' : 'outline'}
          title={environment.active ? '当前满足该环境条件' : '当前未满足该环境条件'}
          className={`min-w-0 flex-1 justify-between gap-1.5 px-2 text-3xs ${
            environment.active
              ? ''
              : 'border-dashed text-muted-foreground'
          }`}
        >
          <span className="flex min-w-0 items-center gap-1.5">
            <span
              className={`h-1.5 w-1.5 shrink-0 rounded-full ${
                environment.active
                  ? 'bg-violet-600'
                  : 'bg-muted-foreground/35'
              }`}
            />
            <span className="truncate">
              {environmentKindLabel(environment.kind)}
            </span>
          </span>
          <span className="shrink-0 font-normal opacity-75">
            {environment.active ? '满足' : '未满足'}
          </span>
        </Badge>
      ))}
    </div>
  );
}

interface GameDeviceRuntimePanelProps {
  building: ResolvedBuilding;
  /** 当前基地布局，用于判断外部供料入口是否贴边且朝向基地内。 */
  layout: ResolvedBaseLayout;
}

/** 把物流节点类别转换为侧栏可读的通道名。 */
function logisticsChannelLabel(kind: LogisticsNodeKind): string {
  switch (kind) {
    case 'connector_ns':
      return '南北通道';
    case 'connector_ew':
      return '东西通道';
    case 'splitter':
      return '分流通道';
    case 'converger':
      return '汇流通道';
    case 'admission':
      return '准入通道';
    case 'belt_segment':
      return '传送带路径';
    case 'pipe_segment':
      return '管道路径';
  }
}

/** 检视失败或对象不支持实时详情时的终态说明，不伪装成仍在加载。 */
function InspectionNotice({
  message,
  retryable,
  onRetry,
}: {
  message: string;
  retryable: boolean;
  onRetry: () => void;
}) {
  return (
    <div className="flex min-h-0 flex-1 flex-col items-center justify-center gap-3 px-5 text-center">
      <span className="flex h-9 w-9 items-center justify-center border border-dashed border-border bg-muted/30 text-muted-foreground">
        {retryable ? (
          <TriangleAlert className="h-4 w-4" />
        ) : (
          <CircleSlash className="h-4 w-4" />
        )}
      </span>
      <p className="text-xs text-muted-foreground">{message}</p>
      <Button type="button" variant="outline" size="sm" onClick={onRetry}>
        重新读取
      </Button>
    </div>
  );
}

/** 8 类 1×1 物流功能件的实时运行视图：逐通道展示当前物品与数量。 */
function LogisticsRuntimeView({
  building,
  layout,
  detail,
}: {
  building: ResolvedBuilding;
  layout: ResolvedBaseLayout;
  detail: LogisticsRuntimeDetail;
}) {
  const configFields = useMemo(
    () => buildConfigFields(building, layout),
    [building, layout],
  );
  const limit = building.placement.limit;
  const configuredItem = building.placement.item ?? building.placement.source ?? null;
  return (
    <ScrollArea className="min-h-0 flex-1">
      <div className="space-y-4 p-3">
        {configFields.length > 0 && (
          <Section title="CONFIG // 当前配置">
            <div className="space-y-1.5">
              {configFields.map((field) => (
                <ConfigFieldRow key={field.key} field={field} />
              ))}
            </div>
          </Section>
        )}

        <Section title="LOGISTICS // 物流通道">
          <div className="space-y-2">
            {detail.channels.map((channel) => {
              const display = logisticsChannelItemDisplay(channel, configuredItem);
              const showTotal =
                channel.kind === 'admission' && channel.total_passed !== undefined;
              return (
                <div
                  key={channel.kind}
                  className="border border-border bg-background/60 px-2.5 py-2"
                >
                  <div className="flex h-12 items-center gap-3">
                    <span className="w-16 shrink-0 text-xs font-medium text-foreground">
                      {logisticsChannelLabel(channel.kind)}
                    </span>
                    {display.itemId ? (
                      <GameItemSlot itemId={display.itemId} count={display.count} />
                    ) : (
                      <GameEmptySlot />
                    )}
                  </div>
                  {showTotal && (
                    <div className="mt-1.5 border-t border-border/70 pt-1.5 text-2xs text-muted-foreground">
                      定量通行累计 {channel.total_passed}
                      {limit !== undefined ? ` / ${limit}` : ''} 件
                    </div>
                  )}
                </div>
              );
            })}
          </div>
        </Section>
      </div>
    </ScrollArea>
  );
}

/** 设备「运行」页签。 */
export function GameDeviceRuntimePanel({
  building,
  layout,
}: GameDeviceRuntimePanelProps) {
  const inspection = useGameStore((s) => s.inspection);
  const setInspect = useGameStore((s) => s.setInspect);
  const configFields = useMemo(
    () => buildConfigFields(building, layout),
    [building, layout],
  );
  const target: [number, number] = [building.x, building.y];
  const sameTarget = (pos: readonly [number, number]) =>
    pos[0] === target[0] && pos[1] === target[1];
  const retry = () => setInspect(target);

  if (inspection.status === 'error' && sameTarget(inspection.pos)) {
    return (
      <InspectionNotice
        message={inspection.message}
        retryable
        onRetry={retry}
      />
    );
  }
  if (inspection.status === 'unsupported' && sameTarget(inspection.pos)) {
    return (
      <InspectionNotice
        message={inspection.message}
        retryable
        onRetry={retry}
      />
    );
  }
  if (
    inspection.status === 'ready' &&
    sameTarget(inspection.pos)
  ) {
    if (inspection.detail.kind !== building.def.id) {
      return (
        <InspectionNotice
          message="收到的设备运行状态与当前选中对象不一致，请重试"
          retryable
          onRetry={retry}
        />
      );
    }
    if (inspection.detail.detail_kind === 'logistics') {
      return (
        <LogisticsRuntimeView
          building={building}
          layout={layout}
          detail={inspection.detail}
        />
      );
    }
  }
  const detail: MachineRuntimeDetail | null =
    inspection.status === 'ready' &&
    sameTarget(inspection.pos) &&
    inspection.detail.detail_kind === 'device' &&
    inspection.detail.kind === building.def.id
      ? inspection.detail
      : null;
  if (!detail) {
    return (
      <div className="flex min-h-0 flex-1 flex-col items-center justify-center gap-2 px-5 text-center">
        <span className="flex h-9 w-9 items-center justify-center border border-dashed border-border bg-muted/30 text-muted-foreground">
          <Boxes className="h-4 w-4" />
        </span>
        <p className="text-xs text-muted-foreground">正在读取设备运行状态…</p>
      </div>
    );
  }

  const role = building.def.role;
  const recipes = recipesForBuilding(RECIPE_INDEX, building.def.id, building.mode);
  const activationInputs = Array.from(
    new Map(
      recipes.flatMap((recipe) =>
        recipe.activation_inputs.map(
          (input) => [`${input.item}:${input.per_min}`, input] as const,
        ),
      ),
    ).values(),
  );
  const hasActivation = activationInputs.length > 0;
  const channelRole = hasChannelRole(role);
  const sharedBuffer = usesSharedBuffer(role);
  const slotCounts = getBufferSlotCounts(building);
  const inputSlotCount = sharedBuffer
    ? (slotCounts.shared ?? detail.inputs.length)
    : (slotCounts.input ?? detail.inputs.length);
  const outputSlotCount = slotCounts.output ?? detail.outputs.length;
  const showInputs = inputSlotCount > 0 || detail.inputs.length > 0;
  const showOutputs = outputSlotCount > 0 || detail.outputs.length > 0;
  const canToggle = canDisableDevice(building.def.power);

  const showActivationSection =
    hasActivation || detail.activation_speed_per_min !== null;

  return (
    <ScrollArea className="min-h-0 flex-1">
      <div className="space-y-4 p-3">
        {canToggle && (
          <section className="flex items-center justify-between gap-2 border border-border bg-background/60 px-2.5 py-1.5">
            <span className="text-xs font-medium text-foreground">
              设备启用
            </span>
            <ReadonlySwitch
              checked={detail.status !== 'disabled'}
              label="设备启用（当前仅显示）"
            />
          </section>
        )}

        {configFields.length > 0 && (
          <Section title="CONFIG // 当前配置">
            <div className="space-y-1.5">
              {configFields.map((field) => (
                <ConfigFieldRow key={field.key} field={field} />
              ))}
            </div>
          </Section>
        )}

        {channelRole && (
          <Section
            title={
              building.def.role === 'rebuilding_supply'
                ? 'DELIVERY // 周期交付'
                : 'CHANNEL // 运行通道'
            }
          >
            <div className="space-y-1.5">
              {detail.environments.length > 0 && (
                <EnvironmentStatusRow environments={detail.environments} />
              )}
              {detail.channels.length === 0 ? (
                <p className="text-2xs text-muted-foreground">
                  当前没有正在运行的配方。
                </p>
              ) : (
                detail.channels.map((channel, index) => (
                  <ChannelProgressRow
                    key={`${channel.recipe}-${index}`}
                    channel={channel}
                    interpolate={detail.status === 'working'}
                  />
                ))
              )}
            </div>
          </Section>
        )}

        {showActivationSection && (
          <Section
            title="ACTIVATION // 激活"
            trailing={
              <Badge
                variant={detail.activated ? 'success' : 'outline'}
                className="px-1.5 py-0 text-3xs"
              >
                {detail.activated ? '激活中' : '未激活'}
              </Badge>
            }
          >
            <div className="space-y-2 border border-border bg-background/60 px-2.5 py-2">
              {detail.activation_speed_per_min !== null && (
                <div className="flex items-center justify-between gap-2">
                  <span
                    className="text-3xs text-muted-foreground"
                    title="最近 10 秒实际消耗"
                  >
                    激活速度
                  </span>
                  <span className="font-mono text-3xs font-medium text-foreground">
                    {detail.activation_speed_per_min} /min
                  </span>
                </div>
              )}
              {hasActivation && (
                <RecipeIoRow label="激活">
                  {activationInputs.map((input) => (
                    <ItemChip
                      key={`${input.item}:${input.per_min}`}
                      itemId={input.item}
                      item={ITEM_MAP.get(input.item)}
                      perMin={input.per_min}
                      trailing="rate"
                      tone="activation"
                      onPick={openItem}
                    />
                  ))}
                </RecipeIoRow>
              )}
            </div>
          </Section>
        )}

        {showInputs && (
          <BufferSection
            title={sharedBuffer ? 'SHARED // 共享缓存' : 'INPUT // 输入缓存'}
            items={detail.inputs}
            slotCount={inputSlotCount}
          />
        )}

        {showOutputs && (
          <BufferSection
            title="OUTPUT // 输出缓存"
            items={detail.outputs}
            slotCount={outputSlotCount}
          />
        )}
      </div>
    </ScrollArea>
  );
}
