/**
 * 工具栏竖线分隔符：高度与相邻工具栏控件一致，线宽、颜色与圆角在各工具栏中保持一致。
 *
 * 横向间距交给各工具栏自身容器的 `gap` 控制，本组件只定义线本身，避免出现两套间距口径。
 */
export function ToolbarDivider() {
  return (
    <span
      aria-hidden
      className="h-7 w-[1.5px] shrink-0 rounded-full bg-border"
    />
  );
}
