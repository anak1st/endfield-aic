/**
 * 游戏设备侧栏「运行」页签：装配设备启停、当前配置、运行通道、激活状态与输入/输出缓存。
 */

import { Boxes, CircleSlash, TriangleAlert } from 'lucide-react';
import { useMemo, useState } from 'react';
import { ITEM_MAP, RECIPE_INDEX } from '@/domain/catalog/data';
import type {
  ResolvedBaseLayout,
  ResolvedBuilding,
} from '@/domain/layout/geometry';
import type {
  DeviceBufferPool,
  DeviceItemTransferOp,
  LogisticsRuntimeDetail,
  MachineRuntimeDetail,
} from '@/domain/model/game';
import { recipesForBuilding } from '@/domain/production/recipes';
import {
  buildConfigPatchForChange,
  buildDeviceConfigFields,
  canDisableDevice,
  conduitFlowOfRole,
  getBufferSlotCounts,
  hasChannelRole,
  logisticsChannelLabel,
  parseCoordValue,
  usesSharedBuffer,
} from '@/domain/view/deviceRuntime';
import { logisticsChannelItemDisplay } from '@/domain/view/logisticsDisplay';
import { ItemChip } from '@/features/recipe/ItemChip';
import { openEntity } from '@/store/entityNavStore';
import { useGameStore } from '@/store/gameStore';
import { Badge } from '@/ui/Badge';
import { Button } from '@/ui/Button';
import { ScrollArea } from '@/ui/ScrollArea';
import { Section } from '@/ui/Section';
import {
  ChannelProgressRow,
  EnvironmentStatusRow,
  RecipeIoRow,
} from './ChannelProgressRow';
import { DeviceBufferSection } from './DeviceBufferSection';
import { ControlSwitch, DeviceConfigSection } from './DeviceConfigSection';
import { EmptySlot, ItemSlot } from './ItemSlot';
import { RebuildingCountdownSection } from './RebuildingCountdownSection';

function openItem(itemId: string): void {
  openEntity({ kind: 'item', id: itemId });
}

/** 检视失败或对象不支持实时详情时的终态说明。 */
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

/** 1×1 物流功能件的实时运行视图：逐通道展示当前物品与定量计数。 */
function LogisticsRuntimeView({
  building,
  layout,
  detail,
  editing,
  onConfigChange,
}: {
  building: ResolvedBuilding;
  layout: ResolvedBaseLayout;
  detail: LogisticsRuntimeDetail;
  editing: boolean;
  onConfigChange: (
    key: string,
    value: string | boolean | number | undefined,
  ) => Promise<boolean>;
}) {
  const configFields = useMemo(
    () => buildDeviceConfigFields(building, layout, ITEM_MAP),
    [building, layout],
  );
  const limit = building.placement.limit;
  const configuredItem =
    building.placement.item ?? building.placement.source ?? null;

  return (
    <ScrollArea className="min-h-0 flex-1">
      <div className="space-y-4 p-3">
        <DeviceConfigSection
          fields={configFields}
          disabled={editing}
          onChange={onConfigChange}
        />

        <Section title="LOGISTICS // 物流通道">
          <div className="space-y-2">
            {detail.channels.map((channel) => {
              const display = logisticsChannelItemDisplay(
                channel,
                configuredItem,
              );
              const showTotal =
                channel.kind === 'admission' &&
                channel.total_passed !== undefined;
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
                      <ItemSlot itemId={display.itemId} count={display.count} />
                    ) : (
                      <EmptySlot />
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

interface DeviceRuntimePanelProps {
  building: ResolvedBuilding;
  /** 当前基地布局，用于判断外部供料入口是否贴边且朝向基地内。 */
  layout: ResolvedBaseLayout;
}

/** 设备「运行」页签。 */
export function DeviceRuntimePanel({
  building,
  layout,
}: DeviceRuntimePanelProps) {
  const inspection = useGameStore((s) => s.inspection);
  const warehouse = useGameStore((s) => s.warehouse);
  const warehouseCap = useGameStore((s) => s.warehouseCap);
  const setInspect = useGameStore((s) => s.setInspect);
  const setWarehouseOpen = useGameStore((s) => s.setWarehouseOpen);
  const updateBuildingConfig = useGameStore((s) => s.updateBuildingConfig);
  const transferDeviceItem = useGameStore((s) => s.transferDeviceItem);
  const setConduitLink = useGameStore((s) => s.setConduitLink);
  const removeConduitLink = useGameStore((s) => s.removeConduitLink);
  const [editing, setEditing] = useState(false);

  const configFields = useMemo(
    () => buildDeviceConfigFields(building, layout, ITEM_MAP),
    [building, layout],
  );
  const target: [number, number] = [building.x, building.y];
  const sameTarget = (pos: readonly [number, number]) =>
    pos[0] === target[0] && pos[1] === target[1];
  const retry = () => setInspect(target);

  const handleConfigChange = async (
    key: string,
    value: string | boolean | number | undefined,
  ): Promise<boolean> => {
    if (editing) return false;
    setEditing(true);
    try {
      if (key === 'conduit_link') {
        const flow = conduitFlowOfRole(building.def.role);
        if (!flow) return false;
        const raw = typeof value === 'string' ? value : '';
        if (!raw) {
          return await removeConduitLink(target);
        }
        const peer = parseCoordValue(raw);
        if (!peer) return false;
        return await setConduitLink(
          flow === 'inlet'
            ? { inletPos: target, outletPos: peer }
            : { inletPos: peer, outletPos: target },
        );
      }
      const patch = buildConfigPatchForChange(building, key, value);
      if (!patch) return false;
      return await updateBuildingConfig({
        pos: target,
        kind: building.def.id,
        patch,
      });
    } finally {
      setEditing(false);
    }
  };

  const handleToggleEnabled = async (nextEnabled: boolean) => {
    if (editing) return;
    setEditing(true);
    try {
      await updateBuildingConfig({
        pos: target,
        kind: building.def.id,
        patch: { disabled: !nextEnabled },
      });
    } finally {
      setEditing(false);
    }
  };

  const handleBufferTransfer = async (
    pool: DeviceBufferPool,
    op: DeviceItemTransferOp,
  ): Promise<boolean> => {
    if (editing) return false;
    setEditing(true);
    try {
      return await transferDeviceItem({ pos: target, pool, op });
    } finally {
      setEditing(false);
    }
  };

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
  if (inspection.status === 'ready' && sameTarget(inspection.pos)) {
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
          editing={editing}
          onConfigChange={handleConfigChange}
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
  const recipes = recipesForBuilding(
    RECIPE_INDEX,
    building.def.id,
    building.mode,
  );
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
            <ControlSwitch
              checked={!building.disabled}
              label="设备启用"
              disabled={editing}
              onCheckedChange={(next) => {
                void handleToggleEnabled(next);
              }}
            />
          </section>
        )}

        <DeviceConfigSection
          fields={configFields}
          disabled={editing}
          onChange={handleConfigChange}
        />

        {channelRole &&
          (building.def.role === 'rebuilding_supply' ? (
            <RebuildingCountdownSection
              channel={detail.channels[0]}
              inputs={detail.inputs}
            />
          ) : (
            <Section title="CHANNEL // 运行通道">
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
          ))}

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
          <DeviceBufferSection
            key={`${target[0]},${target[1]}:input`}
            title={sharedBuffer ? 'SHARED // 共享缓存' : 'INPUT // 输入缓存'}
            pool="input"
            building={building}
            items={detail.inputs}
            slotCount={inputSlotCount}
            warehouse={warehouse}
            warehouseCap={warehouseCap}
            busy={editing}
            onTransfer={handleBufferTransfer}
            onOpenWarehouse={() => setWarehouseOpen(true)}
          />
        )}

        {showOutputs && (
          <DeviceBufferSection
            key={`${target[0]},${target[1]}:output`}
            title="OUTPUT // 输出缓存"
            pool="output"
            building={building}
            items={detail.outputs}
            slotCount={outputSlotCount}
            warehouse={warehouse}
            warehouseCap={warehouseCap}
            busy={editing}
            onTransfer={handleBufferTransfer}
            onOpenWarehouse={() => setWarehouseOpen(true)}
          />
        )}
      </div>
    </ScrollArea>
  );
}
