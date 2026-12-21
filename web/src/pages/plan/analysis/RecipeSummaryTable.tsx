import { GitFork, Undo2 } from 'lucide-react';
import { itemIconUrl } from '@/domain/view/catalogDisplay';
import { BUILDING_MAP, ITEM_MAP } from '@/domain/catalog/data';
import type { ItemMatter } from '@/domain/model/catalog';
import type { RecipeSummary } from '@/domain/model/plan';
import { openEntity, openItemChain } from '@/store/entityNavStore';
import { Badge } from '@/ui/Badge';
import { BuildingIcon } from '@/ui/BuildingIcon';
import { Button } from '@/ui/Button';
import { ScrollArea } from '@/ui/ScrollArea';
import { InlineSupplySwitcher } from './InlineSupplySwitcher';
import { UtilizationBar } from './UtilizationBar';
import {
  formatLogisticsLines,
  formatQuantity,
  itemMatterOf,
  workloadExact,
} from './format';
import {
  DATA_ROW_CLASS,
  TABLE_CLASS,
  TABLE_HEAD_CLASS,
  TH_CELL_CLASS,
} from './tableStyles';

/** 汇总表中以「已有库存」身份展示的一行供给。 */
export interface ExternalSupplyRow {
  itemId: string;
  ratePerMin: number;
  matter: ItemMatter;
}

/** 配方汇总表：按工艺产出、设备台数与供给方式展示当前方案。 */

export function RecipeSummaryTable({
  recipes,
  externalRows,
  targetItems,
  recipeOverrides,
  showLogistics,
  showUtilization,
  showPower,
  onSelectRecipe,
  onToggleExternal,
}: {
  recipes: RecipeSummary[];
  externalRows: ExternalSupplyRow[];
  targetItems: Set<string>;
  recipeOverrides: Record<string, string>;
  showLogistics: boolean;
  showUtilization: boolean;
  showPower: boolean;
  onSelectRecipe: (itemId: string, recipeId: string) => void;
  onToggleExternal: (itemId: string) => void;
}) {
  // 按可见列动态计算最小总宽度，保证任何单元格永不被挤压折行
  const minWidth =
    200 +
    84 +
    (showLogistics ? 76 : 0) +
    176 +
    196 +
    (showUtilization ? 96 : 0) +
    (showPower ? 80 : 0) +
    68;

  const colGroup = (
    <colgroup>
      <col />
      <col className="w-[84px]" />
      {showLogistics && <col className="w-[76px]" />}
      <col className="w-[176px]" />
      <col className="w-[196px]" />
      {showUtilization && <col className="w-[96px]" />}
      {showPower && <col className="w-[80px]" />}
      <col className="w-[68px]" />
    </colgroup>
  );

  return (
    <ScrollArea orientation="both" className="min-h-0 flex-1 bg-card">
      <div style={{ minWidth }} className="w-full bg-card">
        <table className={TABLE_CLASS}>
          {colGroup}
          <thead className={TABLE_HEAD_CLASS}>
            <tr className="h-8">
                <th className={`${TH_CELL_CLASS} pl-4 pr-3`}>产出</th>
                <th className={`${TH_CELL_CLASS} px-3 text-right`}>
                  产速 (/m)
                </th>
                {showLogistics && (
                  <th className={`${TH_CELL_CLASS} px-3 text-right`}>
                    带 / 管
                  </th>
                )}
                <th className={`${TH_CELL_CLASS} px-3`}>工艺 / 供给</th>
                <th className={`${TH_CELL_CLASS} px-3`}>设备 / 阵列用量</th>
                {showUtilization && (
                  <th className={`${TH_CELL_CLASS} px-3`}>满载率</th>
                )}
                {showPower && (
                  <th className={`${TH_CELL_CLASS} px-3 text-right`}>
                    功率
                  </th>
                )}
                <th
                  className={`${TH_CELL_CLASS} pl-3 pr-4 text-right`}
                  aria-label="操作"
                />
              </tr>
          </thead>
          <tbody>
        {recipes.map((rs) => {
          const primaryItemId = rs.primary_output ?? null;
          const primaryItemIds = primaryItemId ? [primaryItemId] : [];
          const primarySet = new Set(primaryItemIds);
          const primaryRate =
            primaryItemIds.length === 0
              ? null
              : rs.outputs
                  .filter(([id]) => primarySet.has(id))
                  .reduce((sum, [, rate]) => sum + rate, 0);
          const matter = primaryItemId ? itemMatterOf(primaryItemId) : null;
          const logistics = formatLogisticsLines(primaryRate, matter);
          const bld = BUILDING_MAP.get(rs.building);
          const unitPower =
            bld && typeof bld.power === 'object' && 'consumer' in bld.power
              ? bld.power.consumer.demand_w
              : 0;
          const equipment =
            rs.workload.kind === 'equipment' ? rs.workload : null;
          const totalPower = unitPower * (equipment?.actual_machines ?? 0);
          const isTarget = primaryItemIds.some((id) => targetItems.has(id));
          const isMaintenance =
            rs.kind === 'formation_maintenance' ||
            (typeof rs.kind === 'object' && 'environment_maintenance' in rs.kind);
          const canToggleExternal =
            primaryItemIds.length > 0 &&
            !isTarget &&
            !isMaintenance &&
            rs.kind !== 'extraction';
          const primaryName = primaryItemIds.length > 0
            ? primaryItemIds
                .map((id) => ITEM_MAP.get(id)?.name ?? id)
                .join(' / ')
            : rs.recipe_name;
          const secondaryCount = rs.outputs.filter(
            ([id]) => !primarySet.has(id),
          ).length;

          return (
            <tr
              key={rs.recipe}
              className={DATA_ROW_CLASS}
            >
              <td className="h-9 overflow-hidden whitespace-nowrap py-0 pl-4 pr-3">
                {primaryItemId ? (
                  <div className="flex min-w-0 items-center gap-2">
                    <img
                      src={itemIconUrl(primaryItemId)}
                      alt=""
                      className="h-4.5 w-4.5 shrink-0 object-contain"
                    />
                    <button
                      type="button"
                      title={primaryName}
                      onClick={() =>
                        openEntity({ kind: 'item', id: primaryItemId })
                      }
                      className="min-w-0 truncate font-medium text-foreground hover:underline cursor-pointer"
                    >
                      {primaryName}
                    </button>
                    {isTarget && <Badge variant="default">目标</Badge>}
                    {rs.kind === 'extraction' && (
                      <Badge variant="success">采集</Badge>
                    )}
                    {secondaryCount > 0 && (
                      <Badge variant="secondary">
                        +{secondaryCount} 副产
                      </Badge>
                    )}
                  </div>
                ) : (
                  <div className="flex min-w-0 items-center gap-2">
                    <BuildingIcon
                      buildingId={rs.building}
                      alt={rs.building_name}
                      className="h-4.5 w-4.5 shrink-0 object-contain"
                    />
                    <button
                      type="button"
                      title={rs.recipe_name}
                      onClick={() =>
                        openEntity({ kind: 'recipe', id: rs.recipe })
                      }
                      className="min-w-0 truncate text-left font-medium text-foreground hover:underline cursor-pointer"
                    >
                      {rs.recipe_name}
                    </button>
                    <Badge variant="environment">
                      {rs.kind === 'formation_maintenance' ? '阵列' : '环境'}
                    </Badge>
                  </div>
                )}
              </td>

              <td className="font-mono h-9 whitespace-nowrap px-3 py-0 text-right font-medium text-foreground">
                {primaryRate !== null ? formatQuantity(primaryRate) : '—'}
              </td>

              {showLogistics && (
                <td className="font-mono h-9 whitespace-nowrap px-3 py-0 text-right text-muted-foreground">
                  {logistics ?? '—'}
                </td>
              )}

              <td className="h-9 overflow-hidden whitespace-nowrap px-3 py-0">
                {primaryItemId && !isMaintenance ? (
                  <InlineSupplySwitcher
                    itemId={primaryItemId}
                    currentRecipeId={rs.recipe}
                    currentRecipeName={rs.recipe_name}
                    isExternal={false}
                    canToggleExternal={canToggleExternal}
                    onSelectRecipe={onSelectRecipe}
                    onToggleExternal={onToggleExternal}
                  />
                ) : (
                  <button
                    type="button"
                    title={rs.recipe_name}
                    onClick={() =>
                      openEntity({ kind: 'recipe', id: rs.recipe })
                    }
                    className="block max-w-full truncate text-left text-foreground hover:underline cursor-pointer"
                  >
                    {rs.recipe_name}
                  </button>
                )}
              </td>

              <td className="h-9 overflow-hidden whitespace-nowrap px-3 py-0">
                <div className="flex min-w-0 items-center gap-1.5">
                  <BuildingIcon
                    buildingId={rs.building}
                    alt={rs.building_name}
                    className="h-4 w-4 shrink-0 object-contain"
                  />
                  <button
                    type="button"
                    title={rs.building_name}
                    onClick={() =>
                      openEntity({ kind: 'building', id: rs.building })
                    }
                    className="min-w-0 flex-1 truncate text-left text-foreground hover:underline cursor-pointer"
                  >
                    {rs.building_name}
                  </button>
                  <span className="font-mono flex shrink-0 items-baseline gap-1 text-foreground">
                    {rs.workload.kind === 'equipment' ? (
                      <>
                        <span>{formatQuantity(rs.workload.exact_machines)}</span>
                        <span className="text-3xs text-muted-foreground">
                          /{rs.workload.actual_machines}台
                        </span>
                      </>
                    ) : (
                      <>
                        <span>{formatQuantity(rs.workload.exact_cells)}</span>
                        <span className="text-3xs text-muted-foreground">
                          格 / {rs.workload.discrete_belts}带
                        </span>
                      </>
                    )}
                  </span>
                </div>
              </td>

              {showUtilization && (
                <td className="h-9 whitespace-nowrap py-0 pl-3 pr-4">
                  <UtilizationBar
                    exact={workloadExact(rs.workload)}
                    actual={
                      rs.workload.kind === 'equipment'
                        ? rs.workload.actual_machines
                        : rs.workload.discrete_belts * 5
                    }
                  />
                </td>
              )}

              {showPower && (
                <td className="font-mono h-9 whitespace-nowrap px-3 py-0 text-right text-muted-foreground">
                  {totalPower > 0 ? totalPower.toLocaleString() : '0'}
                </td>
              )}

              <td className="h-9 whitespace-nowrap py-0 pl-3 pr-4 text-right">
                {primaryItemId && (
                  <Button
                    size="icon-sm"
                    variant="ghost"
                    title="查看合成树"
                    aria-label="查看合成树"
                    onClick={() =>
                      openItemChain(primaryItemId, recipeOverrides)
                    }
                  >
                    <GitFork className="h-3.5 w-3.5" />
                  </Button>
                )}
              </td>
            </tr>
          );
        })}

        {/* 已有库存供给行：原地保留并展示所需速率，支持在工艺列改选配方或右侧一键撤销 */}
        {externalRows.map((row) => {
          const logistics = formatLogisticsLines(row.ratePerMin, row.matter);
          const itemName = ITEM_MAP.get(row.itemId)?.name ?? row.itemId;
          return (
            <tr
              key={`ext-${row.itemId}`}
              className="h-9 bg-amber-50/35 transition-colors hover:bg-amber-50/65"
            >
              <td className="h-9 overflow-hidden whitespace-nowrap py-0 pl-4 pr-3">
                <div className="flex min-w-0 items-center gap-2">
                  <img
                    src={itemIconUrl(row.itemId)}
                    alt=""
                    className="h-4.5 w-4.5 shrink-0 object-contain"
                  />
                  <button
                    type="button"
                    title={itemName}
                    onClick={() =>
                      openEntity({ kind: 'item', id: row.itemId })
                    }
                    className="min-w-0 truncate font-medium text-foreground hover:underline cursor-pointer"
                  >
                    {itemName}
                  </button>
                  <Badge variant="warning">已有库存</Badge>
                </div>
              </td>

              <td className="font-mono h-9 whitespace-nowrap px-3 py-0 text-right font-medium text-foreground">
                {row.ratePerMin > 0 ? formatQuantity(row.ratePerMin) : '0'}
              </td>

              {showLogistics && (
                <td className="font-mono h-9 whitespace-nowrap px-3 py-0 text-right text-muted-foreground">
                  {logistics ?? '—'}
                </td>
              )}

              <td className="h-9 overflow-hidden whitespace-nowrap px-3 py-0">
                <InlineSupplySwitcher
                  itemId={row.itemId}
                  currentRecipeId={null}
                  currentRecipeName={null}
                  isExternal={true}
                  canToggleExternal={true}
                  onSelectRecipe={onSelectRecipe}
                  onToggleExternal={onToggleExternal}
                />
              </td>

              <td className="h-9 whitespace-nowrap px-3 py-0 text-muted-foreground">
                —
              </td>

              {showUtilization && (
                <td className="h-9 whitespace-nowrap px-3 py-0 text-muted-foreground">
                  —
                </td>
              )}

              {showPower && (
                <td className="font-mono h-9 whitespace-nowrap px-3 py-0 text-right text-muted-foreground">
                  0
                </td>
              )}

              <td className="h-9 whitespace-nowrap py-0 pl-3 pr-4 text-right">
                <div className="inline-flex items-center justify-end gap-0.5">
                  <Button
                    size="icon-sm"
                    variant="ghost"
                    title="查看合成树"
                    aria-label="查看合成树"
                    onClick={() => openItemChain(row.itemId, recipeOverrides)}
                  >
                    <GitFork className="h-3.5 w-3.5" />
                  </Button>
                  <Button
                    size="icon-sm"
                    variant="ghost"
                    title="取消已有库存，恢复展开上游"
                    aria-label="取消已有库存"
                    onClick={() => onToggleExternal(row.itemId)}
                  >
                    <Undo2 className="h-3.5 w-3.5" />
                  </Button>
                </div>
              </td>
            </tr>
          );
        })}
          </tbody>
        </table>
      </div>
    </ScrollArea>
  );
}
