/**
 * 顶部全局导航栏：品牌、一级页面切换与设置菜单。
 */

import { Home, Images } from 'lucide-react';
import { useLocation, useNavigate } from 'react-router';
import { GALLERY_PATH, HOME_PATH, isGalleryPath } from '@/shell/routes';
import { SettingsMenu } from './SettingsMenu';
import { Tabs, TabsList, TabsTrigger } from '@/ui/Tabs';
import { ToolbarDivider } from '@/ui/ToolbarDivider';

export function TopBar() {
  const { pathname } = useLocation();
  const navigate = useNavigate();
  const isGallery = isGalleryPath(pathname);

  return (
    <header className="relative z-30 flex h-11 shrink-0 items-center justify-between gap-3 border-b border-border bg-card px-4">
      <div className="flex min-w-0 items-center gap-2">
        <div className="flex shrink-0 items-center gap-2">
          <span className="h-3.5 w-1.5 bg-signal ring-1 ring-foreground/25" />
          <span className="font-mono text-xs font-semibold tracking-wider text-foreground">
            ENDFIELD // AIC
          </span>
        </div>

        <ToolbarDivider />

        <Tabs
          className="shrink-0"
          value={isGallery ? 'gallery' : 'home'}
          onValueChange={(value) =>
            navigate(value === 'gallery' ? GALLERY_PATH : HOME_PATH)
          }
        >
          <TabsList>
            <TabsTrigger value="home" className="gap-2">
              <Home className="h-3.5 w-3.5" />
              <span>主界面</span>
            </TabsTrigger>
            <TabsTrigger value="gallery" className="gap-2">
              <Images className="h-3.5 w-3.5" />
              <span>素材图鉴</span>
            </TabsTrigger>
          </TabsList>
        </Tabs>
      </div>

      <div className="flex shrink-0 items-center gap-2">
        <SettingsMenu />
      </div>
    </header>
  );
}
