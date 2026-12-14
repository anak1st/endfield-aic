/**
 * 配方分析表的统一样式常量：段标题、列头与数据行的中性色阶。
 */

export const TABLE_CLASS =
  'w-full table-fixed border-separate border-spacing-0 bg-card text-left text-xs [&_tbody_td]:border-b [&_tbody_td]:border-border/55';

export const TH_CELL_CLASS =
  'h-8 whitespace-nowrap border-b border-border bg-[#f4f5f7] py-0';

export const TABLE_HEAD_CLASS =
  'bg-[#f4f5f7] text-3xs font-medium text-muted-foreground';

/**
 * 分析表的统一中性色阶：分段标题比列头深一档，数据行保持白底；
 * 同一套分段色带同时用于数据集标题与依赖树内部分组。
 */
export const SECTION_BAND_CLASS =
  'whitespace-nowrap border-b border-border bg-secondary text-left text-xs font-semibold text-foreground';

export const SECTION_MARKER_CLASS = 'h-3 w-0.5 shrink-0 bg-foreground/45';

/** 数据行统一的白底与悬停色。 */
export const DATA_ROW_CLASS =
  'h-9 bg-card transition-colors hover:bg-[#f8f9fb]';
