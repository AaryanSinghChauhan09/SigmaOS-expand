// SPDX-License-Identifier: GPL-3.0-or-later
//! expand — thin CLI entry point.

#![forbid(unsafe_code)]

use sigmaos_expand::{expand, quotef, TabError, TabStops};
use std::env;
use std::ffi::OsString;
use std::fs;
use std::io::{self, Read, Write};
#[cfg(unix)]
use std::os::unix::ffi::OsStringExt;
use std::path::Path;

const HELP_BODY: &str = "Convert tabs in each FILE to spaces, writing to standard output.\n\nWith no FILE, or when FILE is -, read standard input.\n\nMandatory arguments to long options are mandatory for short options too.\n  -i, --initial    do not convert tabs after non blanks\n  -t, --tabs=N     have tabs N characters apart, not 8\n  -t, --tabs=LIST  use comma separated list of tab positions.\n                     The last specified position can be prefixed with '/'\n                     to specify a tab size to use after the last\n                     explicitly specified tab stop.  Also a prefix of '+'\n                     can be used to align remaining tab stops relative to\n                     the last specified tab stop instead of the first column\n      --help        display this help and exit\n      --version     output version information and exit\n\nGNU coreutils online help: <https://www.gnu.org/software/coreutils/>\nFull documentation <https://www.gnu.org/software/coreutils/expand>\nor available locally via: info '(coreutils) expand invocation'\n";

const VERSION: &str = "expand (GNU coreutils) 9.4\n\
Copyright (C) 2023 Free Software Foundation, Inc.\n\
License GPLv3+: GNU GPL version 3 or later <https://gnu.org/licenses/gpl.html>.\n\
This is free software: you are free to change and redistribute it.\n\
There is NO WARRANTY, to the extent permitted by law.\n\
\n\
Written by David MacKenzie.\n";

fn prog_name() -> Vec<u8> {
    env::args_os()
        .next()
        .map(os_bytes)
        .unwrap_or_else(|| b"expand".to_vec())
}

#[cfg(unix)]
fn os_bytes(s: OsString) -> Vec<u8> {
    s.into_vec()
}

#[cfg(not(unix))]
fn os_bytes(s: OsString) -> Vec<u8> {
    s.to_string_lossy().into_owned().into_bytes()
}

fn prog() -> String {
    String::from_utf8_lossy(&prog_name()).into_owned()
}

#[cfg(unix)]
fn os_path(f: &[u8]) -> &Path {
    use std::os::unix::ffi::OsStrExt;
    Path::new(std::ffi::OsStr::from_bytes(f))
}

#[cfg(not(unix))]
fn os_path(f: &[u8]) -> &Path {
    Path::new(&String::from_utf8_lossy(f).into_owned())
}

fn io_errmsg(e: &io::Error) -> String {
    let s = e.to_string();
    if let Some(idx) = s.rfind(" (os error ") {
        s[..idx].to_string()
    } else {
        s
    }
}

fn usage_err() -> ! {
    eprintln!("Try '{} --help' for more information.", prog());
    std::process::exit(1);
}

fn tab_errors(errors: Vec<TabError>) -> ! {
    for e in errors {
        eprintln!("{}: {}", prog(), e);
    }
    std::process::exit(1);
}

fn resolve_long(name: &[u8]) -> Option<&'static str> {
    const OPTS: [&str; 4] = ["tabs", "initial", "help", "version"];
    let mut found = None;
    for o in OPTS {
        let ob = o.as_bytes();
        if ob == name {
            return Some(o);
        }
        if !name.is_empty() && ob.starts_with(name) {
            if found.is_some() {
                return None;
            }
            found = Some(o);
        }
    }
    found
}

fn file_error(file: &[u8], msg: &str) {
    let mut line = prog().into_bytes();
    line.push(b':');
    line.push(b' ');
    line.extend_from_slice(&quotef(file));
    line.extend_from_slice(b": ");
    line.extend_from_slice(msg.as_bytes());
    line.push(b'\n');
    let _ = io::stderr().write_all(&line);
}

/// Whether the resolved LC_MESSAGES locale name starts with "en_", which
/// suppresses the translation-bugs line in GNU --help output
/// (coreutils emit_ancillary_info). LC_ALL > LC_MESSAGES > LANG; an
/// "en_*" locale that is not installed resolves to "C" instead.
fn lc_messages_is_en() -> bool {
    let candidate = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(std::env::var_os)
        .find(|v| !v.is_empty())
        .map(|v| v.to_string_lossy().into_owned())
        .unwrap_or_else(|| "C".to_string());
    candidate.starts_with("en_") && locale_installed(&candidate)
}

fn locale_installed(name: &str) -> bool {
    use std::sync::OnceLock;
    static LIST: OnceLock<Vec<String>> = OnceLock::new();
    let list = LIST.get_or_init(|| {
        std::process::Command::new("locale")
            .arg("-a")
            .output()
            .map(|o| {
                String::from_utf8_lossy(&o.stdout)
                    .lines()
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default()
    });
    let want = split_locale(name);
    list.iter()
        .map(|e| split_locale(e.trim()))
        .any(|(l, c)| l == want.0 && c == want.1)
}

fn split_locale(name: &str) -> (String, String) {
    match name.split_once('.') {
        Some((l, c)) => (l.to_string(), normalize_codeset(c)),
        None => (name.to_string(), String::new()),
    }
}

fn normalize_codeset(codeset: &str) -> String {
    codeset
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// Insert the translation-bugs line after the online-help footer when
/// the locale calls for it, mirroring coreutils emit_ancillary_info().
fn with_translation_line(help: &str) -> String {
    if lc_messages_is_en() {
        return help.to_string();
    }
    const ANCHOR: &str = "GNU coreutils online help: <https://www.gnu.org/software/coreutils/>\n";
    help.replacen(
        ANCHOR,
        &format!("{ANCHOR}Report any translation bugs to <https://translationproject.org/team/>\n"),
        1,
    )
}

fn main() {
    let args: Vec<Vec<u8>> = env::args_os().skip(1).map(os_bytes).collect();
    let mut stops = TabStops::new();
    let mut initial_only = false;
    let mut files: Vec<Vec<u8>> = Vec::new();
    let mut options_done = false;

    // getopt_long permutation: options are recognized anywhere before
    // "--"; non-option arguments are collected as operands in order.
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if options_done || a.is_empty() || a[0] != b'-' || a.len() == 1 {
            files.push(a.clone());
        } else if a.as_slice() == b"--" {
            options_done = true;
        } else if a[1] == b'-' {
            // long option
            let body = &a[2..];
            if let Some(eq) = body.iter().position(|&c| c == b'=') {
                let (name, val) = (&body[..eq], &body[eq + 1..]);
                match resolve_long(name) {
                    Some("tabs") => {
                        let errs = stops.parse(val);
                        if !errs.is_empty() {
                            tab_errors(errs);
                        }
                    }
                    Some(canon) => {
                        eprintln!("{}: option '--{}' doesn't allow an argument", prog(), canon);
                        usage_err();
                    }
                    None => {
                        let mut msg = prog().into_bytes();
                        msg.extend_from_slice(b": unrecognized option '--");
                        msg.extend_from_slice(body);
                        msg.extend_from_slice(b"'\n");
                        let _ = io::stderr().write_all(&msg);
                        usage_err();
                    }
                }
            } else {
                match resolve_long(body) {
                    Some("initial") => initial_only = true,
                    Some("tabs") => {
                        i += 1;
                        if i >= args.len() {
                            eprintln!("{}: option '--tabs' requires an argument", prog());
                            usage_err();
                        }
                        let errs = stops.parse(&args[i]);
                        if !errs.is_empty() {
                            tab_errors(errs);
                        }
                    }
                    Some("help") => {
                        print!(
                            "Usage: {} [OPTION]... [FILE]...\n{}",
                            prog(),
                            with_translation_line(HELP_BODY)
                        );
                        return;
                    }
                    Some("version") => {
                        print!("{}", VERSION);
                        return;
                    }
                    Some(_) => unreachable!(),
                    None => {
                        let mut msg = prog().into_bytes();
                        msg.extend_from_slice(b": unrecognized option '--");
                        msg.extend_from_slice(body);
                        msg.extend_from_slice(b"'\n");
                        let _ = io::stderr().write_all(&msg);
                        usage_err();
                    }
                }
            }
        } else {
            // short options; digits are 0::..9:: optional-arg options:
            // "-45" means option '4' with optarg "5" -> parse "45".
            let chars = &a[1..];
            let mut j = 0;
            while j < chars.len() {
                let c = chars[j];
                match c {
                    b'i' => initial_only = true,
                    b't' => {
                        let rest = &chars[j + 1..];
                        let v: &[u8] = if !rest.is_empty() {
                            rest
                        } else {
                            i += 1;
                            if i >= args.len() {
                                eprintln!("{}: option requires an argument -- 't'", prog());
                                usage_err();
                            }
                            &args[i]
                        };
                        let errs = stops.parse(v);
                        if !errs.is_empty() {
                            tab_errors(errs);
                        }
                        j = chars.len();
                        continue;
                    }
                    b'0'..=b'9' => {
                        // optarg = rest of this arg, or the single digit;
                        // the reference parses from the digit itself.
                        let mut spec = vec![c];
                        spec.extend_from_slice(&chars[j + 1..]);
                        let errs = stops.parse(&spec);
                        if !errs.is_empty() {
                            tab_errors(errs);
                        }
                        j = chars.len();
                        continue;
                    }
                    _ => {
                        let mut msg = prog().into_bytes();
                        msg.extend_from_slice(b": invalid option -- '");
                        msg.push(c);
                        msg.extend_from_slice(b"'\n");
                        let _ = io::stderr().write_all(&msg);
                        usage_err();
                    }
                }
                j += 1;
            }
        }
        i += 1;
    }

    if let Err(e) = stops.finalize() {
        tab_errors(vec![e]);
    }

    // GNU streams files continuously (column state carries across
    // file boundaries); collect them in operand order. Read errors are
    // reported per file but do not stop processing.
    let mut input = Vec::new();
    let mut ok = true;
    let read_one = |f: &[u8], input: &mut Vec<u8>| -> Result<bool, io::Error> {
        // Returns Ok(true) if this operand was "-" (stdin).
        if f == b"-" {
            // NOTE: a closed fd 0 is silently reopened to /dev/null by
            // the Rust runtime before main(), so the reference's EBADF
            // diagnostic cannot be reproduced here.
            io::stdin().read_to_end(input)?;
            Ok(true)
        } else {
            fs::File::open(os_path(f))?.read_to_end(input)?;
            Ok(false)
        }
    };
    if files.is_empty() {
        match read_one(b"-", &mut input) {
            Ok(_) => {}
            Err(e) => {
                file_error(b"-", &io_errmsg(&e));
                ok = false;
            }
        }
    } else {
        for f in &files {
            match read_one(f, &mut input) {
                Ok(_) => {}
                Err(e) => {
                    file_error(f, &io_errmsg(&e));
                    ok = false;
                }
            }
        }
    }
    match expand(&input, &stops, initial_only) {
        Ok(o) => {
            let mut out = io::stdout().lock();
            if let Err(e) = out.write_all(&o).and_then(|_| out.flush()) {
                if e.kind() == io::ErrorKind::BrokenPipe {
                    // The reference dies on SIGPIPE; approximate the
                    // observable exit status.
                    std::process::exit(141);
                }
                eprintln!("{}: write error: {}", prog(), io_errmsg(&e));
                std::process::exit(1);
            }
        }
        Err(e) => {
            eprintln!("{}: {}", prog(), e);
            std::process::exit(1);
        }
    }
    std::process::exit(if ok { 0 } else { 1 });
}
