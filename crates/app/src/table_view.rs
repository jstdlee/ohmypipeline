//! What the preview table shows: which rows, in what order, and the text a
//! copy puts on the clipboard. Pure functions, tested with no window.
//!
//! The table keeps the worker's rows and index as they came. Sort and
//! search only change `order`, a list of row numbers, so an index label
//! always stays on its own row.

use std::cmp::Ordering;

use graph::cell_text;
use serde_json::Value;

/// Compare two cells for a column sort. Numbers compare as numbers, text
/// compares without case, and a null or missing cell sorts last in both
/// directions.
pub fn compare_cells(a: Option<&Value>, b: Option<&Value>) -> Ordering {
    let a = a.filter(|value| !value.is_null());
    let b = b.filter(|value| !value.is_null());
    match (a, b) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(a), Some(b)) => match (a.as_f64(), b.as_f64()) {
            (Some(x), Some(y)) => x.partial_cmp(&y).unwrap_or(Ordering::Equal),
            // Numbers before text when a column mixes them.
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => cell_text(a)
                .to_lowercase()
                .cmp(&cell_text(b).to_lowercase()),
        },
    }
}

/// Row numbers of `rows` whose text contains `query`, without case. An
/// empty query keeps every row.
pub fn filter_rows(rows: &[Vec<Value>], query: &str) -> Vec<usize> {
    let query = query.trim().to_lowercase();
    (0..rows.len())
        .filter(|&ix| {
            query.is_empty()
                || rows[ix]
                    .iter()
                    .any(|cell| cell_text(cell).to_lowercase().contains(&query))
        })
        .collect()
}

/// Sort `order` by one column. Nulls stay last when descending too, and
/// equal cells keep their order.
pub fn sort_rows(rows: &[Vec<Value>], order: &mut [usize], column: usize, descending: bool) {
    order.sort_by(|&left, &right| {
        let a = rows.get(left).and_then(|row| row.get(column));
        let b = rows.get(right).and_then(|row| row.get(column));
        let a_null = a.is_none_or(Value::is_null);
        let b_null = b.is_none_or(Value::is_null);
        if a_null || b_null {
            return a_null.cmp(&b_null);
        }
        let ordering = compare_cells(a, b);
        if descending {
            ordering.reverse()
        } else {
            ordering
        }
    });
}

/// Tab-separated text of the rows in `order`, with a header line. The index
/// is the first column, the same as in the table.
pub fn to_tsv(
    columns: &[String],
    index: &[String],
    rows: &[Vec<Value>],
    order: &[usize],
) -> String {
    let clean = |text: String| text.replace(['\t', '\n', '\r'], " ");
    let mut out = String::new();
    out.push_str("index");
    for column in columns {
        out.push('\t');
        out.push_str(&clean(column.clone()));
    }
    out.push('\n');
    for &ix in order {
        out.push_str(&clean(index.get(ix).cloned().unwrap_or_default()));
        if let Some(row) = rows.get(ix) {
            for cell in row {
                out.push('\t');
                if !cell.is_null() {
                    out.push_str(&clean(cell_text(cell)));
                }
            }
        }
        out.push('\n');
    }
    out
}

/// A pandas query that keeps the same rows as the table search: any column
/// whose text contains the words, without case, as plain text.
pub fn search_query(columns: &[String], query: &str) -> Option<String> {
    let query = query.trim();
    if query.is_empty() || columns.is_empty() {
        return None;
    }
    let literal = query.replace('\\', "\\\\").replace('\'', "\\'");
    let parts: Vec<String> = columns
        .iter()
        .map(|column| {
            let name = column.replace('`', "");
            format!("`{name}`.astype('str').str.contains('{literal}', case=False, regex=False)")
        })
        .collect();
    Some(parts.join(" or "))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn rows() -> Vec<Vec<Value>> {
        vec![
            vec![json!("b"), json!(9)],
            vec![json!("A"), json!(10)],
            vec![json!(null), json!(null)],
            vec![json!("c"), json!(-1.5)],
        ]
    }

    #[test]
    fn numbers_sort_as_numbers_and_nulls_stay_last() {
        let rows = rows();
        let mut order: Vec<usize> = (0..rows.len()).collect();
        sort_rows(&rows, &mut order, 1, false);
        assert_eq!(order, vec![3, 0, 1, 2]);
        sort_rows(&rows, &mut order, 1, true);
        assert_eq!(order, vec![1, 0, 3, 2]);
    }

    #[test]
    fn text_sorts_without_case() {
        let rows = rows();
        let mut order: Vec<usize> = (0..rows.len()).collect();
        sort_rows(&rows, &mut order, 0, false);
        assert_eq!(order, vec![1, 0, 3, 2]);
    }

    #[test]
    fn search_keeps_row_numbers_so_the_index_follows() {
        let rows = rows();
        assert_eq!(filter_rows(&rows, "a"), vec![1]);
        assert_eq!(filter_rows(&rows, " "), vec![0, 1, 2, 3]);
        assert_eq!(filter_rows(&rows, "10"), vec![1]);
    }

    #[test]
    fn copy_uses_the_shown_order_and_the_index() {
        let rows = rows();
        let columns = vec!["name".to_string(), "qty".to_string()];
        let index: Vec<String> = ["r0", "r1", "r2", "r3"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let text = to_tsv(&columns, &index, &rows, &[1, 2]);
        assert_eq!(text, "index\tname\tqty\nr1\tA\t10\nr2\t\t\n");
    }

    #[test]
    fn a_search_becomes_a_query_over_every_column() {
        let columns = vec!["name".to_string(), "it's".to_string()];
        let expr = search_query(&columns, "o'k").unwrap();
        assert!(
            expr.contains("`name`.astype('str').str.contains('o\\'k', case=False, regex=False)")
        );
        assert!(expr.contains(" or `it's`"));
        assert_eq!(search_query(&columns, "  "), None);
    }
}
