//! 无框线多列等宽对齐排版器。
//!
//! 终端中一个中文字符通常占 2 个半角列宽，不能直接用 `str::len()` 或字符数对齐；
//! 本模块使用 `unicode-width` 精确计算每个单元格的终端显示宽度，输出干净无竖线的对齐列表。

use unicode_width::UnicodeWidthStr;

/// 列对齐方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    /// 左对齐（适用于名称、标识、文本描述）。
    Left,
    /// 右对齐（适用于数字、速率、尺寸、耗电）。
    Right,
}

/// 无边框、支持中英文混排的多列对齐排版器。
pub struct ColumnTable {
    headers: Vec<String>,
    aligns: Vec<Align>,
    rows: Vec<Vec<String>>,
    /// 相邻两列之间的最小空格间距。
    gap: usize,
}

impl ColumnTable {
    /// 创建一张新表，表头数量必须与列对齐方式数量一致。
    pub fn new(headers: &[&str], aligns: &[Align]) -> Self {
        assert_eq!(
            headers.len(),
            aligns.len(),
            "表头列数与对齐方式列数必须一致"
        );
        Self {
            headers: headers.iter().map(|s| (*s).to_string()).collect(),
            aligns: aligns.to_vec(),
            rows: Vec::new(),
            gap: 2,
        }
    }

    /// 追加一行数据，单元数量必须与表头列数一致。
    pub fn add_row(&mut self, row: Vec<String>) {
        assert_eq!(row.len(), self.headers.len(), "数据行列数与表头列数不一致");
        self.rows.push(row);
    }

    /// 计算各列最大显示宽度并渲染为最终多行字符串。
    pub fn render(&self) -> String {
        let cols = self.headers.len();
        let mut widths: Vec<usize> = self
            .headers
            .iter()
            .map(|h| UnicodeWidthStr::width(h.as_str()))
            .collect();

        for row in &self.rows {
            for (i, cell) in row.iter().enumerate() {
                widths[i] = widths[i].max(UnicodeWidthStr::width(cell.as_str()));
            }
        }

        let mut out = String::new();
        self.write_line(&mut out, &self.headers, &widths, cols);

        // 仅在表头下方绘制分段短横线，不画竖线和外框，保持终端清爽易读。
        for (i, &w) in widths.iter().enumerate() {
            if i > 0 {
                out.push_str(&" ".repeat(self.gap));
            }
            out.push_str(&"-".repeat(w));
        }
        out.push('\n');

        for row in &self.rows {
            self.write_line(&mut out, row, &widths, cols);
        }
        out
    }

    /// 按各列目标宽度与对齐方式写出单行文本（最后一列左对齐时不补尾部冗余空格）。
    fn write_line(&self, out: &mut String, cells: &[String], widths: &[usize], cols: usize) {
        for (i, cell) in cells.iter().enumerate() {
            if i > 0 {
                out.push_str(&" ".repeat(self.gap));
            }
            let w = UnicodeWidthStr::width(cell.as_str());
            let pad = widths[i].saturating_sub(w);
            let is_last = i + 1 == cols;
            match self.aligns[i] {
                Align::Left => {
                    out.push_str(cell);
                    if !is_last {
                        out.push_str(&" ".repeat(pad));
                    }
                }
                Align::Right => {
                    out.push_str(&" ".repeat(pad));
                    out.push_str(cell);
                }
            }
        }
        out.push('\n');
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 验证中英文混排时不同数据行的终端总显示宽度严格一致。
    #[test]
    fn aligns_cjk_and_ascii_cleanly() {
        let mut t = ColumnTable::new(&["名称", "速率"], &[Align::Left, Align::Right]);
        t.add_row(vec!["息壤".into(), "480/min".into()]);
        t.add_row(vec!["Xiranite".into(), "30/min".into()]);
        let rendered = t.render();
        let lines: Vec<&str> = rendered.lines().collect();
        assert_eq!(lines.len(), 4);
        assert_eq!(
            UnicodeWidthStr::width(lines[2]),
            UnicodeWidthStr::width(lines[3])
        );
    }
}
