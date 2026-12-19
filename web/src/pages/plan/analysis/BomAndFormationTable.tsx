import type { PlanResult } from '@/domain/model/plan';
import { openEntity } from '@/store/entityNavStore';
import { Badge } from '@/ui/Badge';
import { BuildingIcon } from '@/ui/BuildingIcon';
import { ScrollArea } from '@/ui/ScrollArea';
import { UtilizationBar } from './UtilizationBar';
import { formatQuantity } from './format';
import { TableSectionHeading } from './tablePrimitives';
import {
  DATA_ROW_CLASS,
  TABLE_CLASS,
  TABLE_HEAD_CLASS,
  TH_CELL_CLASS,
} from './tableStyles';

/** 设备清单与明晦阵列表。 */

export function BomAndFormationTable({
  plan,
  showExact,
  showLimit,
}: {
  plan: PlanResult;
  showExact: boolean;
  showLimit: boolean;
}) {
  const bomMinWidth =
    200 + (showExact ? 88 : 0) + 84 + 104 + (showLimit ? 88 : 0) + 92;
  const minWidth =
    plan.formation_lanes.length > 0 ? Math.max(bomMinWidth, 680) : bomMinWidth;

  return (
    <ScrollArea orientation="both" className="min-h-0 flex-1 bg-card">
      <div style={{ minWidth }} className="w-full bg-card">
        <TableSectionHeading title="实体设备清单" />
        <table className={TABLE_CLASS}>
        <colgroup>
          <col />
          {showExact && <col className="w-[88px]" />}
          <col className="w-[84px]" />
          <col className="w-[104px]" />
          {showLimit && <col className="w-[88px]" />}
          <col className="w-[92px]" />
        </colgroup>
        <thead className={TABLE_HEAD_CLASS}>
          <tr className="h-8">
            <th className={`${TH_CELL_CLASS} pl-4 pr-3`}>设备</th>
            {showExact && (
              <th className={`${TH_CELL_CLASS} px-3 text-right`}>理论台数</th>
            )}
            <th className={`${TH_CELL_CLASS} px-3 text-right`}>实建台数</th>
            <th className={`${TH_CELL_CLASS} px-3`}>满载率</th>
            {showLimit && (
              <th className={`${TH_CELL_CLASS} px-3 text-right`}>地区上限</th>
            )}
            <th className={`${TH_CELL_CLASS} pl-3 pr-4 text-right`}>功率</th>
          </tr>
        </thead>
        <tbody>
          {plan.bom.map((entry) => (
            <tr
              key={entry.building}
              className={DATA_ROW_CLASS}
            >
              <td className="h-9 overflow-hidden whitespace-nowrap py-0 pl-4 pr-3">
                <div className="flex min-w-0 items-center gap-2">
                  <BuildingIcon
                    buildingId={entry.building}
                    alt={entry.building_name}
                    className="h-4.5 w-4.5 shrink-0 object-contain"
                  />
                  <button
                    type="button"
                    title={entry.building_name}
                    onClick={() =>
                      openEntity({ kind: 'building', id: entry.building })
                    }
                    className="min-w-0 truncate font-medium text-foreground hover:underline cursor-pointer"
                  >
                    {entry.building_name}
                  </button>
                  {entry.at_or_over_limit && (
                    <Badge variant="destructive">触顶</Badge>
                  )}
                </div>
              </td>
              {showExact && (
                <td className="font-mono h-9 whitespace-nowrap px-3 py-0 text-right text-muted-foreground">
                  {formatQuantity(entry.exact_count)}
                </td>
              )}
              <td className="font-mono h-9 whitespace-nowrap px-3 py-0 text-right font-semibold text-foreground">
                {entry.actual_count}
              </td>
              <td className="h-9 whitespace-nowrap px-3 py-0">
                <UtilizationBar
                  exact={entry.exact_count}
                  actual={entry.actual_count}
                  capped={entry.at_or_over_limit}
                />
              </td>
              {showLimit && (
                <td className="font-mono h-9 whitespace-nowrap px-3 py-0 text-right text-muted-foreground">
                  {entry.region_limit !== null
                    ? `≤ ${entry.region_limit}`
                    : '—'}
                </td>
              )}
              <td className="font-mono h-9 whitespace-nowrap py-0 pl-3 pr-4 text-right text-foreground">
                {entry.total_power_usage.toLocaleString()}
              </td>
            </tr>
          ))}
        </tbody>
      </table>

      {plan.formation_lanes.length > 0 && (
        <>
          <TableSectionHeading title="明晦阵列" />
          <table className={TABLE_CLASS}>
            <colgroup>
              <col className="w-[120px]" />
            <col />
            <col className="w-[92px]" />
            <col className="w-[96px]" />
            <col className="w-[104px]" />
            <col className="w-[120px]" />
          </colgroup>
          <thead className={TABLE_HEAD_CLASS}>
            <tr className="h-8">
              <th className={`${TH_CELL_CLASS} pl-4 pr-3`}>阵列</th>
              <th className={`${TH_CELL_CLASS} px-3`}>转化</th>
              <th className={`${TH_CELL_CLASS} px-3 text-right`}>
                净产速 (/m)
              </th>
              <th className={`${TH_CELL_CLASS} px-3 text-right`}>
                含返料带速
              </th>
              <th className={`${TH_CELL_CLASS} px-3 text-right`}>
                理论格 / 整带
              </th>
              <th className={`${TH_CELL_CLASS} pl-3 pr-4 text-right`}>
                阵列区 / 阵列单位
              </th>
            </tr>
          </thead>
          <tbody>
            {plan.formation_lanes.map((lane) => {
              const formulaText = lane.items
                .map((it) => `${it.input_name} → ${it.output_name}`)
                .join('；');
              return (
                <tr
                  key={lane.building}
                  className={DATA_ROW_CLASS}
                >
                  <td className="h-9 overflow-hidden whitespace-nowrap py-0 pl-4 pr-3">
                    <button
                      type="button"
                      onClick={() =>
                        openEntity({ kind: 'building', id: lane.building })
                      }
                      className="cursor-pointer"
                    >
                      <Badge
                        variant="environment"
                        className="hover:border-foreground/50"
                      >
                        {lane.building_name}
                      </Badge>
                    </button>
                  </td>
                  <td
                    title={formulaText}
                    className="h-9 overflow-hidden whitespace-nowrap px-3 py-0 text-muted-foreground"
                  >
                    <div className="truncate">
                      {lane.items.map((it, idx) => (
                        <span key={`${it.input_item}->${it.output_item}`}>
                          {idx > 0 && <span className="mx-1.5">·</span>}
                          <button
                            type="button"
                            onClick={() =>
                              openEntity({ kind: 'item', id: it.input_item })
                            }
                            className="text-foreground hover:underline cursor-pointer"
                          >
                            {it.input_name}
                          </button>
                          <span className="mx-1 text-muted-foreground">→</span>
                          <button
                            type="button"
                            onClick={() =>
                              openEntity({ kind: 'item', id: it.output_item })
                            }
                            className="text-foreground hover:underline cursor-pointer"
                          >
                            {it.output_name}
                          </button>
                        </span>
                      ))}
                    </div>
                  </td>
                  <td className="font-mono h-9 whitespace-nowrap px-3 py-0 text-right text-foreground">
                    {formatQuantity(lane.net_output_per_min)}
                  </td>
                  <td className="font-mono h-9 whitespace-nowrap px-3 py-0 text-right text-muted-foreground">
                    {formatQuantity(lane.gross_belt_rate_per_min)}
                  </td>
                  <td className="font-mono h-9 whitespace-nowrap px-3 py-0 text-right text-foreground">
                    {formatQuantity(lane.exact_cells)} 格 / {lane.discrete_belts} 带
                  </td>
                  <td className="font-mono h-9 whitespace-nowrap py-0 pl-3 pr-4 text-right text-foreground">
                    {lane.min_zones} 区 · {lane.formation_units} 阵列单位
                  </td>
                </tr>
              );
            })}
          </tbody>
          </table>
        </>
      )}
      </div>
    </ScrollArea>
  );
}
