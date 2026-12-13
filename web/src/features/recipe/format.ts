/**
 * 配方与物品数值的展示格式化辅助（纯函数，便于复用与后续单测）。
 */

/** 格式化单周期数量：整数直接展示，小数保留至多两位并去掉尾随零。 */
export function formatAmount(amount: number): string {
  if (Number.isInteger(amount)) return String(amount);
  return amount.toFixed(2).replace(/\.?0+$/, '');
}

/** 格式化每分钟速率：整数直接展示，小数保留一位。 */
export function formatPerMin(perMin: number): string {
  if (!Number.isFinite(perMin)) return '0';
  if (Number.isInteger(perMin)) return String(perMin);
  return perMin.toFixed(1);
}
