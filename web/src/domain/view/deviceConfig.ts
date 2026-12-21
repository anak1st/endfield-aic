/**
 * 设备配置字段的玩家可读标签。
 */

/** 输出选品槽的显示名称。 */
export function outputSlotLabel(slot: string): string {
  switch (slot) {
    case 'solid':
      return '固态输出';
    case 'fluid_a':
      return '流体输出 A';
    case 'fluid_b':
      return '流体输出 B';
    default:
      return `输出槽 ${slot}`;
  }
}
