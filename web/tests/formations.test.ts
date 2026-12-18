import { describe, expect, it } from 'vitest';
import {
  formationBuildingId,
  formationBuildingTitle,
} from '../src/domain/formations';

describe('阵列虚拟建筑映射', () => {
  it('按阵列类型与阶数映射到对应占位建筑并钳位阶数上限', () => {
    expect(formationBuildingId('light', 1)).toBe('array_light_t1');
    expect(formationBuildingId('dark', 4)).toBe('array_dark_t4');
    expect(formationBuildingId('dark', 9)).toBe('array_dark_t4');
    expect(formationBuildingId('equilibrium', 2)).toBe('array_equilibrium_t2');
    expect(formationBuildingId('equilibrium', 4)).toBe('array_equilibrium_t2');
    expect(formationBuildingTitle('light', 4)).toContain('4阶阵列');
  });
});
