/**
 * 主菜单磁贴专用的极简工业线框装饰图形与网格样式。
 */

import type { CSSProperties } from 'react';

/** 蓝图库磁贴右侧淡出的工程细网格底纹。 */
export const BLUEPRINT_GRID_DECOR_STYLE: CSSProperties = {
  backgroundImage:
    'linear-gradient(to right, rgba(20, 22, 25, 0.06) 1px, transparent 1px), linear-gradient(to bottom, rgba(20, 22, 25, 0.06) 1px, transparent 1px)',
  backgroundSize: '18px 18px',
  maskImage:
    'linear-gradient(to left, rgba(0,0,0,0.95) 0%, rgba(0,0,0,0.35) 55%, transparent 92%)',
  WebkitMaskImage:
    'linear-gradient(to left, rgba(0,0,0,0.95) 0%, rgba(0,0,0,0.35) 55%, transparent 92%)',
};

/** 02 存档管理：时间线磁道与快照节点线框装饰。 */
export function ArchiveTimelineDecor() {
  return (
    <svg
      aria-hidden
      viewBox="0 0 180 100"
      fill="none"
      className="pointer-events-none absolute bottom-1 right-2 h-24 w-44 text-foreground/[0.09] transition-colors duration-200 group-hover:text-foreground/[0.16]"
    >
      <path d="M24 26 H162" stroke="currentColor" strokeWidth="1.2" />
      <path d="M46 52 H162" stroke="currentColor" strokeWidth="1.2" />
      <path d="M68 78 H162" stroke="currentColor" strokeWidth="1.2" />
      <path
        d="M84 26 V52 M118 52 V78"
        stroke="currentColor"
        strokeWidth="1"
        strokeDasharray="3 2"
      />
      <circle cx="52" cy="26" r="3" stroke="currentColor" strokeWidth="1.2" />
      <circle cx="84" cy="26" r="3" fill="currentColor" />
      <circle cx="118" cy="52" r="3" fill="currentColor" />
      <circle cx="92" cy="78" r="2.5" stroke="currentColor" strokeWidth="1.2" />
      <rect
        x="144"
        y="21"
        width="10"
        height="10"
        className="fill-foreground/20 transition-colors duration-200 group-hover:fill-signal"
      />
      <rect
        x="146"
        y="48"
        width="8"
        height="8"
        stroke="currentColor"
        strokeWidth="1.1"
      />
    </svg>
  );
}

/** 03 蓝图库：抽象工厂图纸线框装饰。 */
export function BlueprintSchematicDecor() {
  return (
    <svg
      aria-hidden
      viewBox="0 0 200 110"
      fill="none"
      className="pointer-events-none absolute bottom-1 right-2 h-24 w-44 text-foreground/[0.09] transition-colors duration-200 group-hover:text-foreground/[0.16]"
    >
      <rect
        x="22"
        y="16"
        width="42"
        height="30"
        stroke="currentColor"
        strokeWidth="1.2"
      />
      <rect
        x="27"
        y="21"
        width="32"
        height="20"
        stroke="currentColor"
        strokeWidth="0.7"
        strokeDasharray="3 2"
      />
      <rect
        x="108"
        y="12"
        width="52"
        height="36"
        stroke="currentColor"
        strokeWidth="1.2"
      />
      <rect
        x="122"
        y="68"
        width="60"
        height="28"
        stroke="currentColor"
        strokeWidth="1.2"
      />
      <rect
        x="48"
        y="70"
        width="34"
        height="24"
        stroke="currentColor"
        strokeWidth="1.2"
      />
      <path d="M64 31 H108" stroke="currentColor" strokeWidth="1.2" />
      <path d="M134 48 V68" stroke="currentColor" strokeWidth="1.2" />
      <path d="M82 82 H122" stroke="currentColor" strokeWidth="1.2" />
      <path d="M44 46 V58 H65 V70" stroke="currentColor" strokeWidth="1.2" />
      <circle cx="64" cy="31" r="2.2" fill="currentColor" />
      <circle cx="108" cy="31" r="2.2" fill="currentColor" />
      <circle cx="134" cy="48" r="2.2" fill="currentColor" />
      <rect
        x="156"
        y="9"
        width="7"
        height="7"
        className="fill-foreground/20 transition-colors duration-200 group-hover:fill-signal"
      />
    </svg>
  );
}

/** 04 配方分析：有向配平汇流树线框装饰。 */
export function PlannerFlowDecor() {
  return (
    <svg
      aria-hidden
      viewBox="0 0 180 100"
      fill="none"
      className="pointer-events-none absolute bottom-1 right-2 h-24 w-44 text-foreground/[0.09] transition-colors duration-200 group-hover:text-foreground/[0.16]"
    >
      <rect
        x="22"
        y="16"
        width="30"
        height="20"
        stroke="currentColor"
        strokeWidth="1.2"
      />
      <rect
        x="22"
        y="62"
        width="30"
        height="20"
        stroke="currentColor"
        strokeWidth="1.2"
      />
      <rect
        x="82"
        y="38"
        width="34"
        height="24"
        stroke="currentColor"
        strokeWidth="1.2"
      />
      <path d="M52 26 H67 V46 H82" stroke="currentColor" strokeWidth="1.2" />
      <path d="M52 72 H67 V54 H82" stroke="currentColor" strokeWidth="1.2" />
      <path d="M116 50 H144" stroke="currentColor" strokeWidth="1.2" />
      <rect
        x="144"
        y="38"
        width="22"
        height="24"
        stroke="currentColor"
        strokeWidth="1.2"
      />
      <rect
        x="149"
        y="43"
        width="12"
        height="14"
        className="fill-foreground/20 transition-colors duration-200 group-hover:fill-signal"
      />
      <circle cx="67" cy="50" r="2.2" fill="currentColor" />
    </svg>
  );
}

/** 05 设置：精密三轨刻度与滑块线框装饰。 */
export function SettingsDialDecor() {
  return (
    <svg
      aria-hidden
      viewBox="0 0 180 100"
      fill="none"
      className="pointer-events-none absolute bottom-1 right-2 h-24 w-44 text-foreground/[0.09] transition-colors duration-200 group-hover:text-foreground/[0.16]"
    >
      <path d="M32 24 H160" stroke="currentColor" strokeWidth="1.2" />
      <path d="M32 50 H160" stroke="currentColor" strokeWidth="1.2" />
      <path d="M32 76 H160" stroke="currentColor" strokeWidth="1.2" />
      <path
        d="M52 19 V29 M96 19 V29 M140 19 V29 M74 45 V55 M118 45 V55 M62 71 V81 M128 71 V81"
        stroke="currentColor"
        strokeWidth="0.9"
      />
      <rect
        x="70"
        y="18"
        width="14"
        height="12"
        fill="var(--card)"
        stroke="currentColor"
        strokeWidth="1.2"
      />
      <rect
        x="114"
        y="44"
        width="16"
        height="12"
        className="fill-foreground/20 stroke-current transition-colors duration-200 group-hover:fill-signal"
        strokeWidth="1.2"
      />
      <rect
        x="86"
        y="70"
        width="14"
        height="12"
        fill="var(--card)"
        stroke="currentColor"
        strokeWidth="1.2"
      />
    </svg>
  );
}
