/**
 * 存档列表读取状态：统一开始界面与存档管理页对加载、失败和空列表的判定。
 */

/** 存档列表当前展示状态。 */
export type SaveListStatus = 'loading' | 'error' | 'empty' | 'ready';

/**
 * 根据列表请求状态判定展示状态。
 *
 * 只有请求已结束、没有错误且结果为空时才归为 `empty`，
 * 避免读取失败或仍在加载时被界面误报为“暂无存档”。
 */
export function resolveSaveListStatus(input: {
  loading: boolean;
  error: string | null;
  count: number;
}): SaveListStatus {
  if (input.loading) return 'loading';
  if (input.error !== null) return 'error';
  return input.count === 0 ? 'empty' : 'ready';
}
