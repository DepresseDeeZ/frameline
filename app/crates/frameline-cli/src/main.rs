// SPDX-License-Identifier: Apache-2.0

//! Thin `clap` CLI binary entrypoint for `frameline`.

#![forbid(unsafe_code)]

use std::process::ExitCode;

use clap::Parser;
use frameline_cli::{Cli, run_cli};

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run_cli(cli) {
        Ok(out) => {
            if !out.text.is_empty() {
                println!("{}", out.text);
            }
            if out.success {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(err) => {
            eprintln!("frameline: {err}");
            ExitCode::FAILURE
        }
    }
}
