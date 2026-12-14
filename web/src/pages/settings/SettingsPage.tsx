/**
 * 设置全屏页（`/settings`）：管理本地蓝图刷新与运行概况。
 */

import { RefreshCw } from 'lucide-react';
import { useState } from 'react';
import { useNavigate } from 'react-router';
import { BUILDINGS, ITEMS, RECIPES, REGIONS } from '@/domain/catalogData';
import { GAME_PATH } from '@/shell/routes';
import { useBlueprintStore } from '@/store/blueprintStore';
import { Button } from '@/ui/Button';
import { KVGrid, type KVEntry } from '@/ui/KVGrid';
import { PageHeader } from '@/ui/PageHeader';
import { ScrollArea } from '@/ui/ScrollArea';

const RUNTIME_SPECS: KVEntry[] = [
  { label: '运行模式', value: '后端常驻 · 切页不暂停' },
  { label: '地区预设', value: `${REGIONS.length} 个`, mono: true },
  { label: '静态设备', value: `${BUILDINGS.length} 项`, mono: true },
  { label: '静态物品', value: `${ITEMS.length} 项`, mono: true },
  { label: '静态配方', value: `${RECIPES.length} 条`, mono: true },
  { label: '目录交付', value: '构建期导入' },
];

export function SettingsPage() {
  const navigate = useNavigate();
  const loadRegions = useBlueprintStore((s) => s.loadRegions);
  const loading = useBlueprintStore((s) => s.loading);
  const [reloadedAt, setReloadedAt] = useState<string | null>(null);

  const handleReload = async () => {
    await loadRegions(true);
    setReloadedAt(new Date().toLocaleTimeString('zh-CN', { hour12: false }));
  };

  return (
    <div className="flex h-full min-h-0 flex-1 flex-col overflow-hidden bg-background">
      <PageHeader
        backLabel="返回游戏"
        onBack={() => navigate(GAME_PATH)}
        title="设置"
      />

      <ScrollArea className="flex-1">
        <div className="mx-auto max-w-2xl space-y-4 p-6">
          <section className="border border-border bg-card p-5">
            <h2 className="text-sm font-semibold text-foreground">本地蓝图数据</h2>
            <p className="mt-1 text-xs text-muted-foreground">
              重新从本地服务扫描各地区蓝图摘要并清空前端缓存。
            </p>
            <div className="mt-4 flex items-center gap-3">
              <Button
                size="default"
                variant="outline"
                disabled={loading}
                onClick={() => void handleReload()}
              >
                <RefreshCw
                  className={`h-3.5 w-3.5 ${loading ? 'animate-spin' : ''}`}
                />
                <span>{loading ? '正在刷新...' : '重新加载蓝图'}</span>
              </Button>
              {reloadedAt && (
                <span className="font-mono text-2xs text-muted-foreground">
                  已刷新 ({reloadedAt})
                </span>
              )}
            </div>
          </section>

          <section className="border border-border bg-card p-5">
            <h2 className="text-sm font-semibold text-foreground">运行概况</h2>
            <div className="mt-3">
              <KVGrid entries={RUNTIME_SPECS} />
            </div>
          </section>
        </div>
      </ScrollArea>
    </div>
  );
}
