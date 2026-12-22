/**
 * 实时会话与 WebSocket 传输切片：
 *
 * - 负责连接生命周期、布局同步、视角订阅代次校验与失败回滚；
 * - 帧入站严格校验 `session_id`、`layout_rev`、`region/zone` 与订阅代次，丢弃窗口期旧地区帧；
 * - 负责设备检视超时状态机与播放/步进/仓库/收藏实时命令。
 */

import type { StateCreator } from 'zustand';
import { defaultLayersFor, normalizeLayers } from '@/domain/layout/layers';
import {
  SIM_TICKS_PER_SEC,
  type BaseLayoutUpdate,
  type ClientMessage,
  type SessionLayout,
  type SimFrame,
} from '@/domain/model/game';
import { clearSimFrameBuffer, writeSimFrameBuffer } from '@/engine/simBuffer';
import { GameSessionTransport } from '@/services/gameTransport';
import {
  INSPECT_DETAIL_TIMEOUT_MS,
  formatWorldClock,
  layerCapabilitiesFor,
  resolveViewData,
  samePos,
  type GameSessionSlice,
  type GameState,
  type GameStoreInternals,
  type InspectionState,
} from './types';

export function createSessionSlice(
  internals: GameStoreInternals,
): StateCreator<GameState, [], [], GameSessionSlice> {
  return (set, get) => {
    const transport = new GameSessionTransport({
      onStatusChange: (wsStatus) => set({ wsStatus }),
      onMessage: (msg) => get().applyServerMessage(msg),
      onSuperseded: () => {
        clearSimFrameBuffer();
      },
    });

    /** 视角切换/重连补订代次；等待服务端确认期间丢弃旧视角或错地区帧。 */
    let viewSubSeq = 0;
    let viewSubPending = false;

    let inspectSeq = 0;
    let inspectAckedSeq = 0;
    let inspectTimer: ReturnType<typeof setTimeout> | null = null;

    const clearInspectTimer = () => {
      if (inspectTimer !== null) {
        clearTimeout(inspectTimer);
        inspectTimer = null;
      }
    };

    const beginInspect = (pos: [number, number] | null): number => {
      clearInspectTimer();
      const seq = ++inspectSeq;
      inspectAckedSeq = 0;
      set({
        inspectPos: pos,
        inspection: pos ? { status: 'loading', pos } : { status: 'idle' },
      });
      if (pos) {
        inspectTimer = setTimeout(() => {
          inspectTimer = null;
          if (seq !== inspectSeq || !samePos(get().inspectPos, pos)) return;
          set({
            inspection: {
              status: 'error',
              pos,
              message: '读取对象运行状态超时，请重试',
            },
          });
        }, INSPECT_DETAIL_TIMEOUT_MS);
      }
      return seq;
    };

    const failInspect = (
      seq: number,
      pos: [number, number],
      message: string,
    ) => {
      if (seq !== inspectSeq || !samePos(get().inspectPos, pos)) return;
      clearInspectTimer();
      set({ inspection: { status: 'error', pos, message } });
    };

    /** 将来自 HTTP 加载或 WS 推送的 `SessionLayout` 统一落入权威会话状态。 */
    const applySessionLayout = (
      sessionLayout: SessionLayout,
      syncViewOnMismatch: boolean,
    ) => {
      const prev = get();
      clearSimFrameBuffer();
      viewSubSeq += 1;
      viewSubPending = false;

      const keepView =
        prev.session?.session_id === sessionLayout.session_id &&
        prev.viewRegion !== null &&
        Boolean(sessionLayout.regions[prev.viewRegion]);
      const nextRegion = keepView
        ? prev.viewRegion!
        : sessionLayout.default_region;
      const regLayout = sessionLayout.regions[nextRegion];
      const nextZone =
        keepView &&
        prev.viewZone &&
        regLayout?.ordered_zones.includes(prev.viewZone)
          ? prev.viewZone
          : (regLayout?.default_zone ?? sessionLayout.default_zone);
      const keepInspect =
        keepView && nextZone === prev.viewZone ? prev.inspectPos : null;
      const keptInspection: InspectionState =
        keepInspect === null
          ? { status: 'idle' }
          : prev.inspection.status !== 'idle' &&
              samePos(prev.inspection.pos, keepInspect)
            ? prev.inspection
            : { status: 'loading', pos: keepInspect };

      const { layout, topology, validation } = resolveViewData(
        sessionLayout,
        nextRegion,
        nextZone,
      );
      const capabilities = layerCapabilitiesFor(nextRegion);
      const resetLayers =
        prev.session?.session_id !== sessionLayout.session_id ||
        prev.viewRegion !== nextRegion;

      set((s) => ({
        session: sessionLayout,
        sessionReady: true,
        viewRegion: nextRegion,
        viewZone: nextZone,
        layout,
        topology,
        validation,
        inspectPos: keepInspect,
        inspection: keptInspection,
        tick: sessionLayout.tick,
        worldSecs: sessionLayout.world_secs,
        paused: sessionLayout.paused,
        speed: sessionLayout.speed,
        favoriteItems: sessionLayout.favorite_items ?? [],
        layers: resetLayers
          ? defaultLayersFor(capabilities)
          : normalizeLayers({
              ...s.layers,
              pipe: capabilities.pipes && s.layers.pipe,
              gas: capabilities.gas && s.layers.gas,
              formation: capabilities.formation && s.layers.formation,
            }),
        cameraCommand: keepView
          ? s.cameraCommand
          : { id: internals.nextCameraSeq(), kind: 'fit' },
      }));

      // 重连后若视角或设备检视与服务端默认值不一致，补发订阅并在确认前挂起旧帧接收。
      const viewMismatched =
        keepView &&
        (nextRegion !== sessionLayout.default_region ||
          nextZone !== sessionLayout.default_zone);
      if (
        syncViewOnMismatch &&
        transport.isOpen() &&
        (keepInspect !== null || viewMismatched)
      ) {
        const subSeq = ++viewSubSeq;
        if (viewMismatched) {
          viewSubPending = true;
        }
        const seq = beginInspect(keepInspect);
        void transport
          .send({
            type: 'subscribe',
            region: nextRegion,
            zone: nextZone,
            inspect: keepInspect,
          })
          .then(() => {
            if (subSeq === viewSubSeq) {
              viewSubPending = false;
            }
            if (seq === inspectSeq) {
              inspectAckedSeq = seq;
            }
          })
          .catch((err: unknown) => {
            if (subSeq === viewSubSeq) {
              viewSubPending = false;
            }
            if (keepInspect) {
              failInspect(
                seq,
                keepInspect,
                err instanceof Error ? err.message : '读取对象运行状态失败',
              );
            }
          });
      }
    };

    /** 将局内编辑后服务端下发的单基地布局增量更新合并进当前会话，不重置相机或图层。 */
    const applyBaseLayoutUpdate = (update: BaseLayoutUpdate) => {
      const prev = get();
      const current = prev.session;
      if (
        !current ||
        current.session_id !== update.session_id ||
        update.layout_rev < current.layout_rev
      ) {
        return;
      }
      const prevReg = current.regions[update.region];
      if (!prevReg) return;

      const nextValidations = prevReg.validations.some(
        (report) => report.zone === update.zone,
      )
        ? prevReg.validations.map((report) =>
            report.zone === update.zone ? update.validation : report,
          )
        : [...prevReg.validations, update.validation];

      const nextSession: SessionLayout = {
        ...current,
        layout_rev: update.layout_rev,
        regions: {
          ...current.regions,
          [update.region]: {
            ...prevReg,
            bases: {
              ...prevReg.bases,
              [update.zone]: update.factory,
            },
            validations: nextValidations,
          },
        },
      };

      if (prev.viewRegion === update.region && prev.viewZone === update.zone) {
        const { layout, topology, validation } = resolveViewData(
          nextSession,
          update.region,
          update.zone,
        );
        set({
          session: nextSession,
          layout,
          topology,
          validation,
        });
      } else {
        set({ session: nextSession });
      }
    };

    /** 向当前活跃视角（地区 + 基地）发送一条实时编辑命令并统一处理错误提示。 */
    const sendViewEdit = async (
      buildMessage: (region: string, zone: string) => ClientMessage,
      fallbackError: string,
    ): Promise<boolean> => {
      const state = get();
      if (!state.viewRegion || !state.viewZone) {
        set({ actionError: '当前未打开可编辑的基地' });
        return false;
      }
      set({ actionError: null });
      try {
        await transport.send(buildMessage(state.viewRegion, state.viewZone));
        return true;
      } catch (err) {
        set({
          actionError: err instanceof Error ? err.message : fallbackError,
        });
        return false;
      }
    };

    internals.applySessionLayout = applySessionLayout;

    return {
      wsStatus: 'idle',
      session: null,
      sessionReady: false,
      viewRegion: null,
      viewZone: null,
      layout: null,
      topology: null,
      validation: null,
      inspectPos: null,
      inspection: { status: 'idle' },

      tick: 0,
      worldSecs: 0,
      paused: false,
      speed: 1,
      powerGenW: 0,
      powerDemandW: 0,
      powerOutage: false,
      warehouse: {},
      warehouseCap: 0,
      favoriteItems: [],
      inTransitCount: 0,
      notice: null,

      connect: () => {
        transport.connect();
      },

      disconnect: () => {
        viewSubSeq += 1;
        viewSubPending = false;
        inspectSeq += 1;
        inspectAckedSeq = 0;
        clearInspectTimer();
        transport.disconnect();
        clearSimFrameBuffer();
      },

      clearNotice: () => set({ notice: null }),

      selectView: (region, zone) => {
        const prev = get();
        const session = prev.session;
        if (!session) return;
        const regSnap = session.regions[region];
        if (!regSnap) return;
        const nextZone =
          zone && regSnap.ordered_zones.includes(zone)
            ? zone
            : regSnap.default_zone;
        const { layout, topology, validation } = resolveViewData(
          session,
          region,
          nextZone,
        );
        const capabilities = layerCapabilitiesFor(region);
        const regionChanged = prev.viewRegion !== region;
        const rollback = {
          sessionId: session.session_id,
          region: prev.viewRegion,
          zone: prev.viewZone,
          layout: prev.layout,
          topology: prev.topology,
          validation: prev.validation,
          layers: prev.layers,
        };

        clearSimFrameBuffer();
        clearInspectTimer();
        inspectSeq += 1;
        inspectAckedSeq = 0;
        const subSeq = ++viewSubSeq;
        const shouldSubscribe = transport.isOpen();
        viewSubPending = shouldSubscribe;

        set((s) => ({
          viewRegion: region,
          viewZone: nextZone,
          layout,
          topology,
          validation,
          inspectPos: null,
          inspection: { status: 'idle' },
          layers: regionChanged
            ? defaultLayersFor(capabilities)
            : normalizeLayers({
                ...s.layers,
                pipe: capabilities.pipes && s.layers.pipe,
                gas: capabilities.gas && s.layers.gas,
                formation: capabilities.formation && s.layers.formation,
              }),
          cameraCommand: { id: internals.nextCameraSeq(), kind: 'fit' },
        }));

        if (!shouldSubscribe) return;
        void transport
          .send({
            type: 'subscribe',
            region,
            zone: nextZone,
            inspect: null,
          })
          .then(() => {
            if (subSeq === viewSubSeq) {
              viewSubPending = false;
            }
          })
          .catch((err: unknown) => {
            if (subSeq !== viewSubSeq) return;
            viewSubPending = false;
            const current = get();
            const message =
              err instanceof Error ? err.message : '切换视图失败';
            if (
              current.session?.session_id === rollback.sessionId &&
              rollback.region !== null &&
              rollback.zone !== null
            ) {
              clearSimFrameBuffer();
              set({
                viewRegion: rollback.region,
                viewZone: rollback.zone,
                layout: rollback.layout,
                topology: rollback.topology,
                validation: rollback.validation,
                layers: rollback.layers,
                actionError: message,
              });
            } else {
              set({ actionError: message });
            }
          });
      },

      setInspect: (pos) => {
        const state = get();
        const same =
          (state.inspectPos === null && pos === null) ||
          (pos !== null && samePos(state.inspectPos, pos));
        if (same) {
          if (pos === null) return;
          if (
            state.inspection.status === 'loading' ||
            state.inspection.status === 'ready'
          ) {
            return;
          }
        }

        const seq = beginInspect(pos);
        if (pos === null) {
          if (state.viewRegion && state.viewZone && transport.isOpen()) {
            void transport
              .send({
                type: 'subscribe',
                region: state.viewRegion,
                zone: state.viewZone,
                inspect: null,
              })
              .catch(() => {});
          }
          return;
        }
        if (!state.viewRegion || !state.viewZone) {
          failInspect(seq, pos, '当前未打开可检视的基地');
          return;
        }
        if (!transport.isOpen()) {
          failInspect(seq, pos, '实时连接未就绪，请稍后重试');
          return;
        }
        void transport
          .send({
            type: 'subscribe',
            region: state.viewRegion,
            zone: state.viewZone,
            inspect: pos,
          })
          .then(() => {
            if (seq !== inspectSeq || !samePos(get().inspectPos, pos)) return;
            inspectAckedSeq = seq;
          })
          .catch((err: unknown) => {
            failInspect(
              seq,
              pos,
              err instanceof Error ? err.message : '读取对象运行状态失败',
            );
          });
      },

      setPlayback: async (paused, speed) => {
        try {
          await transport.send({ type: 'playback', paused, speed });
        } catch (err) {
          set({
            actionError: err instanceof Error ? err.message : '播放控制失败',
          });
        }
      },

      stepTicks: async (ticks) => {
        try {
          await transport.send({ type: 'step', ticks });
        } catch (err) {
          set({
            actionError: err instanceof Error ? err.message : '手动步进失败',
          });
        }
      },

      adjustWarehouse: async (item, payload) => {
        set({ warehouseBusy: true, warehouseError: null });
        try {
          await transport.send({
            type: 'adjust_warehouse',
            region: payload.region ?? get().viewRegion ?? undefined,
            item,
            set: payload.set,
            delta: payload.delta,
          });
          set({ warehouseBusy: false });
        } catch (err) {
          const message =
            err instanceof Error ? err.message : '调节仓库库存失败';
          set({
            warehouseBusy: false,
            warehouseError: message,
            actionError: message,
          });
        }
      },

      setFavoriteItem: async (item, favorite) => {
        try {
          await transport.send({
            type: 'set_favorite_item',
            item,
            favorite,
          });
        } catch (err) {
          set({
            actionError: err instanceof Error ? err.message : '收藏操作失败',
          });
        }
      },

      placeBuilding: ({ kind, pos, rot }) =>
        sendViewEdit(
          (region, zone) => ({
            type: 'place_building',
            region,
            zone,
            kind,
            pos,
            rot,
          }),
          '摆放建筑失败',
        ),

      moveBuilding: async ({ pos, kind, newPos, newRot }) => {
        const ok = await sendViewEdit(
          (region, zone) => ({
            type: 'move_building',
            region,
            zone,
            pos,
            kind,
            new_pos: newPos,
            new_rot: newRot,
          }),
          '移动或旋转建筑失败',
        );
        if (ok && samePos(get().inspectPos, pos) && !samePos(pos, newPos)) {
          beginInspect(newPos);
        }
        return ok;
      },

      deleteBuilding: async ({ pos, kind }) => {
        const ok = await sendViewEdit(
          (region, zone) => ({
            type: 'delete_building',
            region,
            zone,
            pos,
            kind,
          }),
          '删除建筑失败',
        );
        if (ok && samePos(get().inspectPos, pos)) {
          beginInspect(null);
        }
        return ok;
      },

      updateBuildingConfig: ({ pos, kind, patch }) =>
        sendViewEdit(
          (region, zone) => ({
            type: 'update_building_config',
            region,
            zone,
            pos,
            kind,
            patch,
          }),
          '修改建筑配置失败',
        ),

      transferDeviceItem: ({ pos, pool, op }) =>
        sendViewEdit(
          (region, zone) => ({
            type: 'transfer_device_item',
            region,
            zone,
            pos,
            pool,
            ...op,
          }),
          '手动存取设备缓存失败',
        ),

      placePath: ({ channel, dirIn, dirOut, pts }) =>
        sendViewEdit(
          (region, zone) => ({
            type: 'place_path',
            region,
            zone,
            channel,
            dir_in: dirIn,
            dir_out: dirOut,
            pts,
          }),
          '铺设物流路径失败',
        ),

      deletePathCell: ({ channel, cell }) =>
        sendViewEdit(
          (region, zone) => ({
            type: 'delete_path_cell',
            region,
            zone,
            channel,
            cell,
          }),
          '删除路径单格失败',
        ),

      deletePathSegment: ({ channel, cell }) =>
        sendViewEdit(
          (region, zone) => ({
            type: 'delete_path_segment',
            region,
            zone,
            channel,
            cell,
          }),
          '删除整段路径失败',
        ),

      setConduitLink: ({ inletPos, outletPos }) =>
        sendViewEdit(
          (region, zone) => ({
            type: 'set_conduit_link',
            region,
            zone,
            inlet_pos: inletPos,
            outlet_pos: outletPos,
          }),
          '配对暗管失败',
        ),

      removeConduitLink: (pos) =>
        sendViewEdit(
          (region, zone) => ({
            type: 'remove_conduit_link',
            region,
            zone,
            pos,
          }),
          '解除暗管配对失败',
        ),

      applyServerMessage: (msg) => {
        switch (msg.type) {
          case 'idle': {
            clearSimFrameBuffer();
            clearInspectTimer();
            viewSubSeq += 1;
            viewSubPending = false;
            inspectSeq += 1;
            inspectAckedSeq = 0;
            set({
              session: null,
              sessionReady: true,
              viewRegion: null,
              viewZone: null,
              layout: null,
              topology: null,
              validation: null,
              inspectPos: null,
              inspection: { status: 'idle' },
              inTransitCount: 0,
              warehouse: {},
              favoriteItems: [],
            });
            return;
          }
          case 'layout': {
            applySessionLayout(msg, true);
            return;
          }
          case 'layout_updated': {
            applyBaseLayoutUpdate(msg);
            return;
          }
          case 'frame': {
            const simFrame: SimFrame = msg;
            const state = get();
            const current = state.session;
            if (
              !current ||
              current.session_id !== simFrame.session_id ||
              current.layout_rev !== simFrame.layout_rev ||
              state.viewRegion !== simFrame.region ||
              state.viewZone !== simFrame.zone ||
              viewSubPending
            ) {
              return;
            }
            writeSimFrameBuffer(simFrame);
            const target = state.inspectPos;
            const detail = simFrame.inspected;
            let inspection: InspectionState | undefined;
            if (target) {
              if (
                detail &&
                detail.region === simFrame.region &&
                detail.zone === simFrame.zone &&
                samePos(detail.pos, target)
              ) {
                clearInspectTimer();
                inspection = { status: 'ready', pos: target, detail };
              } else if (
                inspectAckedSeq === inspectSeq &&
                (state.inspection.status === 'loading' ||
                  state.inspection.status === 'ready')
              ) {
                clearInspectTimer();
                inspection = {
                  status: 'unsupported',
                  pos: target,
                  message: '该对象没有可展示的实时运行详情',
                };
              }
            }
            set({
              tick: simFrame.tick,
              worldSecs: simFrame.world_secs,
              paused: simFrame.paused,
              speed: simFrame.speed,
              powerGenW: simFrame.power_generation_w,
              powerDemandW: simFrame.power_demand_w,
              powerOutage: simFrame.power_outage,
              warehouse: simFrame.warehouse,
              warehouseCap: simFrame.warehouse_cap,
              inTransitCount: simFrame.cell_items.length,
              ...(inspection ? { inspection } : {}),
            });
            return;
          }
          case 'ack': {
            if (!transport.resolveAck(msg.req_id, msg.ok, msg.error)) {
              if (!msg.ok && msg.error) {
                set({ actionError: msg.error });
              }
            }
            return;
          }
          case 'auto_saved': {
            set((s) =>
              s.session?.save_id === msg.save_id
                ? {
                    notice: `自动存档完成（${formatWorldClock(Math.floor(msg.tick / SIM_TICKS_PER_SEC))}）`,
                  }
                : {},
            );
            void get().refreshSaves();
            if (get().saveDetails[msg.save_id]) {
              void get().loadSaveDetail(msg.save_id);
            }
            return;
          }
          case 'favorite_items': {
            set({ favoriteItems: msg.items });
            return;
          }
          case 'pong':
            return;
        }
      },
    };
  };
}
