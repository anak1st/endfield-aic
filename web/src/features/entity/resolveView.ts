/**
 * 把实体引用解析为统一弹窗面包屑所需的标题与悬停说明。
 */

import type { EntityRef } from '@/domain/model/entity';
import type { RecipeIndex } from '@/domain/production/recipes';
import type { BuildingDef, ItemDef } from '@/domain/model/catalog';

export interface EntityView {
  ref: EntityRef;
  /** 主标题（物品/配方/设备/合成树名称）。 */
  label: string;
  /** 副标题（内部 ID 或实例位置）。 */
  detail: string;
}

interface CatalogView {
  itemMap: Map<string, ItemDef>;
  buildingMap: Map<string, BuildingDef>;
  recipeIndex: RecipeIndex;
}

export function resolveEntityView(
  ref: EntityRef,
  catalog: CatalogView,
  prevRef?: EntityRef,
): EntityView {
  if (ref.kind === 'item') {
    const def = catalog.itemMap.get(ref.id);
    return { ref, label: def?.name ?? ref.id, detail: def?.id ?? ref.id };
  }
  if (ref.kind === 'chain') {
    const def = catalog.itemMap.get(ref.id);
    const name = def?.name ?? ref.id;
    const sameParentItem = prevRef?.kind === 'item' && prevRef.id === ref.id;
    return {
      ref,
      label: sameParentItem ? '合成树' : `${name} · 合成树`,
      detail: `${name} 合成树`,
    };
  }
  if (ref.kind === 'recipe') {
    const def = catalog.recipeIndex.byId.get(ref.id);
    return { ref, label: def?.name ?? ref.id, detail: def?.id ?? ref.id };
  }
  const def = catalog.buildingMap.get(ref.id);
  const instance = ref.instance;
  return {
    ref,
    label: def?.name ?? ref.id,
    detail: instance
      ? `${instance.region} / ${instance.zone} · #${instance.index}`
      : (def?.id ?? ref.id),
  };
}
