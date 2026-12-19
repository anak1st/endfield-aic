/**
 * 跨页面导航的实体引用：物品、配方、设备与物品横向合成树。
 */

export interface EntityInstanceRef {
  /** 地区标识（如 `wuling`）。 */
  region: string;
  /** 基地区域标识（如 `city`）。 */
  zone: string;
  /** 基地内建筑实例序号。 */
  index: number;
}

export type EntityRef =
  | { kind: 'item'; id: string }
  | { kind: 'recipe'; id: string }
  | { kind: 'building'; id: string; instance?: EntityInstanceRef }
  | { kind: 'chain'; id: string; overrides?: Record<string, string> };

/** 实体在视图栈中的稳定键：同一定义的不同实例互不覆盖。 */
export function entityKey(ref: EntityRef): string {
  if (ref.kind !== 'building') return `${ref.kind}:${ref.id}`;
  const instance = ref.instance;
  return instance
    ? `building:${ref.id}@${instance.region}/${instance.zone}#${instance.index}`
    : `building:${ref.id}`;
}
