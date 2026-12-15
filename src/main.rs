// SPDX-License-Identifier: GPL-3.0-or-later
//! true — always succeeds; honors --help/--version only as sole operand.

#![forbid(unsafe_code)]

use sigmaos_true::run;
use std::env;
use std::io::{self, Write};
use std::os::unix::ffi::OsStrExt;
use std::process::ExitCode;

fn usage_full(prog: &[u8]) -> Vec<u8> {
    let mut v = Vec::new();
    v.extend_from_slice(b"Usage: ");
    v.extend_from_slice(prog);
    v.extend_from_slice(b" [ignored command line arguments]\n  or:  ");
    v.extend_from_slice(prog);
    v.extend_from_slice(b" OPTION\n");
    v.extend_from_slice(
        br#"Exit with a status code indicating success.

      --help        display this help and exit
      --version     output version information and exit

NOTE: your shell may have its own version of true, which usually supersedes
the version described here.  Please refer to your shell's documentation
for details about the options it supports.

GNU coreutils online help: <https://www.gnu.org/software/coreutils/>
Full documentation <https://www.gnu.org/software/coreutils/true>
or available locally via: info '(coreutils) true invocation'
"#,
    );
    v
}

fn version_text() -> &'static [u8] {
    b"true (SigmaOS) 9.4\n\
Copyright (C) 2023 Free Software Foundation, Inc.\n\
License GPLv3+: GNU GPL version 3 or later <https://gnu.org/licenses/gpl.html>.\n\
This is free software: you are free to change and redistribute it.\n\
There is NO WARRANTY, to the extent permitted by law.\n\
\n\
Written by Jim Meyering.\n"
}

fn main() -> ExitCode {
    let argv: Vec<Vec<u8>> = env::args_os().map(|s| s.as_bytes().to_vec()).collect();
    let prog = argv.first().map(|v| v.as_slice()).unwrap_or(b"true");
    let args: Vec<String> = env::args().skip(1).collect();

    if args.len() == 1 {
        if args[0] == "--help" {
            let _ = io::stdout().write_all(&usage_full(prog));
            return ExitCode::SUCCESS;
        }
        if args[0] == "--version" {
            let _ = io::stdout().write_all(version_text());
            return ExitCode::SUCCESS;
        }
    }
    ExitCode::from(run(&args) as u8)
}
