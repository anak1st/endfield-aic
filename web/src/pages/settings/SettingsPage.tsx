/**
 * 设置全屏页：由 ESC 主菜单进入，管理本地蓝图刷新与基础运行信息。
 */

import { ArrowLeft, RefreshCw } from 'lucide-react';
import { useState } from 'react';
import { useNavigate } from 'react-router';
import { GAME_PATH } from '@/shell/routes';
import { useBlueprintStore } from '@/store/blueprintStore';
import { Button } from '@/ui/Button';
import { ScrollArea } from '@/ui/ScrollArea';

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
      <header className="flex h-12 shrink-0 items-center justify-between border-b border-border bg-card px-4">
        <div className="flex items-center gap-2.5">
          <Button
            size="sm"
            variant="ghost"
            onClick={() => navigate(GAME_PATH)}
            title="返回游戏 (ESC)"
          >
            <ArrowLeft className="h-3.5 w-3.5" />
            <span>返回游戏</span>
          </Button>
          <span className="h-4 w-px bg-border" />
          <h1 className="text-sm font-semibold text-foreground">设置</h1>
        </div>
        <span className="font-mono text-3xs text-muted-foreground">
          SETTINGS
        </span>
      </header>

      <ScrollArea className="flex-1">
        <div className="mx-auto max-w-2xl space-y-4 p-6">
          <section className="border border-border bg-card p-4">
            <h2 className="text-xs font-semibold text-foreground">本地数据</h2>
            <p className="mt-1 text-2xs text-muted-foreground">
              重新从本地服务加载各地区蓝图摘要并清空前端缓存。
            </p>
            <div className="mt-3 flex items-center gap-3">
              <Button
                variant="outline"
                disabled={loading}
                onClick={() => void handleReload()}
              >
                <RefreshCw className="h-3.5 w-3.5" />
                <span>{loading ? '正在刷新...' : '重新加载蓝图'}</span>
              </Button>
              {reloadedAt && (
                <span className="font-mono text-3xs text-muted-foreground">
                  已刷新 ({reloadedAt})
                </span>
              )}
            </div>
          </section>

          <section className="border border-border bg-card p-4">
            <h2 className="text-xs font-semibold text-foreground">关于</h2>
            <p className="font-mono mt-1 text-2xs text-muted-foreground">
              ENDFIELD AIC · 本地离线数据 · 静态定义随构建期导入
            </p>
          </section>
        </div>
      </ScrollArea>
    </div>
  );
}
