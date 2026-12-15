/**
 * 开始界面右侧的抽象几何构图。
 *
 * 以信号黄圆盘、深色拱形、细线基准圆与点阵构成纯视觉平衡，不承载术语或数据；
 * 图形上下边缘与左侧菜单块对齐，成为开始页的静默背景重心。
 */

export function StartScreenArtwork() {
  return (
    <aside
      aria-hidden
      className="aic-tile-in relative hidden w-full max-w-[540px] justify-self-end lg:block"
    >
      <svg
        viewBox="0 0 540 500"
        fill="none"
        preserveAspectRatio="none"
        className="h-full w-full"
      >
        <defs>
          <pattern
            id="aic-start-dot-grid"
            width="18"
            height="18"
            patternUnits="userSpaceOnUse"
          >
            <circle cx="2" cy="2" r="1.5" fill="#141619" fillOpacity="0.28" />
          </pattern>
          <clipPath id="aic-start-arch-clip">
            <path d="M104 500V198A66 66 0 0 1 236 198V500Z" />
          </clipPath>
        </defs>

        {/* 细线基准圆形成松散的构图容器 */}
        <circle
          cx="310"
          cy="240"
          r="215"
          stroke="#141619"
          strokeOpacity="0.1"
        />
        <circle
          cx="310"
          cy="240"
          r="238"
          stroke="#141619"
          strokeOpacity="0.055"
          strokeDasharray="2 11"
        />

        {/* 左侧深色拱形，内部保留三条细缝 */}
        <path d="M104 500V198A66 66 0 0 1 236 198V500Z" fill="#141619" />
        <g clipPath="url(#aic-start-arch-clip)">
          <rect
            x="138"
            y="258"
            width="64"
            height="3"
            fill="#f3f4f6"
            fillOpacity="0.24"
          />
          <rect
            x="138"
            y="276"
            width="64"
            height="3"
            fill="#f3f4f6"
            fillOpacity="0.24"
          />
          <rect
            x="138"
            y="294"
            width="64"
            height="3"
            fill="#f3f4f6"
            fillOpacity="0.24"
          />
        </g>

        {/* 主视觉：覆盖拱形右肩的信号黄圆盘 */}
        <circle cx="339" cy="225" r="116" fill="#ffe100" />
        <circle
          cx="339"
          cy="225"
          r="116"
          stroke="#141619"
          strokeOpacity="0.12"
        />

        {/* 右下角点阵 */}
        <rect
          x="350"
          y="398"
          width="162"
          height="72"
          fill="url(#aic-start-dot-grid)"
        />

        {/* 边角点缀 */}
        <rect x="104" y="0" width="20" height="20" fill="#ffe100" />
        <path
          d="M470 58H492M481 47V69"
          stroke="#141619"
          strokeWidth="2"
          strokeLinecap="square"
        />
        <circle cx="488" cy="444" r="13" stroke="#141619" strokeWidth="2" />
        <circle cx="488" cy="444" r="4" fill="#ffe100" />
      </svg>
    </aside>
  );
}
