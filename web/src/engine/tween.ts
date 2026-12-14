/**
 * 极简补间：由渲染循环的 `update(now)` 驱动，支持单段缓动、中途取消与完成回调。
 *
 * 画布侧只保留这一种动画原语（相机、视图旋转复用），不引入额外动画依赖；
 * DOM 侧过渡仍交给 CSS `transition`，两者各用各的原生机制。
 */

/** 缓动函数：输入 `[0, 1]` 进度，输出插值权重。 */
export type Easing = (progress: number) => number;

/** 先快后慢的三次缓出，适合相机与视图旋转。 */
export const easeOutCubic: Easing = (p) => 1 - Math.pow(1 - p, 3);

export interface TweenStep {
  duration: number;
  easing?: Easing;
  /** 每帧回调，参数为已缓动的 `[0, 1]` 进度。 */
  onUpdate: (eased: number) => void;
  /** 正常走完时回调一次（被取消不触发）。 */
  onDone?: () => void;
}

/** 单段补间句柄：同一实例任意时刻至多存在一个活动动画。 */
export interface TweenHandle {
  start(step: TweenStep): void;
  cancel(): void;
  /** 由渲染循环每帧调用，推进当前动画。 */
  update(now: number): void;
  readonly active: boolean;
}

export function createTween(): TweenHandle {
  let step: TweenStep | null = null;
  let startedAt = 0;

  return {
    get active() {
      return step !== null;
    },
    start(next) {
      if (next.duration <= 0) {
        step = null;
        next.onUpdate(1);
        next.onDone?.();
        return;
      }
      step = next;
      startedAt = performance.now();
      // 立即以 0 进度对齐起始状态，避免第一帧出现跳变
      next.onUpdate(0);
    },
    cancel() {
      step = null;
    },
    update(now) {
      if (!step) return;
      const raw =
        step.duration <= 0
          ? 1
          : Math.min(1, Math.max(0, (now - startedAt) / step.duration));
      const eased = (step.easing ?? easeOutCubic)(raw);
      step.onUpdate(eased);
      if (raw >= 1) {
        const done = step.onDone;
        step = null;
        done?.();
      }
    },
  };
}
