/**
 * 实时游戏会话的 WebSocket 传输客户端（单人单连接模型）。
 *
 * 负责连接代次隔离、退避重连、命令回执超时与 `4001 (superseded)` 接管态收敛；
 * 不持有任何 React 或业务状态，由 `gameStore` 注入回调消费。
 */

import type { ClientMessage, ServerMessage } from '@/domain/model/game';

/** 服务端通知本连接已被其他窗口接管的专用关闭码（收到后停止自动重连）。 */
export const WS_CLOSE_SUPERSEDED = 4001;

export type WsConnectionStatus =
  | 'idle'
  | 'connecting'
  | 'connected'
  | 'reconnecting'
  | 'superseded';

interface PendingCommand {
  resolve: () => void;
  reject: (err: Error) => void;
  timer: ReturnType<typeof setTimeout>;
}

export interface GameTransportCallbacks {
  onStatusChange: (status: WsConnectionStatus) => void;
  onMessage: (msg: ServerMessage) => void;
  onSuperseded?: () => void;
}

/** 构造指向当前站点同源的 `/api/session/ws` 地址。 */
function buildSessionWsUrl(): string {
  const proto = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
  return `${proto}//${window.location.host}/api/session/ws`;
}

/** 封装实时会话 WebSocket 连接生命周期、命令回执与防互踢接管语义。 */
export class GameSessionTransport {
  private socket: WebSocket | null = null;
  private socketGen = 0;
  private reconnectTimer: ReturnType<typeof setTimeout> | null = null;
  private reconnectAttempt = 0;
  private manualDisconnected = true;
  private reqSeq = 0;
  private readonly pending = new Map<string, PendingCommand>();
  private readonly callbacks: GameTransportCallbacks;

  constructor(callbacks: GameTransportCallbacks) {
    this.callbacks = callbacks;
  }

  /** 建立或恢复连接（在 `superseded` 状态下调用即主动重新接管会话）。 */
  connect(): void {
    this.manualDisconnected = false;
    this.clearReconnectTimer();
    this.openSocket();
  }

  /** 主动断开连接并清理全部待回执命令与重连定时器。 */
  disconnect(): void {
    this.manualDisconnected = true;
    this.socketGen += 1;
    this.clearReconnectTimer();
    this.reconnectAttempt = 0;
    const oldSocket = this.socket;
    this.socket = null;
    if (oldSocket) {
      oldSocket.close();
    }
    this.rejectAllPending('已主动断开连接');
    this.callbacks.onStatusChange('idle');
  }

  /** 当前连接是否处于可发送消息的打开状态。 */
  isOpen(): boolean {
    return this.socket !== null && this.socket.readyState === WebSocket.OPEN;
  }

  /** 发送上行命令并在携带 `req_id` 时等待对应 `ack` 回执。 */
  send(msg: ClientMessage): Promise<void> {
    const sock = this.socket;
    if (!sock || sock.readyState !== WebSocket.OPEN) {
      return Promise.reject(new Error('游戏尚未连接，请稍后重试'));
    }
    const reqId = `req-${++this.reqSeq}`;
    const payload =
      msg.type === 'ping' ? msg : { ...msg, req_id: msg.req_id ?? reqId };
    const id = 'req_id' in payload ? payload.req_id : undefined;

    if (!id) {
      sock.send(JSON.stringify(payload));
      return Promise.resolve();
    }

    return new Promise<void>((resolve, reject) => {
      const timer = setTimeout(() => {
        this.pending.delete(id);
        reject(new Error('操作响应超时'));
      }, 8000);
      this.pending.set(id, { resolve, reject, timer });
      sock.send(JSON.stringify(payload));
    });
  }

  /** 处理服务端下发的 `ack` 回执；若命中待决命令则兑现并返回 `true`。 */
  resolveAck(reqId: string | undefined, ok: boolean, error?: string): boolean {
    if (!reqId) return false;
    const entry = this.pending.get(reqId);
    if (!entry) return false;
    clearTimeout(entry.timer);
    this.pending.delete(reqId);
    if (ok) {
      entry.resolve();
    } else {
      entry.reject(new Error(error ?? '操作执行失败'));
    }
    return true;
  }

  private clearReconnectTimer(): void {
    if (this.reconnectTimer !== null) {
      clearTimeout(this.reconnectTimer);
      this.reconnectTimer = null;
    }
  }

  private rejectAllPending(reason: string): void {
    for (const [, entry] of this.pending) {
      clearTimeout(entry.timer);
      entry.reject(new Error(reason));
    }
    this.pending.clear();
  }

  private scheduleReconnect(): void {
    if (this.manualDisconnected) return;
    if (this.reconnectTimer !== null) return;
    const delay = Math.min(500 * 2 ** this.reconnectAttempt, 4000);
    this.reconnectAttempt += 1;
    this.callbacks.onStatusChange('reconnecting');
    this.reconnectTimer = setTimeout(() => {
      this.reconnectTimer = null;
      this.openSocket();
    }, delay);
  }

  private openSocket(): void {
    if (this.manualDisconnected || typeof WebSocket === 'undefined') return;
    if (
      this.socket &&
      (this.socket.readyState === WebSocket.OPEN ||
        this.socket.readyState === WebSocket.CONNECTING)
    ) {
      return;
    }

    this.callbacks.onStatusChange(
      this.reconnectAttempt === 0 ? 'connecting' : 'reconnecting',
    );
    const gen = ++this.socketGen;
    const sock = new WebSocket(buildSessionWsUrl());
    this.socket = sock;

    sock.onopen = () => {
      if (this.socket !== sock || gen !== this.socketGen) return;
      this.reconnectAttempt = 0;
      this.callbacks.onStatusChange('connected');
    };

    sock.onmessage = (ev) => {
      if (this.socket !== sock || gen !== this.socketGen) return;
      if (typeof ev.data !== 'string') return;
      try {
        const msg = JSON.parse(ev.data) as ServerMessage;
        this.callbacks.onMessage(msg);
      } catch {
        // 忽略非法 JSON 帧
      }
    };

    sock.onclose = (ev) => {
      if (this.socket !== sock || gen !== this.socketGen) return;
      this.socket = null;

      if (ev?.code === WS_CLOSE_SUPERSEDED) {
        // 已被其他窗口接管：禁止自动重连，避免两个标签页无限互踢
        this.manualDisconnected = true;
        this.clearReconnectTimer();
        this.reconnectAttempt = 0;
        this.rejectAllPending('已在其他窗口打开，本窗口同步已暂停');
        this.callbacks.onStatusChange('superseded');
        this.callbacks.onSuperseded?.();
        return;
      }

      this.rejectAllPending('实时连接已断开');
      if (!this.manualDisconnected) {
        this.scheduleReconnect();
      } else {
        this.callbacks.onStatusChange('idle');
      }
    };

    sock.onerror = () => {
      // 由 onclose 统一收敛状态
    };
  }
}
