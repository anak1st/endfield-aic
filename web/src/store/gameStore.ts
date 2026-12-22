/**
 * 实时游戏模式状态中心入口：聚合会话、存档与视口三个独立切片。
 */

import { create } from 'zustand';
import { createSavesSlice } from './game/savesSlice';
import { createSessionSlice } from './game/sessionSlice';
import {
  INSPECT_DETAIL_TIMEOUT_MS,
  formatWorldClock,
  type ActionBusyScope,
  type GameState,
  type GameStoreInternals,
  type InspectionState,
  type WsConnectionStatus,
} from './game/types';
import { createViewportSlice } from './game/viewportSlice';

export {
  INSPECT_DETAIL_TIMEOUT_MS,
  formatWorldClock,
  type ActionBusyScope,
  type GameState,
  type InspectionState,
  type WsConnectionStatus,
};

export const useGameStore = create<GameState>((set, get, api) => {
  let cameraSeq = 0;
  const internals: GameStoreInternals = {
    nextCameraSeq: () => ++cameraSeq,
    applySessionLayout: () => {},
  };

  return {
    ...createViewportSlice(internals)(set, get, api),
    ...createSavesSlice(internals)(set, get, api),
    ...createSessionSlice(internals)(set, get, api),
  };
});
