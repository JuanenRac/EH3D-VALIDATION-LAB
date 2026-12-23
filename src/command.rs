// =============================================================================
// EH3D-VALIDATION-LAB - src/command.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The question of a reduction asked to a program that the person names: each selection of the case is written to a new file and the program is run on it.
//!
//! The program says with its exit code what it found: 1, the case still fails; 0, it does not. Any other ending (another code, a signal, a time that runs
//! out) stops the reduction with an error, because it would otherwise be taken as one of the two answers. Only the program the person wrote on the command
//! line is run, never anything found in the case. Its output is thrown away.

use crate::config::Config;
use crate::error::LabError;
use crate::reduce::{reduce, Reduction};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// The place of the arguments where the file of the case is put; without it the file is the last argument.
pub const PLACE: &str = "{}";

fn failed(message: impl Into<String>) -> LabError {
    LabError::Reduce(message.into())
}

/// A new file that is removed when it goes out of scope. It is made with `create_new`, so a file or a link that is already there is never written through.
struct Scratch(PathBuf);

impl Scratch {
    fn new(extension: &str, contents: &str) -> Result<Scratch, LabError> {
        for number in 0..1000u32 {
            let path = std::env::temp_dir().join(format!(
                "eh3d-reduce-{}-{number}{extension}",
                std::process::id()
            ));
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(mut file) => {
                    let scratch = Scratch(path);
                    file.write_all(contents.as_bytes())
                        .map_err(|e| failed(format!("the case cannot be written: {e}")))?;
                    return Ok(scratch);
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(failed(format!("the case cannot be written: {e}"))),
            }
        }
        Err(failed("no free name for the file of the case"))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

/// Ask the program about one selection of lines.
fn ask(
    lines: &[String],
    extension: &str,
    program: &str,
    args: &[String],
    limit: Duration,
) -> Result<bool, LabError> {
    let mut text = lines.join("\n");
    text.push('\n');
    let scratch = Scratch::new(extension, &text)?;
    let mut command = Command::new(program);
    let mut placed = false;
    for arg in args {
        if arg == PLACE {
            command.arg(&scratch.0);
            placed = true;
        } else {
            command.arg(arg);
        }
    }
    if !placed {
        command.arg(&scratch.0);
    }
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| failed(format!("the program cannot be run: {e}")))?;
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if start.elapsed() < limit => {
                std::thread::sleep(Duration::from_millis(5));
            }
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(failed(format!(
                    "the program ran for more than {} seconds",
                    limit.as_secs()
                )));
            }
            Err(e) => return Err(failed(format!("the program cannot be waited for: {e}"))),
        }
    };
    match status.code() {
        Some(0) => Ok(false),
        Some(1) => Ok(true),
        Some(code) => Err(failed(format!(
            "the program ended with the code {code}; 1 means that the case still fails and 0 that it does not"
        ))),
        None => Err(failed("the program was stopped by a signal")),
    }
}

/// Reduce the lines of a case by asking `program`. `extension` (with its dot, or empty) is kept on the file, because some programs choose the format by it.
pub fn reduce_lines(
    text: &str,
    extension: &str,
    program: &str,
    args: &[String],
    config: &Config,
) -> Result<Reduction, LabError> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let lines: Vec<String> = text.lines().map(str::to_string).collect();
    let limit = Duration::from_secs(config.reduce_timeout_seconds);
    let mut broken = None;
    let result = reduce(
        &lines,
        |selection| {
            // after an error nothing more is run: every later answer is "it does not fail"
            if broken.is_some() {
                return false;
            }
            ask(selection, extension, program, args, limit).unwrap_or_else(|error| {
                broken = Some(error);
                false
            })
        },
        config.reduce_max_tests,
    );
    match broken {
        Some(error) => Err(error),
        None => result,
    }
}
