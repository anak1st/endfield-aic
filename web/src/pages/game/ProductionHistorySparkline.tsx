/**
 * 生产报表表格内的历史曲线：生产与消耗共用同一数值坐标系，从零线向上实心叠放。
 *
 * 蓝是生产面积、黄是消耗面积；消耗超过生产的差值区域改用橙色实心覆盖。
 * 曲线按每个物品自身峰值为满量程，行内只负责展示形态，精确数值由数字列给出。
 * 横轴只由当前历史序列的桶结束拍号决定，不跟随实时 tick 推进，新桶结算前曲线保持静止。
 */

import type { ProductionSeries } from '@/domain/model/game';
import type { ProductionRangeDef } from '@/domain/game/productionReport';
import { PRODUCTION_FLOW_COLORS } from '@/domain/view/palette';
import { useId } from 'react';

const VIEW_WIDTH = 320;
const VIEW_HEIGHT = 46;
const PAD_X = 2;
const PAD_TOP = 3;
const ZERO_Y = VIEW_HEIGHT - 3;

interface ProductionHistorySparklineProps {
  /** 当前报表范围的三档历史序列。 */
  series: ProductionSeries;
  /** 当前选择的时间范围。 */
  range: ProductionRangeDef;
  /** 该行物品的无障碍名称。 */
  itemName: string;
}

interface SparklinePoint {
  x: number;
  productionY: number;
  consumptionY: number;
}

/** 构造一条从零线起、沿数据点回到零线的面积路径。 */
function areaPath(points: SparklinePoint[], valueKey: 'productionY' | 'consumptionY'): string {
  if (points.length === 0) return '';
  const line = points
    .map(
      (point, index) =>
        `${index === 0 ? 'M' : 'L'} ${point.x.toFixed(1)} ${point[valueKey].toFixed(1)}`,
    )
    .join(' ');
  const first = points[0];
  const last = points[points.length - 1];
  return `${line} L ${last.x.toFixed(1)} ${ZERO_Y} L ${first.x.toFixed(1)} ${ZERO_Y} Z`;
}

/** 构造折线路径；单点序列不画折线，由下方圆点显示。 */
function linePath(points: SparklinePoint[], valueKey: 'productionY' | 'consumptionY'): string {
  return points
    .map(
      (point, index) =>
        `${index === 0 ? 'M' : 'L'} ${point.x.toFixed(1)} ${point[valueKey].toFixed(1)}`,
    )
    .join(' ');
}

/**
 * 构造“消耗大于生产”的差值区域。
 *
 * 使用两条折线在每个点处的纵向差值；差值跨越零时按线性插值求出交点，
 * 保证相邻采样点之间的第三色区域连续。
 */
function deficitAreaPath(points: SparklinePoint[]): string {
  const parts: string[] = [];
  for (let index = 0; index < points.length - 1; index += 1) {
    const left = points[index];
    const right = points[index + 1];
    const leftDelta = left.productionY - left.consumptionY;
    const rightDelta = right.productionY - right.consumptionY;
    if (leftDelta <= 0 && rightDelta <= 0) continue;
    if (leftDelta >= 0 && rightDelta >= 0) {
      parts.push(
        `M ${left.x.toFixed(1)} ${left.productionY.toFixed(1)} L ${right.x.toFixed(1)} ${right.productionY.toFixed(1)} L ${right.x.toFixed(1)} ${right.consumptionY.toFixed(1)} L ${left.x.toFixed(1)} ${left.consumptionY.toFixed(1)} Z`,
      );
      continue;
    }
    const crossingT = leftDelta / (leftDelta - rightDelta);
    const crossingX = left.x + (right.x - left.x) * crossingT;
    const crossingY =
      left.productionY + (right.productionY - left.productionY) * crossingT;
    if (leftDelta < 0) {
      parts.push(
        `M ${crossingX.toFixed(1)} ${crossingY.toFixed(1)} L ${right.x.toFixed(1)} ${right.productionY.toFixed(1)} L ${right.x.toFixed(1)} ${right.consumptionY.toFixed(1)} Z`,
      );
    } else {
      parts.push(
        `M ${left.x.toFixed(1)} ${left.productionY.toFixed(1)} L ${left.x.toFixed(1)} ${left.consumptionY.toFixed(1)} L ${crossingX.toFixed(1)} ${crossingY.toFixed(1)} Z`,
      );
    }
  }
  return parts.join(' ');
}

/** 构造消耗折线中“消耗大于生产”的橙色覆盖段，跨零时拆成两段。 */
function deficitLinePath(points: SparklinePoint[]): string {
  const parts: string[] = [];
  for (let index = 0; index < points.length - 1; index += 1) {
    const left = points[index];
    const right = points[index + 1];
    const leftDelta = left.productionY - left.consumptionY;
    const rightDelta = right.productionY - right.consumptionY;
    if (leftDelta <= 0 && rightDelta <= 0) continue;
    if (leftDelta >= 0 && rightDelta >= 0) {
      parts.push(
        `M ${left.x.toFixed(1)} ${left.consumptionY.toFixed(1)} L ${right.x.toFixed(1)} ${right.consumptionY.toFixed(1)}`,
      );
      continue;
    }
    const crossingT = leftDelta / (leftDelta - rightDelta);
    const crossingX = left.x + (right.x - left.x) * crossingT;
    const crossingY =
      left.consumptionY + (right.consumptionY - left.consumptionY) * crossingT;
    if (leftDelta > 0) {
      parts.push(
        `M ${left.x.toFixed(1)} ${left.consumptionY.toFixed(1)} L ${crossingX.toFixed(1)} ${crossingY.toFixed(1)}`,
      );
    } else {
      parts.push(
        `M ${crossingX.toFixed(1)} ${crossingY.toFixed(1)} L ${right.x.toFixed(1)} ${right.consumptionY.toFixed(1)}`,
      );
    }
  }
  return parts.join(' ');
}

export function ProductionHistorySparkline({
  series,
  range,
  itemName,
}: ProductionHistorySparklineProps) {
  const prefix = useId().replace(/:/g, '');
  const maxRate = series.produced_per_min
    .concat(series.consumed_per_min)
    .reduce(
      (maximum, value) => Math.max(maximum, Number.isFinite(value) ? value : 0),
      0,
    );
  const chartWidth = VIEW_WIDTH - PAD_X * 2;
  const chartHeight = ZERO_Y - PAD_TOP;

  const firstTick = series.end_ticks[0];
  const lastTick = series.end_ticks[series.end_ticks.length - 1];
  const points: SparklinePoint[] = [];
  if (maxRate > 0 && firstTick !== undefined && lastTick !== undefined) {
    const tickSpan = lastTick - firstTick;
    for (let index = 0; index < series.end_ticks.length; index += 1) {
      const progress =
        tickSpan === 0 ? 1 : (series.end_ticks[index] - firstTick) / tickSpan;
      const produced = series.produced_per_min[index] ?? 0;
      const consumed = series.consumed_per_min[index] ?? 0;
      points.push({
        x: PAD_X + progress * chartWidth,
        productionY: ZERO_Y - (produced / maxRate) * chartHeight,
        consumptionY: ZERO_Y - (consumed / maxRate) * chartHeight,
      });
    }
  }

  if (points.length === 0) {
    return (
      <div className="flex h-11 items-center justify-center border border-dashed border-border/70 bg-background/30 text-3xs text-muted-foreground/75">
        暂无历史采样
      </div>
    );
  }

  const peakProduction = Math.max(...series.produced_per_min);
  const peakConsumption = Math.max(...series.consumed_per_min);
  const deficitPath = deficitAreaPath(points);
  const deficitLine = deficitLinePath(points);
  return (
    <svg
      viewBox={`0 0 ${VIEW_WIDTH} ${VIEW_HEIGHT}`}
      preserveAspectRatio="none"
      className="block h-11 w-full overflow-visible"
      role="img"
      aria-label={`${itemName} ${range.label}历史曲线：蓝色为生产、黄色为消耗，橙色为消耗超标区域`}
    >
      <title>
        {range.label}历史曲线 · 峰值生产 {peakProduction.toFixed(1)}/min · 峰值消耗{' '}
        {peakConsumption.toFixed(1)}/min
      </title>
      <defs>
        <pattern
          id={`${prefix}-production-texture`}
          width="5"
          height="5"
          patternUnits="userSpaceOnUse"
          patternTransform="rotate(35)"
        >
          <rect width="5" height="5" fill={PRODUCTION_FLOW_COLORS.productionFill} />
          <line
            x1="0"
            y1="0"
            x2="0"
            y2="5"
            stroke={PRODUCTION_FLOW_COLORS.production}
            strokeOpacity="0.22"
            strokeWidth="0.8"
          />
        </pattern>
        <pattern
          id={`${prefix}-consumption-texture`}
          width="5"
          height="5"
          patternUnits="userSpaceOnUse"
        >
          <rect width="5" height="5" fill={PRODUCTION_FLOW_COLORS.consumptionFill} />
          <circle
            cx="1.2"
            cy="1.2"
            r="0.6"
            fill={PRODUCTION_FLOW_COLORS.consumption}
            fillOpacity="0.25"
          />
          <circle
            cx="3.7"
            cy="3.7"
            r="0.6"
            fill={PRODUCTION_FLOW_COLORS.consumption}
            fillOpacity="0.25"
          />
        </pattern>
        <pattern
          id={`${prefix}-deficit-texture`}
          width="5"
          height="5"
          patternUnits="userSpaceOnUse"
          patternTransform="rotate(45)"
        >
          <rect width="5" height="5" fill={PRODUCTION_FLOW_COLORS.deficitFill} />
          <line
            x1="0"
            y1="0"
            x2="5"
            y2="0"
            stroke={PRODUCTION_FLOW_COLORS.deficit}
            strokeOpacity="0.22"
            strokeWidth="0.8"
          />
          <line
            x1="0"
            y1="0"
            x2="0"
            y2="5"
            stroke={PRODUCTION_FLOW_COLORS.deficit}
            strokeOpacity="0.22"
            strokeWidth="0.8"
          />
        </pattern>
      </defs>
      <line
        x1={points[0].x}
        x2={points[points.length - 1].x}
        y1={ZERO_Y}
        y2={ZERO_Y}
        stroke="var(--border)"
        strokeWidth="1"
        vectorEffect="non-scaling-stroke"
      />
      <path
        d={areaPath(points, 'productionY')}
        fill={`url(#${prefix}-production-texture)`}
      />
      <path
        d={areaPath(points, 'consumptionY')}
        fill={`url(#${prefix}-consumption-texture)`}
      />
      {deficitPath && (
        <path
          d={deficitPath}
          fill={`url(#${prefix}-deficit-texture)`}
        />
      )}
      {points.length > 1 && (
        <path
          d={linePath(points, 'consumptionY')}
          fill="none"
          stroke={PRODUCTION_FLOW_COLORS.consumption}
          strokeWidth="1.6"
          vectorEffect="non-scaling-stroke"
          strokeLinejoin="round"
          strokeLinecap="butt"
        />
      )}
      {deficitLine && (
        <path
          d={deficitLine}
          fill="none"
          stroke={PRODUCTION_FLOW_COLORS.deficit}
          strokeWidth="2"
          vectorEffect="non-scaling-stroke"
          strokeLinejoin="round"
          strokeLinecap="butt"
        />
      )}
      {points.length > 1 && (
        <path
          d={linePath(points, 'productionY')}
          fill="none"
          stroke={PRODUCTION_FLOW_COLORS.production}
          strokeWidth="1.5"
          vectorEffect="non-scaling-stroke"
          strokeLinejoin="round"
          strokeLinecap="butt"
        />
      )}
      {points.length === 1 &&
        (() => {
          const point = points[0];
          return (
            <g>
              <line
                x1={point.x}
                x2={point.x}
                y1={ZERO_Y}
                y2={point.productionY}
                stroke={PRODUCTION_FLOW_COLORS.production}
                strokeWidth="2"
                vectorEffect="non-scaling-stroke"
              />
              <line
                x1={point.x}
                x2={point.x}
                y1={ZERO_Y}
                y2={point.consumptionY}
                stroke={
                  point.consumptionY < point.productionY
                    ? PRODUCTION_FLOW_COLORS.deficit
                    : PRODUCTION_FLOW_COLORS.consumption
                }
                strokeWidth="2"
                vectorEffect="non-scaling-stroke"
              />
            </g>
          );
        })()}
    </svg>
  );
}
