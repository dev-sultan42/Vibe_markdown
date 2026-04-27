//! Detect Unicode box-drawing tables (┌ ┬ ┐ │ ├ ┼ ┤ └ ┴ ┘ ─) inside markdown
//! source and rewrite each block as an equivalent GFM markdown table so
//! pulldown-cmark renders it as a proper <table>. Direct Rust port of
//! `src/renderer/src/utils/asciiTables.ts` from Vibe-Browser.

const BORDER_BARS: &[char] = &[
    '┌', '┬', '┐', '├', '┼', '┤', '└', '┴', '┘', '─', '━', '═',
];
const VERT_BARS: &[char] = &['│', '┃', '║'];

fn is_border_line(raw: &str) -> bool {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return false;
    }
    let mut has_border = false;
    for c in trimmed.chars() {
        if c.is_whitespace() || VERT_BARS.contains(&c) {
            continue;
        }
        if BORDER_BARS.contains(&c) {
            has_border = true;
            continue;
        }
        return false;
    }
    has_border
}

fn is_cell_line(raw: &str) -> bool {
    let trimmed = raw.trim_start();
    trimmed.chars().next().map(|c| VERT_BARS.contains(&c)).unwrap_or(false)
}

fn is_part_of_table(raw: &str) -> bool {
    is_border_line(raw) || is_cell_line(raw)
}

fn split_cells(line: &str) -> Vec<String> {
    let stripped = line.trim();
    let mut chars: Vec<char> = stripped.chars().collect();
    if chars.first().map(|c| VERT_BARS.contains(c)).unwrap_or(false) {
        chars.remove(0);
    }
    if chars.last().map(|c| VERT_BARS.contains(c)).unwrap_or(false) {
        chars.pop();
    }
    let inner: String = chars.into_iter().collect();
    inner
        .split(|c: char| VERT_BARS.contains(&c))
        .map(|c| c.trim().to_string())
        .collect()
}

fn block_to_gfm(lines: &[&str]) -> Option<String> {
    let cell_rows: Vec<Vec<String>> = lines
        .iter()
        .filter(|l| is_cell_line(l))
        .map(|l| split_cells(l))
        .collect();
    if cell_rows.is_empty() {
        return None;
    }
    let col_count = cell_rows.iter().map(|r| r.len()).max().unwrap_or(0);
    if col_count == 0 {
        return None;
    }
    let escape = |s: &str| s.replace('|', "\\|");
    let pad = |row: &[String]| -> Vec<String> {
        let mut out: Vec<String> = row.iter().cloned().collect();
        while out.len() < col_count {
            out.push(String::new());
        }
        out
    };

    let header = pad(&cell_rows[0]);
    let body: Vec<Vec<String>> = cell_rows.iter().skip(1).map(|r| pad(r)).collect();

    let header_row = format!(
        "| {} |",
        header.iter().map(|s| escape(s)).collect::<Vec<_>>().join(" | ")
    );
    let sep_row = format!(
        "| {} |",
        std::iter::repeat("---")
            .take(col_count)
            .collect::<Vec<_>>()
            .join(" | ")
    );
    let body_rows: Vec<String> = body
        .iter()
        .map(|r| {
            format!(
                "| {} |",
                r.iter().map(|s| escape(s)).collect::<Vec<_>>().join(" | ")
            )
        })
        .collect();

    let mut out = vec![header_row, sep_row];
    out.extend(body_rows);
    Some(out.join("\n"))
}

struct Block {
    start: usize,
    end: usize,
}

fn find_blocks(lines: &[&str]) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if !is_part_of_table(lines[i]) {
            i += 1;
            continue;
        }
        let start = i;
        while i < lines.len() && is_part_of_table(lines[i]) {
            i += 1;
        }
        let end = i - 1;
        let slice = &lines[start..=end];
        if slice.iter().any(|l| is_border_line(l))
            && slice.iter().any(|l| is_cell_line(l))
        {
            blocks.push(Block { start, end });
        }
    }
    blocks
}

/// Walks the markdown source and rewrites every Unicode-box-drawing table
/// block into an equivalent GFM markdown table. Lines outside such blocks
/// are returned verbatim. Idempotent on input without box-drawing chars.
pub fn convert_ascii_tables_to_gfm(source: &str) -> String {
    if !source.contains('│') && !source.contains('┌') && !source.contains('├') {
        return source.to_string();
    }
    let lines: Vec<&str> = source.split('\n').collect();
    let blocks = find_blocks(&lines);
    if blocks.is_empty() {
        return source.to_string();
    }

    let mut out: Vec<String> = Vec::new();
    let mut cursor = 0;
    for block in &blocks {
        while cursor < block.start {
            out.push(lines[cursor].to_string());
            cursor += 1;
        }
        let block_lines: Vec<&str> = lines[block.start..=block.end].to_vec();
        match block_to_gfm(&block_lines) {
            Some(gfm) => {
                if let Some(last) = out.last() {
                    if !last.trim().is_empty() {
                        out.push(String::new());
                    }
                }
                out.push(gfm);
                out.push(String::new());
            }
            None => {
                for j in block.start..=block.end {
                    out.push(lines[j].to_string());
                }
            }
        }
        cursor = block.end + 1;
    }
    while cursor < lines.len() {
        out.push(lines[cursor].to_string());
        cursor += 1;
    }
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passes_through_plain_markdown() {
        let src = "# hi\n\nplain paragraph\n";
        assert_eq!(convert_ascii_tables_to_gfm(src), src);
    }

    #[test]
    fn converts_three_column_box_table() {
        let src = "
┌────┬────┬────┐
│ A  │ B  │ C  │
├────┼────┼────┤
│ 1  │ 2  │ 3  │
└────┴────┴────┘
";
        let out = convert_ascii_tables_to_gfm(src);
        assert!(out.contains("| A | B | C |"));
        assert!(out.contains("| --- | --- | --- |"));
        assert!(out.contains("| 1 | 2 | 3 |"));
    }
}
