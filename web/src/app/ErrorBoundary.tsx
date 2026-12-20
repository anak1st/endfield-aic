/**
 * 全局错误边界：捕获渲染期未处理异常，避免整页白屏并提供恢复入口。
 */

import { AlertTriangle, RotateCcw } from 'lucide-react';
import { Component, type ErrorInfo, type ReactNode } from 'react';
import { Button } from '@/ui/Button';

interface ErrorBoundaryProps {
  children: ReactNode;
}

interface ErrorBoundaryState {
  error: Error | null;
}

export class ErrorBoundary extends Component<
  ErrorBoundaryProps,
  ErrorBoundaryState
> {
  state: ErrorBoundaryState = { error: null };

  static getDerivedStateFromError(error: Error): ErrorBoundaryState {
    return { error };
  }

  componentDidCatch(error: Error, info: ErrorInfo): void {
    console.error('[ErrorBoundary] 界面渲染异常:', error, info.componentStack);
  }

  private handleReset = () => {
    this.setState({ error: null });
  };

  render() {
    const { error } = this.state;
    if (!error) return this.props.children;

    return (
      <div className="flex h-screen w-screen items-center justify-center bg-background p-6 text-foreground">
        <div className="w-full max-w-md border border-border bg-card p-6 shadow-sm">
          <div className="flex items-center gap-2 font-mono text-2xs font-semibold uppercase tracking-wider text-destructive">
            <AlertTriangle className="h-4 w-4 shrink-0" />
            <span>RUNTIME FAULT // 终端界面异常</span>
          </div>
          <p className="mt-3 text-xs text-muted-foreground">
            界面出了点问题，服务端仍保留当前会话。你可以尝试恢复，或者刷新页面重新载入。
          </p>
          <pre className="mt-3 max-h-32 overflow-auto border border-border bg-muted/60 p-2.5 font-mono text-3xs text-foreground select-text">
            {error.message || '未知错误'}
          </pre>
          <div className="mt-4 flex items-center gap-2">
            <Button variant="default" onClick={this.handleReset}>
              <RotateCcw className="h-3.5 w-3.5" />
              <span>尝试恢复</span>
            </Button>
            <Button
              variant="outline"
              onClick={() => window.location.assign('/game')}
            >
              返回游戏
            </Button>
          </div>
        </div>
      </div>
    );
  }
}
