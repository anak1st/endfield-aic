/**
 * 设备侧栏实时配置控件集：开关、数值框与两列配置行渲染。
 */

import { useEffect, useState } from 'react';
import type { DeviceConfigField } from '@/domain/view/deviceRuntime';
import { Z_LAYER } from '@/ui/layers';
import { Section } from '@/ui/Section';
import { Select } from '@/ui/Select';

/** 选项不超过该数量时使用分段按钮组，避免下拉框在少量选项时显得笨重。 */
const MAX_OPTIONS_FOR_BUTTON_GROUP = 3;

/** Radix Select 不允许空字符串选项值，用内部哨兵值表示“未选择 / 未配对”。 */
const EMPTY_SELECT_SENTINEL = '__none__';

/** 配置行共用两列网格，保持下拉框、分段按钮与数值框的控件区宽度一致。 */
const CONFIG_ROW_CLASS =
  'grid min-h-6 grid-cols-[5.5rem_minmax(0,1fr)] items-center gap-2';
const CONFIG_LABEL_CLASS =
  'min-w-0 truncate text-3xs leading-none text-muted-foreground';

/** 可交互的实时配置开关。 */
export function ControlSwitch({
  checked,
  label,
  disabled = false,
  onCheckedChange,
}: {
  checked: boolean;
  label: string;
  disabled?: boolean;
  onCheckedChange: (next: boolean) => void;
}) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      aria-label={label}
      disabled={disabled}
      onClick={() => onCheckedChange(!checked)}
      className="inline-flex h-6 w-7 shrink-0 cursor-pointer items-center focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-60"
    >
      <span
        className={`relative inline-flex h-4 w-7 items-center rounded-full border transition-colors ${
          checked
            ? 'border-foreground/40 bg-foreground'
            : 'border-border bg-muted'
        }`}
      >
        <span
          className={`block h-3 w-3 rounded-full bg-card transition-transform ${
            checked ? 'translate-x-3.5' : 'translate-x-0.5'
          }`}
        />
      </span>
    </button>
  );
}

/** 实时数值配置输入框：本地编辑、回车或失焦提交，留空表示关闭该项。 */
function NumberConfigField({
  value,
  placeholder,
  suffix,
  min,
  max,
  step,
  label,
  disabled,
  onCommit,
}: {
  value: number | undefined;
  placeholder?: string;
  suffix?: string;
  min?: number;
  max?: number;
  step?: number;
  label: string;
  disabled: boolean;
  onCommit: (next: number | undefined) => Promise<boolean> | void;
}) {
  const [draft, setDraft] = useState(value === undefined ? '' : String(value));

  useEffect(() => {
    setDraft(value === undefined ? '' : String(value));
  }, [value]);

  const commit = async () => {
    const trimmed = draft.trim();
    if (trimmed === '') {
      if (value !== undefined) {
        const ok = await onCommit(undefined);
        if (ok === false) {
          setDraft(String(value));
        }
      }
      return;
    }
    const parsed = Number(trimmed);
    if (!Number.isFinite(parsed) || !Number.isInteger(parsed)) {
      setDraft(value === undefined ? '' : String(value));
      return;
    }
    if (parsed !== value) {
      const ok = await onCommit(parsed);
      if (ok === false) {
        setDraft(value === undefined ? '' : String(value));
      }
    }
  };

  return (
    <span className="relative block min-w-0">
      <input
        type="number"
        aria-label={label}
        value={draft}
        min={min}
        max={max}
        step={step}
        placeholder={placeholder}
        disabled={disabled}
        onChange={(event) => setDraft(event.target.value)}
        onBlur={() => {
          void commit();
        }}
        onKeyDown={(event) => {
          if (event.key === 'Enter') {
            event.currentTarget.blur();
          } else if (event.key === 'Escape') {
            setDraft(value === undefined ? '' : String(value));
            event.currentTarget.blur();
          }
        }}
        className="h-6 w-full rounded-[2px] border border-border bg-card py-0 pr-9 pl-2 text-left font-mono text-3xs text-foreground transition-colors focus:border-foreground/50 focus:outline-none disabled:cursor-not-allowed disabled:opacity-60 [appearance:textfield] [&::-webkit-inner-spin-button]:appearance-none [&::-webkit-outer-spin-button]:appearance-none"
      />
      {suffix && (
        <span className="pointer-events-none absolute inset-y-0 right-2 flex items-center text-3xs text-muted-foreground">
          {suffix}
        </span>
      )}
    </span>
  );
}

/** 单行配置控件：标签在左，右侧为可编辑的分段按钮组、下拉框、开关或数值框。 */
function ConfigFieldRow({
  field,
  disabled,
  onChange,
}: {
  field: DeviceConfigField;
  disabled: boolean;
  onChange: (
    key: string,
    value: string | boolean | number | undefined,
  ) => Promise<boolean> | void;
}) {
  if (field.kind === 'switch') {
    return (
      <div className={CONFIG_ROW_CLASS}>
        <span className={CONFIG_LABEL_CLASS}>{field.label}</span>
        <span className="justify-self-end">
          <ControlSwitch
            checked={field.checked}
            label={field.label}
            disabled={disabled}
            onCheckedChange={(next) => onChange(field.key, next)}
          />
        </span>
      </div>
    );
  }
  if (field.kind === 'number') {
    return (
      <div className={CONFIG_ROW_CLASS}>
        <span className={CONFIG_LABEL_CLASS}>{field.label}</span>
        <NumberConfigField
          value={field.value}
          placeholder={field.placeholder}
          suffix={field.suffix}
          min={field.min}
          max={field.max}
          step={field.step}
          label={field.label}
          disabled={disabled}
          onCommit={(next) => onChange(field.key, next)}
        />
      </div>
    );
  }
  if (
    field.key !== 'conduit_link' &&
    field.options.length <= MAX_OPTIONS_FOR_BUTTON_GROUP
  ) {
    return (
      <div className={CONFIG_ROW_CLASS}>
        <span className={CONFIG_LABEL_CLASS}>{field.label}</span>
        <div
          role="radiogroup"
          aria-label={field.label}
          className="inline-flex w-full min-w-0 overflow-hidden rounded-[2px] border border-border"
        >
          {field.options.map((option) => {
            const selected = option.value === field.value;
            return (
              <button
                key={option.value}
                type="button"
                role="radio"
                aria-checked={selected}
                disabled={disabled}
                onClick={() => {
                  if (!selected) onChange(field.key, option.value);
                }}
                className={`inline-flex h-6 min-w-0 flex-1 cursor-pointer items-center justify-center border-l border-border px-2 text-3xs leading-none whitespace-nowrap transition-colors first:border-l-0 disabled:cursor-not-allowed disabled:opacity-60 ${
                  selected
                    ? 'bg-foreground font-semibold text-card'
                    : 'bg-card text-muted-foreground hover:bg-accent hover:text-foreground'
                }`}
              >
                {option.label}
              </button>
            );
          })}
        </div>
      </div>
    );
  }

  const encodedOptions = field.options.map((opt) => ({
    ...opt,
    value: opt.value === '' ? EMPTY_SELECT_SENTINEL : opt.value,
  }));
  const encodedValue =
    field.value === '' ? EMPTY_SELECT_SENTINEL : field.value;

  return (
    <div className={CONFIG_ROW_CLASS}>
      <span className={CONFIG_LABEL_CLASS}>{field.label}</span>
      <Select
        value={encodedValue}
        options={encodedOptions}
        ariaLabel={field.label}
        align="end"
        panelClassName={Z_LAYER.DIALOG_POPOVER}
        disabled={disabled}
        onValueChange={(next) =>
          onChange(field.key, next === EMPTY_SELECT_SENTINEL ? '' : next)
        }
        className="h-6 w-full min-w-0 text-3xs"
      />
    </div>
  );
}

/** 渲染设备当前配置段；无配置字段时不渲染。 */
export function DeviceConfigSection({
  fields,
  disabled = false,
  onChange,
}: {
  fields: DeviceConfigField[];
  disabled?: boolean;
  onChange: (
    key: string,
    value: string | boolean | number | undefined,
  ) => Promise<boolean> | void;
}) {
  if (fields.length === 0) return null;
  return (
    <Section title="CONFIG // 当前配置">
      <div className="space-y-1.5">
        {fields.map((field) => (
          <ConfigFieldRow
            key={field.key}
            field={field}
            disabled={disabled}
            onChange={onChange}
          />
        ))}
      </div>
    </Section>
  );
}
