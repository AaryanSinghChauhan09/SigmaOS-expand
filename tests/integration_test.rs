// SPDX-License-Identifier: GPL-3.0-or-later
use std::io::Write;
use std::process::Command;

fn expand(args: &[&str], input: &[u8]) -> (Vec<u8>, String, i32) {
    let mut c = Command::new(env!("CARGO_BIN_EXE_expand"))
        .args(args)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    use std::io::Write;
    c.stdin.as_mut().unwrap().write_all(input).unwrap();
    let out = c.wait_with_output().unwrap();
    (
        out.stdout,
        String::from_utf8_lossy(&out.stderr).to_string(),
        out.status.code().unwrap_or(-1),
    )
}

#[test]
fn default_tab_size_8() {
    let (o, _, rc) = expand(&[], b"a\tb\n");
    assert_eq!(rc, 0);
    assert_eq!(o, b"a       b\n");
}

#[test]
fn tab_size_option() {
    let (o, _, _) = expand(&["-t", "4"], b"a\tb\tc\n");
    assert_eq!(o, b"a   b   c\n");
}

#[test]
fn tab_list() {
    let (o, _, _) = expand(&["-t", "3,6"], b"a\tb\tc\td\n");
    assert_eq!(o, b"a  b  c d\n");
}

#[test]
fn tab_extend_and_increment() {
    let (o1, _, _) = expand(&["-t", "4,/2"], b"a\tb\tc\td\te\n");
    let (o2, _, _) = expand(&["-t", "4,+2"], b"a\tb\tc\td\te\n");
    assert_eq!(o1, o2);
    assert_eq!(o1, b"a   b c d e\n");
}

#[test]
fn digit_cluster_is_single_stop() {
    let (o, _, _) = expand(&["-45"], b"a\tb\tc\n");
    assert_eq!(o[1..45], vec![b' '; 44]);
    assert_eq!(o[45], b'b');
}

#[test]
fn initial_only() {
    let (o, _, _) = expand(&["-i"], b"a\tb\n");
    assert_eq!(o, b"a\tb\n");
    let (o2, _, _) = expand(&["-i"], b"\ta\tb\n");
    assert_eq!(o2, b"        a\tb\n");
}

#[test]
fn backspace_adjusts_column() {
    let (o, _, _) = expand(&[], b"ab\x08\tc\n");
    assert_eq!(o, b"ab\x08       c\n");
}

#[test]
fn zero_tab_size_error() {
    let (_, err, rc) = expand(&["-t", "0"], b"");
    assert_eq!(rc, 1);
    assert!(err.contains("tab size cannot be 0"));
}

#[test]
fn invalid_tab_char_error() {
    let (_, err, rc) = expand(&["-t", "x"], b"");
    assert_eq!(rc, 1);
    assert!(err.contains("invalid character"));
}

#[test]
fn ascending_required() {
    let (_, err, rc) = expand(&["-t", "6,4"], b"");
    assert_eq!(rc, 1);
    assert!(err.contains("must be ascending"));
}

#[test]
fn missing_file_error() {
    let o = Command::new(env!("CARGO_BIN_EXE_expand"))
        .arg("/nonexistent-expand-file")
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(1));
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.contains("/nonexistent-expand-file: No such file or directory"));
}

#[test]
fn version_flag() {
    let (o, _, rc) = expand(&["--version"], b"");
    assert_eq!(rc, 0);
    assert!(o.starts_with(b"expand (GNU coreutils) 9.4"));
}

#[test]
fn options_after_operands_are_permuted() {
    // Arrange — GNU getopt permutes: -t applies even after the file arg
    let dir = std::env::temp_dir().join(format!("expand-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("in.txt");
    std::fs::write(&f, b"a\tb\tc\n").unwrap();

    // Act
    let o = Command::new(env!("CARGO_BIN_EXE_expand"))
        .arg(&f)
        .args(["-t", "4"])
        .output()
        .unwrap();

    // Assert
    assert_eq!(o.status.code(), Some(0));
    assert_eq!(o.stdout, b"a   b   c\n");
}

#[test]
fn tab_spec_reports_multiple_errors() {
    // Arrange — '/' after digits does not abort the scan
    let (_, err, rc) = expand(&["-t", "1/2/3"], b"");

    // Assert
    assert_eq!(rc, 1);
    assert!(err.contains("specifier not at start of number: ‘/2/3’"));
    assert!(err.contains("specifier not at start of number: ‘/3’"));
}

#[test]
fn file_error_continues_and_quotes_names() {
    // Arrange
    let dir = std::env::temp_dir().join(format!("expand-test2-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let good = dir.join("good.txt");
    std::fs::write(&good, b"a\tb\n").unwrap();

    // Act
    let o = Command::new(env!("CARGO_BIN_EXE_expand"))
        .args(["no such file", &good.to_string_lossy()])
        .output()
        .unwrap();

    // Assert — error for the bad name, output for the good one, rc 1
    assert_eq!(o.status.code(), Some(1));
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.contains("'no such file': No such file or directory"));
    assert_eq!(o.stdout, b"a       b\n");
}

#[test]
fn unrecognized_long_option_quotes_name() {
    let (_, err, rc) = expand(&["--bogus"], b"");
    assert_eq!(rc, 1);
    assert!(err.contains("unrecognized option '--bogus'"));
}

// ---------------------------------------------------------------------------
// Binary-level differential tests vs GNU expand
// ---------------------------------------------------------------------------

fn expand_shim_dir(gnu: bool) -> std::path::PathBuf {
    static OURS: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
    static GNU: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
    let slot = if gnu { &GNU } else { &OURS };
    slot.get_or_init(|| {
        let tag = if gnu { "gnu" } else { "sigmaos" };
        let dir =
            std::env::temp_dir().join(format!("sigmaos-expand-{tag}-shim-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let link = dir.join("expand");
        let _ = std::fs::remove_file(&link);
        let target = if gnu {
            "/usr/bin/expand"
        } else {
            env!("CARGO_BIN_EXE_expand")
        };
        std::os::unix::fs::symlink(target, &link).unwrap();
        dir
    })
    .clone()
}

fn run_expand(
    shim: &std::path::Path,
    args: &[&str],
    input: &[u8],
) -> (Option<i32>, Vec<u8>, Vec<u8>) {
    let mut child = Command::new("expand")
        .args(args)
        .current_dir("/tmp")
        .env("PATH", format!("{}:/usr/bin:/bin", shim.display()))
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    let out = child.wait_with_output().unwrap();
    (out.status.code(), out.stdout, out.stderr)
}

#[test]
fn binary_matches_gnu_matrix() {
    let inputs: &[&[u8]] = &[
        b"",
        b"a\tb\n",
        b"\ta\tb\n",
        b"a\tb\tc\td\te\tf\tg\n",
        b"no newline\tat end",
        b"a\x08b\tc\n",
        b"x",
        &[b'x'; 100],
        b"a b\tc\td\n",
        b"\t\t\tdeep\n",
        b"line1\nline2\tX\n",
        b" \t \t x\n",
    ];
    let cases: &[&[&str]] = &[
        &[],
        &["-t", "4"],
        &["-t4"],
        &["-4"],
        &["-12"],
        &["-t", "1,5,9"],
        &["-t", "4,/8"],
        &["-t", "4,+3"],
        &["-t", "/8"],
        &["-t", "+4"],
        &["-t", "0"],
        &["-t", "3,3"],
        &["-t", "5,2"],
        &["-t", "1/2"],
        &["-t", "1/2/3"],
        &["-t", "x"],
        &["-t", "12x"],
        &["-t", "99999999999999999999"],
        &["-t", "1,,2"],
        &["-t", ","],
        &["-t", " "],
        &["-i"],
        &["-it", "4"],
        &["-i", "-t", "3"],
        &["--tabs=4"],
        &["--tabs", "4,8"],
        &["--initial"],
        &["--t", "5"],
        &["--i"],
        &["--help"],
        &["--version"],
        &["--bogus"],
        &["-x"],
        &["-t"],
        &["--tabs"],
        &["--tabs="],
        &["-t-5"],
        &["-t", "+"],
        &["-t", "/"],
        &["-t", "1,+"],
        &["-t", "1,/"],
        &["-t", "2,+,4"],
        &["-t", "2,/,4"],
        &["-w"],
        &["-it"],
        &["-ti"],
        &["-"],
        &["--", "-"],
        &["-t4", "-"],
        &["-4", "-i"],
        &["-t65536"],
    ];
    for args in cases {
        for inp in inputs {
            let gnu = run_expand(&expand_shim_dir(true), args, inp);
            let ours = run_expand(&expand_shim_dir(false), args, inp);
            assert_eq!(
                ours,
                gnu,
                "expand {args:?} on {:?} differs\ngnu: {:?}\nours: {:?}",
                String::from_utf8_lossy(&inp[..inp.len().min(40)]),
                gnu,
                ours
            );
        }
    }

    // file operands: continuous stream across boundaries
    let base = std::env::temp_dir().join(format!("sigmaos-expand-test-{}", std::process::id()));
    std::fs::create_dir_all(&base).unwrap();
    std::fs::write(base.join("a"), b"aaa\tbbb").unwrap(); // no trailing NL
    std::fs::write(base.join("b"), b"ccc\tddd\n").unwrap();
    for args in [
        &["a", "b"][..],
        &["-t4", "a", "b"][..],
        &["a", "-t4", "b"][..],
        &["nofile", "a"][..],
        &["a", "nofile", "b"][..],
        &["-", "a"][..],
        &["a", "-", "b"][..],
        &["--", "-t4"][..],
        &["-i", "a", "b"][..],
    ] {
        let gnu = run_expand_cwd(&expand_shim_dir(true), args, &base, b"STDIN\tIN\n");
        let ours = run_expand_cwd(&expand_shim_dir(false), args, &base, b"STDIN\tIN\n");
        assert_eq!(ours, gnu, "file-operand case {args:?}");
    }
    let _ = std::fs::remove_dir_all(&base);
}

fn run_expand_cwd(
    shim: &std::path::Path,
    args: &[&str],
    cwd: &std::path::Path,
    input: &[u8],
) -> (Option<i32>, Vec<u8>, Vec<u8>) {
    let mut child = Command::new("expand")
        .args(args)
        .current_dir(cwd)
        .env("PATH", format!("{}:/usr/bin:/bin", shim.display()))
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    let out = child.wait_with_output().unwrap();
    (out.status.code(), out.stdout, out.stderr)
}
