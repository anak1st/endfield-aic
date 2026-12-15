/**
 * 路由表：游戏主页（含开始界面）与全屏功能页面（存档管理、蓝图库、蓝图预览与编辑、图鉴、配方分析、设置）。
 */

import { Navigate, Route, Routes } from 'react-router';
import { BlueprintPreviewPage } from '@/pages/blueprint/BlueprintPreviewPage';
import { BlueprintLibraryPage } from '@/pages/blueprint/BlueprintLibraryPage';
import { GalleryPage } from '@/pages/gallery/GalleryPage';
import { GamePage } from '@/pages/game/GamePage';
import { PlanPage } from '@/pages/plan/PlanPage';
import { SavesPage } from '@/pages/saves/SavesPage';
import { SettingsPage } from '@/pages/settings/SettingsPage';
import { Shell } from '@/shell/Shell';
import { GAME_PATH } from '@/shell/routes';

export function App() {
  return (
    <Routes>
      <Route element={<Shell />}>
        <Route index element={<GamePage />} />
        <Route path="saves" element={<SavesPage />} />
        <Route path="blueprints" element={<BlueprintLibraryPage />} />
        <Route
          path="blueprints/:source/:id"
          element={<BlueprintPreviewPage />}
        />
        <Route path="gallery" element={<GalleryPage />} />
        <Route path="plan" element={<PlanPage />} />
        <Route path="settings" element={<SettingsPage />} />
        <Route path="*" element={<Navigate to={GAME_PATH} replace />} />
      </Route>
    </Routes>
  );
}
