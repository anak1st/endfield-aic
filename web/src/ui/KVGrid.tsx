/**
 * 两列键值网格：把「标签 + 值」压进两列，降低侧栏纵向占用。
 *
 * 与单列 `KVRow` 的区别：适合字段多但每项较短的规格区；
 * 值过长时截断并以浏览器原生 `title` 提供完整文本。
 */

export interface KVEntry {
  /** 字段名。 */
  label: string;
  /** 字段值（已格式化）。 */
  value: string;
  /** 是否使用等宽字体（坐标、功率、角度等数值）。 */
  mono?: boolean;
  /** 可选前置小图标（物品/设备）。 */
  iconSrc?: string;
}

interface KVGridProps {
  entries: KVEntry[];
}

export function KVGrid({ entries }: KVGridProps) {
  return (
    <div className="grid grid-cols-2 gap-x-3 gap-y-1.5">
      {entries.map((entry, index) => (
        <div key={`${entry.label}-${index}`} className="min-w-0">
          <div className="truncate text-3xs text-muted-foreground">{entry.label}</div>
          <div
            className={`flex items-center gap-1 truncate text-2xs font-medium text-foreground ${
              entry.mono ? 'font-mono' : ''
            }`}
            title={entry.value}
          >
            {entry.iconSrc && (
              <img src={entry.iconSrc} alt="" className="h-3.5 w-3.5 shrink-0 object-contain" />
            )}
            <span className="truncate">{entry.value}</span>
          </div>
        </div>
      ))}
    </div>
  );
}
