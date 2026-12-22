/**
 * 设备侧栏只读配置控件集：开关、数值框与两列配置行渲染。
 */

import type { DeviceConfigField } from '@/domain/view/deviceRuntime';
import { Section } from '@/ui/Section';
import { Select } from '@/ui/Select';

/** 选项不超过该数量时使用分段按钮组，避免下拉框在少量选项时显得笨重。 */
const MAX_OPTIONS_FOR_BUTTON_GROUP = 3;

/** 配置行共用两列网格，保持下拉框、分段按钮与数值框的控件区宽度一致。 */
const CONFIG_ROW_CLASS =
  'grid min-h-6 grid-cols-[5.5rem_minmax(0,1fr)] items-center gap-2';
const CONFIG_LABEL_CLASS =
  'min-w-0 truncate text-3xs leading-none text-muted-foreground';

/** 只显示当前状态的开关。 */
export function ReadonlySwitch({
  checked,
  label = '设备启停（当前仅显示）',
}: {
  checked: boolean;
  label?: string;
}) {
  return (
    <span
      role="switch"
      aria-checked={checked}
      aria-label={label}
      aria-disabled="true"
      title="控制将在后续版本开放"
      className="inline-flex h-6 w-7 shrink-0 items-center"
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
    </span>
  );
}

/** 只读数值配置展示框。 */
function ReadonlyNumberConfigField({
  value,
  placeholder,
  suffix,
  label,
}: {
  value: number | undefined;
  placeholder?: string;
  suffix?: string;
  label: string;
}) {
  return (
    <span className="relative block min-w-0" title="控制将在后续版本开放">
      <input
        type="number"
        aria-label={label}
        value={value ?? ''}
        placeholder={placeholder}
        readOnly
        disabled
        className="h-6 w-full cursor-not-allowed rounded-[2px] border border-border bg-card/70 py-0 pr-9 pl-2 text-left font-mono text-3xs text-foreground opacity-80 [appearance:textfield] [&::-webkit-inner-spin-button]:appearance-none [&::-webkit-outer-spin-button]:appearance-none"
      />
      {suffix && (
        <span className="pointer-events-none absolute inset-y-0 right-2 flex items-center text-3xs text-muted-foreground">
          {suffix}
        </span>
      )}
    </span>
  );
}

/** 单行配置控件：标签在左，右侧是只读的分段按钮组、下拉框、开关或数值框。 */
function ConfigFieldRow({ field }: { field: DeviceConfigField }) {
  if (field.kind === 'switch') {
    return (
      <div className={CONFIG_ROW_CLASS}>
        <span className={CONFIG_LABEL_CLASS}>{field.label}</span>
        <span className="justify-self-end">
          <ReadonlySwitch
            checked={field.checked}
            label={`${field.label}（当前仅显示）`}
          />
        </span>
      </div>
    );
  }
  if (field.kind === 'number') {
    return (
      <div className={CONFIG_ROW_CLASS}>
        <span className={CONFIG_LABEL_CLASS}>{field.label}</span>
        <ReadonlyNumberConfigField
          value={field.value}
          placeholder={field.placeholder}
          suffix={field.suffix}
          label={field.label}
        />
      </div>
    );
  }
  if (field.options.length <= MAX_OPTIONS_FOR_BUTTON_GROUP) {
    return (
      <div className={CONFIG_ROW_CLASS}>
        <span className={CONFIG_LABEL_CLASS}>{field.label}</span>
        <div
          role="radiogroup"
          aria-label={field.label}
          aria-disabled="true"
          title="控制将在后续版本开放"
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
                disabled
                className={`inline-flex h-6 min-w-0 flex-1 items-center justify-center border-l border-border px-2 text-3xs leading-none whitespace-nowrap first:border-l-0 disabled:cursor-not-allowed ${
                  selected
                    ? 'bg-foreground font-semibold text-card'
                    : 'bg-card text-muted-foreground'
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
  return (
    <div className={CONFIG_ROW_CLASS}>
      <span className={CONFIG_LABEL_CLASS}>{field.label}</span>
      <Select
        value={field.value}
        options={field.options}
        onValueChange={() => undefined}
        disabled
        className="h-6 w-full min-w-0 text-3xs"
      />
    </div>
  );
}

/** 渲染设备当前配置段；无配置字段时不渲染。 */
export function DeviceConfigSection({
  fields,
}: {
  fields: DeviceConfigField[];
}) {
  if (fields.length === 0) return null;
  return (
    <Section title="CONFIG // 当前配置">
      <div className="space-y-1.5">
        {fields.map((field) => (
          <ConfigFieldRow key={field.key} field={field} />
        ))}
      </div>
    </Section>
  );
}
