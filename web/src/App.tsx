/**
 * 路由表：主界面与图鉴两个一级页面；蓝图在主界面内以弹窗打开。
 */

import { Navigate, Route, Routes } from 'react-router';
import { HomePage } from '@/pages/home/HomePage';
import { GalleryPage } from '@/pages/gallery/GalleryPage';
import { Shell } from '@/shell/Shell';
import { HOME_PATH } from '@/shell/routes';

export function App() {
  return (
    <Routes>
      <Route element={<Shell />}>
        <Route index element={<HomePage />} />
        <Route path="gallery" element={<GalleryPage />} />
        <Route path="blueprint" element={<Navigate to={HOME_PATH} replace />} />
        <Route path="*" element={<Navigate to={HOME_PATH} replace />} />
      </Route>
    </Routes>
  );
}

export default App;
