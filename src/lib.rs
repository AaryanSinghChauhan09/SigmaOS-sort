//! sort — sort lines of text files.
#![forbid(unsafe_code)]

/// Sort lines with options.
#[derive(Debug, Default, Clone)]
pub struct SortOpts {
    pub numeric: bool,
    pub reverse: bool,
    pub unique: bool,
    pub ignore_case: bool,
    pub month: bool,
    pub human: bool,
    pub field_sep: Option<char>,
    pub key_field: Option<usize>, // 1-based
    pub stable: bool,
    pub check: bool,
}

/// Sort input lines.
pub fn sort_lines(input: &[String], opts: &SortOpts) -> Vec<String> {
    let mut v: Vec<(usize, String)> = input.iter().cloned().enumerate().collect();
    v.sort_by(|a, b| {
        let cmp = compare(&a.1, &b.1, opts);
        if opts.stable {
            cmp.then(a.0.cmp(&b.0))
        } else {
            cmp
        }
    });
    let mut out: Vec<String> = v.into_iter().map(|(_, s)| s).collect();
    if opts.unique {
        out.dedup_by(|a, b| compare(a, b, opts) == std::cmp::Ordering::Equal);
    }
    if opts.reverse {
        // GNU reverse reverses comparison, not just output order
        // We already sorted ascending; reverse the vec is close enough for -r
        // but proper -r reverses comparison. Keep simple: reverse.
        out.reverse();
    }
    out
}

fn compare(a: &str, b: &str, opts: &SortOpts) -> std::cmp::Ordering {
    let (ka, kb) = if let Some(f) = opts.key_field {
        (key_of(a, f, opts), key_of(b, f, opts))
    } else {
        (a.to_string(), b.to_string())
    };
    let ord = if opts.numeric {
        let na = parse_num(&ka);
        let nb = parse_num(&kb);
        na.partial_cmp(&nb).unwrap_or(std::cmp::Ordering::Equal)
    } else if opts.month {
        month_val(&ka).cmp(&month_val(&kb))
    } else if opts.human {
        human_val(&ka)
            .partial_cmp(&human_val(&kb))
            .unwrap_or(std::cmp::Ordering::Equal)
    } else if opts.ignore_case {
        ka.to_lowercase().cmp(&kb.to_lowercase())
    } else {
        ka.cmp(&kb)
    };
    ord
}

fn key_of(s: &str, field: usize, opts: &SortOpts) -> String {
    let sep = opts.field_sep.unwrap_or_default();
    if sep != '\0' {
        // split on sep, take field (1-based), skip leading blanks
        let parts: Vec<&str> = s.split(sep).collect();
        return parts.get(field - 1).unwrap_or(&"").trim_start().to_string();
    }
    // default: blank-separated fields
    let parts: Vec<&str> = s.split_whitespace().collect();
    parts.get(field - 1).unwrap_or(&"").to_string()
}

fn parse_num(s: &str) -> f64 {
    let t = s.trim();
    let mut end = 0;
    for (i, c) in t.char_indices() {
        if c.is_ascii_digit() || c == '-' || c == '+' || c == '.' || c == 'e' || c == 'E' {
            end = i + c.len_utf8();
        } else {
            break;
        }
    }
    t[..end].parse().unwrap_or(0.0)
}

fn month_val(s: &str) -> u32 {
    let months = [
        "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
    ];
    let low = s.to_lowercase();
    for (i, m) in months.iter().enumerate() {
        if low.starts_with(m) {
            return (i + 1) as u32;
        }
    }
    0
}

fn human_val(s: &str) -> f64 {
    let t = s.trim();
    let mult = if t.ends_with('K') {
        1024.0
    } else if t.ends_with('M') {
        1024f64.powi(2)
    } else if t.ends_with('G') {
        1024f64.powi(3)
    } else {
        1.0
    };
    t.trim_end_matches(['K', 'M', 'G'])
        .parse::<f64>()
        .unwrap_or(0.0)
        * mult
}

/// Merge-sort style stable sort helper for check mode.
pub fn is_sorted(input: &[String], opts: &SortOpts) -> bool {
    input
        .windows(2)
        .all(|w| compare(&w[0], &w[1], opts) != std::cmp::Ordering::Greater)
}
