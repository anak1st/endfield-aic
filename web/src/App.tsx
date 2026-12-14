/**
 * 路由表：默认游戏主页与由主菜单进入的全屏功能页（图鉴、设置）。
 */

import { Navigate, Route, Routes } from 'react-router';
import { GalleryPage } from '@/pages/gallery/GalleryPage';
import { GamePage } from '@/pages/game/GamePage';
import { SettingsPage } from '@/pages/settings/SettingsPage';
import { Shell } from '@/shell/Shell';
import { GAME_PATH } from '@/shell/routes';

export function App() {
  return (
    <Routes>
      <Route element={<Shell />}>
        <Route index element={<GamePage />} />
        <Route path="gallery" element={<GalleryPage />} />
        <Route path="settings" element={<SettingsPage />} />
        <Route path="*" element={<Navigate to={GAME_PATH} replace />} />
      </Route>
    </Routes>
  );
}

export default App;
