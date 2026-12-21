/**
 * 准入口外部供料与配置可见性：贴边且由外向内，暗管出口例外。
 */

import { describe, expect, it } from 'vitest';
import {
  admissionFacesInward,
  canConfigureExternalSupply,
  type ResolvedBaseLayout,
  type ResolvedBuilding,
} from '../src/domain/layout/geometry';
import { makeBuilding } from './fixtures';

const layout = { width: 10, height: 10 } as ResolvedBaseLayout;

function admission(
  overrides: Partial<ResolvedBuilding> = {},
  item?: string,
): ResolvedBuilding {
  const def = makeBuilding('pipe_admission', {
    role: { logistics: { channel: 'pipe', kind: 'admission' } },
  });
  return {
    def,
    x: 4,
    y: 4,
    width: 1,
    height: 1,
    rot: 0,
    placement: {
      kind: def.id,
      pos: [4, 4],
      rot: 0,
      ...(item ? { item } : {}),
    },
    ports: [
      { portIndex: 0, x: 0, y: 0, dir: 'north', kind: 'pipe', flow: 'input', slot: null },
      { portIndex: 1, x: 0, y: 0, dir: 'south', kind: 'pipe', flow: 'output', slot: null },
    ],
    ...overrides,
  } as ResolvedBuilding;
}

describe('外部供料入口资格', () => {
  it('管道准入口只有贴边且由外向内才可外部供料，并且必须先选过滤物品', () => {
    const top = admission({ x: 4, y: 0 }, 'xiragen');
    expect(admissionFacesInward(layout, top)).toBe(true);
    expect(canConfigureExternalSupply(layout, top)).toBe(true);
    expect(canConfigureExternalSupply(layout, admission({ x: 4, y: 0 }))).toBe(false);

    const interior = admission({ x: 4, y: 4 }, 'xiragen');
    expect(admissionFacesInward(layout, interior)).toBe(false);
    expect(canConfigureExternalSupply(layout, interior)).toBe(false);

    const reversed = admission({
      x: 4,
      y: 0,
      ports: [
        { portIndex: 0, x: 0, y: 0, dir: 'south', kind: 'pipe', flow: 'input', slot: null },
        { portIndex: 1, x: 0, y: 0, dir: 'north', kind: 'pipe', flow: 'output', slot: null },
      ],
    }, 'xiragen');
    expect(admissionFacesInward(layout, reversed)).toBe(false);
  });

  it('左侧边界的朝内入口有效，暗管出口在任何位置都可配置外部供料', () => {
    const left = admission({
      x: 0,
      y: 4,
      ports: [
        { portIndex: 0, x: 0, y: 0, dir: 'west', kind: 'pipe', flow: 'input', slot: null },
        { portIndex: 1, x: 0, y: 0, dir: 'east', kind: 'pipe', flow: 'output', slot: null },
      ],
    }, 'xiragen');
    expect(admissionFacesInward(layout, left)).toBe(true);

    const conduitDef = makeBuilding('conduit_outlet', {
      role: { conduit: { flow: 'outlet', capacity: 500 } },
    });
    const conduit = {
      def: conduitDef,
      x: 5,
      y: 5,
      placement: { kind: conduitDef.id, pos: [5, 5] },
    } as ResolvedBuilding;
    expect(canConfigureExternalSupply(layout, conduit)).toBe(true);
  });
});
