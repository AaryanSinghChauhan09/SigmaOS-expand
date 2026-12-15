// SPDX-License-Identifier: GPL-3.0-or-later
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
