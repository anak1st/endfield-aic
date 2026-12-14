/**
 * 分析表共用的分段标题标记与表外数据集标题。
 */

import { SECTION_BAND_CLASS, SECTION_MARKER_CLASS } from './tableStyles';

export function SectionBandLabel({ title }: { title: string }) {
  return (
    <span className="inline-flex items-center gap-2">
      <span aria-hidden className={SECTION_MARKER_CLASS} />
      <span>{title}</span>
    </span>
  );
}

/** 表外数据集标题：位于普通文档流中的整行色带，随内容一起滚动。 */
export function TableSectionHeading({ title }: { title: string }) {
  return (
    <h2 className={`flex h-8 items-center px-4 ${SECTION_BAND_CLASS}`}>
      <SectionBandLabel title={title} />
    </h2>
  );
}
