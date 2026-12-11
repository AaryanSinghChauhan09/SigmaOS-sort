#![forbid(unsafe_code)]
use sigmaos_sort::{is_sorted, sort_lines, SortOpts};
use std::env;
use std::fs;
use std::io::{self, Read};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "--version") {
        println!("Usage: sort [OPTION]... [FILE]...\n\nWrite sorted concatenation of all FILE(s) to standard output.\n\n  -b, --ignore-leading-blanks  ignore leading blanks\n  -c, --check, --check=diagnose-first\n                        check for sorted input; do not sort\n  -C, --check=quiet, --check=silent\n                        like -c, but do not report the first bad line\n  -d, --dictionary-order    consider only blanks and alphanumeric characters\n  -f, --ignore-case         fold lower case to upper case characters\n  -g, --general-numeric-sort compare according to general numerical value\n  -h, --human-numeric-sort   compare human readable numbers (e.g., 2K 1G)\n  -i, --ignore-nonprinting  consider only printable characters\n  -k, --key=KEYDEF          sort via a key; KEYDEF gives location and type\n  -M, --month-sort          sort by month name\n  -n, --numeric-sort        compare according to string numerical value\n  -o, --output=FILE         write result to FILE instead of standard output\n  -r, --reverse             reverse the result of comparisons\n  -R, --random-sort         sort by random hash of keys\n  -s, --stable              disable last-resort comparison\n  -S, --buffer-size=SIZE    use SIZE for main memory buffer\n  -t, --field-separator=SEP use SEP instead of non-blank to blank transition\n  -T, --temporary-directory=DIR  use DIR for temporaries, not $TMPDIR or /tmp\n  -u, --unique              with -c, check for strict ordering;\n                            without -c, output only the first of an equal run\n  -z, --zero-terminated     line delimiter is NUL, not newline\n      --help        display this help and exit\n      --version     output version information and exit");
        return ExitCode::SUCCESS;
    }
    if args.iter().any(|a| a == "--version") {
        println!("sort (SigmaOS) 0.1.0");
        return ExitCode::SUCCESS;
    }
    let mut o = SortOpts::default();
    let mut files: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        match a.as_str() {
            "-n" | "--numeric-sort" => o.numeric = true,
            "-r" | "--reverse" => o.reverse = true,
            "-u" | "--unique" => o.unique = true,
            "-f" | "--ignore-case" => o.ignore_case = true,
            "-M" | "--month-sort" => o.month = true,
            "-h" | "--human-numeric-sort" => o.human = true,
            "-s" | "--stable" => o.stable = true,
            "-c" | "--check" => o.check = true,
            "-t" | "--field-separator" => {
                i += 1;
                if i < args.len() {
                    o.field_sep = args[i].chars().next();
                }
            }
            "-k" | "--key" => {
                i += 1;
                if i < args.len() {
                    // KEYDEF like 2 or 2.1,2.3 — take start field
                    let key = &args[i];
                    let start = key.split('.').next().unwrap_or(key);
                    o.key_field = start.parse().ok();
                }
            }
            s if s.starts_with("-k") && s.len() > 2 => {
                let key = &s[2..];
                let start = key.split('.').next().unwrap_or(key);
                o.key_field = start.parse().ok();
            }
            s if s.starts_with("--key=") => {
                let key = &s[6..];
                let start = key.split('.').next().unwrap_or(key);
                o.key_field = start.parse().ok();
            }
            s if s.starts_with("-t") && s.len() > 2 => o.field_sep = s[2..].chars().next(),
            s if s.starts_with("--field-separator=") => o.field_sep = s[19..].chars().next(),
            "-b"
            | "--ignore-leading-blanks"
            | "-d"
            | "--dictionary-order"
            | "-i"
            | "--ignore-nonprinting"
            | "-g"
            | "--general-numeric-sort"
            | "-R"
            | "--random-sort"
            | "-z"
            | "--zero-terminated"
            | "-S"
            | "--buffer-size"
            | "-T"
            | "--temporary-directory"
            | "-o"
            | "--output"
            | "-C"
            | "--check=quiet"
            | "--check=silent" => {
                // -o consumes arg, -S/-T consume args — handle below
                if a == "-o"
                    || a == "--output"
                    || a == "-S"
                    || a == "--buffer-size"
                    || a == "-T"
                    || a == "--temporary-directory"
                {
                    i += 1;
                }
            }
            s if s.starts_with('-') && s.len() > 1 => {
                let mut ok = true;
                for c in s[1..].chars() {
                    match c {
                        'n' | 'r' | 'u' | 'f' | 'M' | 'h' | 's' | 'c' | 'b' | 'd' | 'i' | 'g'
                        | 'R' | 'z' => match c {
                            'n' => o.numeric = true,
                            'r' => o.reverse = true,
                            'u' => o.unique = true,
                            'f' => o.ignore_case = true,
                            'M' => o.month = true,
                            'h' => o.human = true,
                            's' => o.stable = true,
                            'c' => o.check = true,
                            _ => {}
                        },
                        't' | 'k' | 'S' | 'T' | 'o' | 'C' => ok = false, // need args
                        _ => ok = false,
                    }
                }
                if !ok {
                    // ignore complex bundled opts
                }
            }
            _ => files.push(a.clone()),
        }
        i += 1;
    }
    // read input
    let mut input: Vec<String> = Vec::new();
    if files.is_empty() {
        let mut buf = String::new();
        let _ = io::stdin().read_to_string(&mut buf);
        input = buf.lines().map(|l| l.to_string()).collect();
    } else {
        for f in &files {
            match fs::read_to_string(f) {
                Ok(c) => input.extend(c.lines().map(|l| l.to_string())),
                Err(e) => {
                    eprintln!("sort: cannot read '{f}': {e}");
                    return ExitCode::from(2);
                }
            }
        }
    }
    if o.check {
        if is_sorted(&input, &o) {
            return ExitCode::SUCCESS;
        } else {
            eprintln!(
                "sort: disorder: {}",
                input.first().unwrap_or(&String::new())
            );
            return ExitCode::from(1);
        }
    }
    let out = sort_lines(&input, &o);
    for l in out {
        println!("{l}");
    }
    ExitCode::SUCCESS
}
