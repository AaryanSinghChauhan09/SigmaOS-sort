use pretty_assertions::assert_eq;
use sigmaos_sort::{is_sorted, sort_lines, SortOpts};

fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|x| x.to_string()).collect()
}

#[test]
fn sorts_alphabetically() {
    assert_eq!(
        sort_lines(&s(&["b", "a", "c"]), &SortOpts::default()),
        s(&["a", "b", "c"])
    );
}

#[test]
fn numeric_sort() {
    let o = SortOpts {
        numeric: true,
        ..Default::default()
    };
    assert_eq!(sort_lines(&s(&["10", "2", "1"]), &o), s(&["1", "2", "10"]));
}

#[test]
fn reverse() {
    let o = SortOpts {
        reverse: true,
        ..Default::default()
    };
    assert_eq!(sort_lines(&s(&["a", "c", "b"]), &o), s(&["c", "b", "a"]));
}

#[test]
fn unique() {
    let o = SortOpts {
        unique: true,
        ..Default::default()
    };
    assert_eq!(sort_lines(&s(&["a", "a", "b"]), &o), s(&["a", "b"]));
}

#[test]
fn check_sorted() {
    assert!(is_sorted(&s(&["a", "b", "c"]), &SortOpts::default()));
    assert!(!is_sorted(&s(&["b", "a"]), &SortOpts::default()));
}
