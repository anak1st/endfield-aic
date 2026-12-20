/**
 * 路由表：游戏主舞台同步加载，其余全屏功能页按路由懒加载以拆分首屏体积。
 */

import { Suspense, lazy } from 'react';
import { Navigate, Route, Routes } from 'react-router';
import { GamePage } from '@/pages/game/GamePage';
import { GameStartScreen } from '@/pages/game/GameStartScreen';
import { MainMenuPage } from '@/pages/menu/MainMenuPage';
import { Shell } from '@/app/Shell';
import { HOME_PATH } from '@/app/routes';

const SavesPage = lazy(() =>
  import('@/pages/saves/SavesPage').then((m) => ({ default: m.SavesPage })),
);
const BlueprintLibraryPage = lazy(() =>
  import('@/pages/blueprint/BlueprintLibraryPage').then((m) => ({
    default: m.BlueprintLibraryPage,
  })),
);
const BlueprintPreviewPage = lazy(() =>
  import('@/pages/blueprint/BlueprintPreviewPage').then((m) => ({
    default: m.BlueprintPreviewPage,
  })),
);
const GalleryPage = lazy(() =>
  import('@/pages/gallery/GalleryPage').then((m) => ({
    default: m.GalleryPage,
  })),
);
const PlanPage = lazy(() =>
  import('@/pages/plan/PlanPage').then((m) => ({ default: m.PlanPage })),
);
const SettingsPage = lazy(() =>
  import('@/pages/settings/SettingsPage').then((m) => ({
    default: m.SettingsPage,
  })),
);

function RouteLoadingFallback() {
  return (
    <div className="flex h-full w-full flex-1 items-center justify-center bg-background font-mono text-xs text-muted-foreground">
      LOADING...
    </div>
  );
}

export function App() {
  return (
    <Suspense fallback={<RouteLoadingFallback />}>
      <Routes>
        <Route element={<Shell />}>
          <Route index element={<GameStartScreen />} />
          <Route path="game" element={<GamePage />} />
          <Route path="menu" element={<MainMenuPage />} />
          <Route path="saves" element={<SavesPage />} />
          <Route path="blueprints" element={<BlueprintLibraryPage />} />
          <Route
            path="blueprints/:source/:id"
            element={<BlueprintPreviewPage />}
          />
          <Route path="gallery" element={<GalleryPage />} />
          <Route path="plan" element={<PlanPage />} />
          <Route path="settings" element={<SettingsPage />} />
          <Route path="*" element={<Navigate to={HOME_PATH} replace />} />
        </Route>
      </Routes>
    </Suspense>
  );
}
