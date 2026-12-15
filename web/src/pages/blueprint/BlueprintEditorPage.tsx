/**
 * 蓝图预览全屏页（`/blueprints/:source/:id`）：
 *
 * 按来源（`builtin` / `user`）与文件 ID 加载单张蓝图，复用 2D 静态画布与右侧检视面板。
 */

import { Eye, Pencil } from 'lucide-react';
import { useEffect } from 'react';
import { Navigate, useNavigate, useParams } from 'react-router';
import type { BlueprintSource } from '@/domain/types';
import { BlueprintPage } from '@/pages/blueprint/BlueprintPage';
import { BLUEPRINTS_PATH } from '@/shell/routes';
import { useBlueprintStore } from '@/store/blueprintStore';
import { PageHeader } from '@/ui/PageHeader';

function parseSource(raw?: string): BlueprintSource | null {
  if (raw === 'builtin' || raw === 'user') return raw;
  return null;
}

export function BlueprintEditorPage() {
  const { source: rawSource, id } = useParams<{
    source: string;
    id: string;
  }>();
  const source = parseSource(rawSource);
  const navigate = useNavigate();

  const activeDetail = useBlueprintStore((s) => s.activeDetail);
  const entries = useBlueprintStore((s) => s.entries);
  const loadBlueprints = useBlueprintStore((s) => s.loadBlueprints);
  const selectBlueprint = useBlueprintStore((s) => s.selectBlueprint);

  useEffect(() => {
    void loadBlueprints();
  }, [loadBlueprints]);

  useEffect(() => {
    if (!source || !id) return;
    void selectBlueprint(source, id);
  }, [source, id, selectBlueprint]);

  if (!source || !id) {
    return <Navigate to={BLUEPRINTS_PATH} replace />;
  }

  const matchedDetail =
    activeDetail && activeDetail.source === source && activeDetail.id === id
      ? activeDetail
      : null;
  const summary = entries.find(
    (item) => item.source === source && item.id === id,
  );
  const title =
    matchedDetail?.blueprint.info?.name?.trim() ||
    summary?.info?.name?.trim() ||
    id;
  const tags =
    matchedDetail?.blueprint.info?.tags ?? summary?.info?.tags ?? [];
  const subtitle =
    tags.length > 0
      ? `${source === 'user' ? '用户自建' : '内置'} · ${tags.join(' / ')}`
      : `${source === 'user' ? '用户自建' : '内置'} / ${id}`;

  return (
    <div className="flex h-full min-h-0 flex-1 flex-col overflow-hidden bg-card">
      <PageHeader
        backLabel="蓝图库"
        backTitle="返回蓝图库 (ESC)"
        onBack={() => navigate(BLUEPRINTS_PATH)}
        title={title}
        subtitle={subtitle}
        actions={
          <div className="inline-flex h-7 items-center rounded-[2px] border border-border bg-muted p-0.5">
            <span className="inline-flex h-full items-center gap-1.5 rounded-[1px] bg-card px-2.5 text-xs font-medium text-foreground shadow-[inset_0_-2px_0_0_var(--signal)]">
              <Eye className="h-3.5 w-3.5" />
              <span>预览</span>
            </span>
            <button
              type="button"
              disabled
              title="蓝图只读预览；建造与生成蓝图请在游戏主舞台中完成"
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
            void selectBlueprint(source, id);
          }}
        />
      </div>
    </div>
  );
}
