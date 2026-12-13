/**
 * 跨页面导航的实体引用：物品、配方、设备。
 *
 * - 图鉴里只带定义 `id`；
 * - 游戏画布里可带实例（地区/基地/序号），用于「在蓝图中定位」；
 * - 计划页后续可带来源节点，但仍复用同一套引用与弹窗。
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
  | { kind: 'building'; id: string; instance?: EntityInstanceRef };

/** 实体在视图栈中的稳定键：同一定义的不同实例互不覆盖。 */
export function entityKey(ref: EntityRef): string {
  if (ref.kind !== 'building') return `${ref.kind}:${ref.id}`;
  const instance = ref.instance;
  return instance
    ? `building:${ref.id}@${instance.region}/${instance.zone}#${instance.index}`
    : `building:${ref.id}`;
}

/** 实体类型的中文名（用于面包屑与空态提示）。 */
export function entityKindLabel(ref: EntityRef): string {
  if (ref.kind === 'item') return '物品';
  if (ref.kind === 'recipe') return '配方';
  return '设备';
}
