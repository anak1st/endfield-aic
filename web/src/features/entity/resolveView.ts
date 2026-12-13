/**
 * 把实体引用解析为弹窗需要的标题与副标题。
 *
 * 解析发生在渲染时，目录更新后标签会随之刷新，不会停留在打开时的快照。
 */

import type { EntityRef } from '@/domain/entity';
import type { BuildingDef, ItemDef } from '@/domain/types';
import type { RecipeIndex } from '@/domain/recipes';

export interface EntityView {
  ref: EntityRef;
  /** 主标题（物品/配方/设备名称）。 */
  label: string;
  /** 副标题（内部 ID 或实例位置）。 */
  detail: string;
}

interface CatalogView {
  itemMap: Map<string, ItemDef>;
  buildingMap: Map<string, BuildingDef>;
  recipeIndex: RecipeIndex;
}

export function resolveEntityView(ref: EntityRef, catalog: CatalogView): EntityView {
  if (ref.kind === 'item') {
    const def = catalog.itemMap.get(ref.id);
    return { ref, label: def?.name ?? ref.id, detail: def?.id ?? ref.id };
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
