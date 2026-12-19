import { itemIconUrl } from '@/domain/view/catalogDisplay';
import type { PlanResult } from '@/domain/model/plan';
import { openEntity } from '@/store/entityNavStore';
import { Badge } from '@/ui/Badge';
import { ScrollArea } from '@/ui/ScrollArea';
import { formatQuantity, matterShortLabel } from './format';
import { TableSectionHeading } from './tablePrimitives';
import {
  DATA_ROW_CLASS,
  TABLE_CLASS,
  TABLE_HEAD_CLASS,
  TH_CELL_CLASS,
} from './tableStyles';

/** 源头资源与净副产物表。 */

export function ResourcesAndByproductsTable({ plan }: { plan: PlanResult }) {
  return (
    <ScrollArea orientation="both" className="min-h-0 flex-1 bg-card">
      <div style={{ minWidth: 580 }} className="w-full bg-card">
        <TableSectionHeading title="自然资源消耗" />
        <table className={TABLE_CLASS}>
        <colgroup>
          <col />
          <col className="w-[96px]" />
          <col className="w-[96px]" />
          <col className="w-[220px]" />
        </colgroup>
        <thead className={TABLE_HEAD_CLASS}>
          <tr className="h-8">
            <th className={`${TH_CELL_CLASS} pl-4 pr-3`}>资源</th>
            <th className={`${TH_CELL_CLASS} px-3 text-right`}>消耗 (/m)</th>
            <th className={`${TH_CELL_CLASS} px-3 text-right`}>地区上限</th>
            <th className={`${TH_CELL_CLASS} pl-3 pr-4`}>配额占比</th>
          </tr>
        </thead>
        <tbody>
          {plan.resources.map((res) => {
            const pct = res.utilization_pct ?? 0;
            return (
              <tr
                key={res.item}
                className={DATA_ROW_CLASS}
              >
                <td className="h-9 overflow-hidden whitespace-nowrap py-0 pl-4 pr-3">
                  <div className="flex min-w-0 items-center gap-2">
                    <img
                      src={itemIconUrl(res.item)}
                      alt=""
                      className="h-4.5 w-4.5 shrink-0 object-contain"
                    />
                    <button
                      type="button"
                      title={res.item_name}
                      onClick={() =>
                        openEntity({ kind: 'item', id: res.item })
                      }
                      className="min-w-0 truncate text-left font-medium text-foreground hover:underline cursor-pointer"
                    >
                      {res.item_name}
                    </button>
                    <Badge variant="secondary">
                      {matterShortLabel(res.matter)}
                    </Badge>
                    {res.exceeded && (
                      <Badge variant="destructive">超上限</Badge>
                    )}
                  </div>
                </td>
                <td className="font-mono h-9 whitespace-nowrap px-3 py-0 text-right font-medium text-foreground">
                  {formatQuantity(res.rate_per_min)}
                </td>
                <td className="font-mono h-9 whitespace-nowrap px-3 py-0 text-right text-muted-foreground">
                  {res.region_limit !== null ? formatQuantity(res.region_limit) : '不限'}
                </td>
                <td className="h-9 whitespace-nowrap py-0 pl-3 pr-4">
                  {res.region_limit !== null ? (
                    <div className="flex items-center gap-2">
                      <div className="h-1.5 flex-1 overflow-hidden rounded-[2px] bg-secondary">
                        <div
                          className={`h-full ${
                            res.exceeded
                              ? 'bg-destructive'
                              : pct >= 90
                                ? 'bg-amber-600'
                                : 'bg-emerald-600'
                          }`}
                          style={{ width: `${Math.min(100, pct)}%` }}
                        />
                      </div>
                      <span
                        className={`font-mono w-12 shrink-0 text-right text-3xs ${
                          res.exceeded
                            ? 'font-semibold text-destructive'
                            : 'text-foreground'
                        }`}
                      >
                        {formatQuantity(pct)}%
                      </span>
                    </div>
                  ) : (
                    <Badge variant="success">无限供应</Badge>
                  )}
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>

      <TableSectionHeading title="未消纳副产物" />
      <table className={TABLE_CLASS}>
        <colgroup>
          <col />
          <col className="w-[120px]" />
        </colgroup>
        <thead className={TABLE_HEAD_CLASS}>
          <tr className="h-8">
            <th className={`${TH_CELL_CLASS} pl-4 pr-3`}>副产物</th>
            <th className={`${TH_CELL_CLASS} pl-3 pr-4 text-right`}>
              净盈余 (/m)
            </th>
          </tr>
        </thead>
        <tbody>
          {plan.byproducts.length === 0 ? (
            <tr className="h-9 bg-card">
              <td
                colSpan={2}
                className="h-9 whitespace-nowrap py-0 pl-4 pr-3 text-xs text-muted-foreground"
              >
                无净副产物盈余
              </td>
            </tr>
          ) : (
            plan.byproducts.map((bp) => (
              <tr
                key={bp.item}
                className={DATA_ROW_CLASS}
              >
                <td className="h-9 overflow-hidden whitespace-nowrap py-0 pl-4 pr-3">
                  <div className="flex min-w-0 items-center gap-2">
                    <img
                      src={itemIconUrl(bp.item)}
                      alt=""
                      className="h-4.5 w-4.5 shrink-0 object-contain"
                    />
                    <button
                      type="button"
                      title={bp.item_name}
                      onClick={() =>
                        openEntity({ kind: 'item', id: bp.item })
                      }
                      className="min-w-0 truncate text-left font-medium text-foreground hover:underline cursor-pointer"
                    >
                      {bp.item_name}
                    </button>
                    <Badge variant="secondary">{matterShortLabel(bp.matter)}</Badge>
                  </div>
                </td>
                <td className="font-mono h-9 whitespace-nowrap py-0 pl-3 pr-4 text-right font-medium text-foreground">
                  +{formatQuantity(bp.rate_per_min)}
                </td>
              </tr>
            ))
          )}
        </tbody>
      </table>
      </div>
    </ScrollArea>
  );
}
