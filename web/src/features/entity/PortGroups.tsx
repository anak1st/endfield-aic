/**
 * 物理端口分组展示：传送带 / 管道各成一组，组内再分入 / 出（激活归入）。
 *
 * 两种排布：
 * - `dialog`：实体弹窗内按通道分成左右两列（入 / 出），通道内入与出皆空时整行隐藏；
 * - `sidebar`：图鉴右侧窄栏只列出非空组，坐标标签换行排列，空组整段不渲染。
 */

import {
  CANVAS_PALETTE,
  cssHex,
  directionZh,
} from '@/domain/view/palette';
import type { PortDef } from '@/domain/model/catalog';

interface PortGroupsProps {
  ports: PortDef[];
  variant: 'dialog' | 'sidebar';
}

/** 端口流向的短标签与识别色（与画布端口诊断层同源）。 */
const FLOW_STYLES = {
  input: { label: '入', color: cssHex(CANVAS_PALETTE.portInput) },
  output: { label: '出', color: cssHex(CANVAS_PALETTE.portOutput) },
  activation_input: { label: '激活', color: cssHex(CANVAS_PALETTE.portActivation) },
} as const;

/** 端口通道：传送带与管道各成一行。 */
const CHANNELS = [
  { kind: 'belt', label: '传送带' },
  { kind: 'pipe', label: '管道' },
] as const;

/** 按通道拆出非输出（入 / 激活）与输出两组端口。 */
function splitPorts(ports: PortDef[], kind: 'belt' | 'pipe') {
  return {
    inputs: ports.filter((port) => port.kind === kind && port.flow !== 'output'),
    outputs: ports.filter((port) => port.kind === kind && port.flow === 'output'),
  };
}

/** 弹窗内的单个端口：流向识别点 + 流向文案 + 坐标与朝向。 */
function DialogPortChip({ port }: { port: PortDef }) {
  const flow = FLOW_STYLES[port.flow];
  return (
    <div className="flex min-w-0 items-center gap-2 border border-border bg-background/60 px-2 py-1 text-3xs">
      <span
        className="h-1.5 w-1.5 shrink-0 rounded-full"
        style={{ backgroundColor: flow.color }}
      />
      <span className="shrink-0 font-mono">{flow.label}</span>
      <span className="font-mono ml-auto truncate text-muted-foreground">
        ({port.x},{port.y}) {directionZh(port.dir)}
      </span>
    </div>
  );
}

/** 弹窗排布：按通道展示左右两列（入 / 出），通道内无任何端口时整行隐藏。 */
function DialogPortGroups({ ports }: { ports: PortDef[] }) {
  return (
    <div className="space-y-3">
      {CHANNELS.map(({ kind, label }) => {
        const { inputs, outputs } = splitPorts(ports, kind);
        const rowCount = Math.max(inputs.length, outputs.length);
        if (rowCount === 0) return null;
        return (
          <div key={kind} className="space-y-1">
            <div className="grid grid-cols-2 gap-x-2 text-3xs text-muted-foreground">
              <span>{label}入</span>
              <span>{label}出</span>
            </div>
            <div className="grid grid-cols-2 gap-x-2 gap-y-1">
              {Array.from({ length: rowCount }).flatMap((_, index) => [
                inputs[index] ? (
                  <DialogPortChip key={`in-${index}`} port={inputs[index]} />
                ) : (
                  <span key={`in-${index}`} />
                ),
                outputs[index] ? (
                  <DialogPortChip key={`out-${index}`} port={outputs[index]} />
                ) : (
                  <span key={`out-${index}`} />
                ),
              ])}
            </div>
          </div>
        );
      })}
    </div>
  );
}

/** 侧栏排布：只渲染非空组，坐标标签按行换行。 */
function SidebarPortGroups({ ports }: { ports: PortDef[] }) {
  const groups = CHANNELS.flatMap(({ kind, label }) => {
    const { inputs, outputs } = splitPorts(ports, kind);
    return [
      { key: `${kind}-in`, title: `${label}入`, ports: inputs },
      { key: `${kind}-out`, title: `${label}出`, ports: outputs },
    ].filter((group) => group.ports.length > 0);
  });

  return (
    <div className="space-y-2">
      {groups.map((group) => (
        <div key={group.key}>
          <div className="text-3xs text-muted-foreground">{group.title}</div>
          <div className="mt-1 flex flex-wrap gap-1">
            {group.ports.map((port) => {
              const flow = FLOW_STYLES[port.flow];
              return (
                <span
                  key={`${port.x}-${port.y}-${port.dir}`}
                  className="inline-flex items-center gap-1 border border-border bg-background/60 px-1.5 py-0.5 text-3xs"
                >
                  <span
                    className="h-1.5 w-1.5 shrink-0 rounded-full"
                    style={{ backgroundColor: flow.color }}
                  />
                  {port.flow === 'activation_input' && (
                    <span style={{ color: flow.color }}>激活</span>
                  )}
                  <span className="font-mono text-muted-foreground">
                    ({port.x},{port.y}) {directionZh(port.dir)}
                  </span>
                </span>
              );
            })}
          </div>
        </div>
      ))}
    </div>
  );
}

export function PortGroups({ ports, variant }: PortGroupsProps) {
  return variant === 'dialog' ? (
    <DialogPortGroups ports={ports} />
  ) : (
    <SidebarPortGroups ports={ports} />
  );
}
