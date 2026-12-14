/**
 * 蓝图预览与编辑全屏页（`/blueprints/:region/:zone`）：
 *
 * 按路由参数加载目标蓝图，复用蓝图画布与检视面板，并预留预览 / 编辑模式切换。
 */

import { Eye, Pencil } from 'lucide-react';
import { useEffect } from 'react';
import { Navigate, useNavigate, useParams } from 'react-router';
import { BlueprintPage } from '@/pages/blueprint/BlueprintPage';
import { BLUEPRINTS_PATH } from '@/shell/routes';
import { useBlueprintStore } from '@/store/blueprintStore';
import { PageHeader } from '@/ui/PageHeader';

export function BlueprintEditorPage() {
  const { region, zone } = useParams<{ region: string; zone: string }>();
  const navigate = useNavigate();

  const availableRegions = useBlueprintStore((s) => s.availableRegions);
  const loadRegions = useBlueprintStore((s) => s.loadRegions);
  const selectBase = useBlueprintStore((s) => s.selectBase);

  useEffect(() => {
    void loadRegions();
  }, [loadRegions]);

  useEffect(() => {
    if (!region || !zone) return;
    void selectBase(region, zone);
  }, [region, zone, selectBase]);

  if (!region || !zone) {
    return <Navigate to={BLUEPRINTS_PATH} replace />;
  }

  const regionSummary = availableRegions.find((item) => item.region === region);
  const baseSummary = regionSummary?.bases.find((item) => item.zone === zone);

  return (
    <div className="flex h-full min-h-0 flex-1 flex-col overflow-hidden bg-card">
      <PageHeader
        backLabel="蓝图库"
        backTitle="返回蓝图库 (ESC)"
        onBack={() => navigate(BLUEPRINTS_PATH)}
        title={baseSummary?.base_name ?? zone}
        subtitle={`${regionSummary?.name ?? region} / ${baseSummary?.zone_name ?? zone}`}
        actions={
          <div className="inline-flex h-7 items-center rounded-[2px] border border-border bg-muted p-0.5">
            <span className="inline-flex h-full items-center gap-1.5 rounded-[1px] bg-card px-2.5 text-xs font-medium text-foreground shadow-[inset_0_-2px_0_0_var(--signal)]">
              <Eye className="h-3.5 w-3.5" />
              <span>预览</span>
            </span>
            <button
              type="button"
              disabled
              title="编辑交互设计中，暂未开放"
              className="inline-flex h-full items-center gap-1.5 rounded-[1px] px-2.5 text-xs font-medium text-muted-foreground opacity-50 cursor-not-allowed"
            >
              <Pencil className="h-3.5 w-3.5" />
              <span>编辑</span>
            </button>
          </div>
        }
      />

      <div className="flex min-h-0 flex-1 overflow-hidden">
        <BlueprintPage
          onRetry={() => {
            void selectBase(region, zone);
          }}
        />
      </div>
    </div>
  );
}
