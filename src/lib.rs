use spinners::{Spinner, Spinners, Stream};
use std::env;
use std::io::{self, IsTerminal, Write};
use std::process::{Command, ExitStatus, Stdio};
use std::thread;
use std::time::Duration;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ThemeMode {
    Dark,
    Light,
}

pub fn env_truthy(name: &str) -> bool {
    matches!(
        env::var(name),
        Ok(value)
            if matches!(
                value.trim().to_ascii_lowercase().as_str(),
                "1" | "true" | "yes" | "on"
            )
    )
}

pub fn detect_theme_mode() -> ThemeMode {
    match env::var("ZSH_THEME_MODE") {
        Ok(mode) if mode.eq_ignore_ascii_case("light") => ThemeMode::Light,
        _ => ThemeMode::Dark,
    }
}

fn spinner_accent() -> &'static str {
    match detect_theme_mode() {
        ThemeMode::Light => "\x1b[38;2;100;74;201m",
        ThemeMode::Dark => "\x1b[38;2;189;147;249m",
    }
}

pub fn spinner_enabled(disable_env: &str) -> bool {
    io::stderr().is_terminal() && !env_truthy(disable_env)
}

pub struct SpinnerGuard {
    inner: Option<Spinner>,
}

impl SpinnerGuard {
    pub fn start(enabled: bool, title: &str) -> Self {
        if enabled {
            let styled = format!("{}{}\x1b[0m", spinner_accent(), title);
            Self {
                inner: Some(Spinner::with_stream(Spinners::Dots, styled, Stream::Stderr)),
            }
        } else {
            Self { inner: None }
        }
    }

    pub fn stop(&mut self) {
        if let Some(spinner) = self.inner.as_mut() {
            spinner.stop();
            let _ = write!(io::stderr(), "\r\x1b[2K");
            let _ = io::stderr().flush();
        }
        self.inner = None;
    }
}

impl Drop for SpinnerGuard {
    fn drop(&mut self) {
        self.stop();
    }
}

pub fn run_command_with_spinner(
    title: &str,
    disable_env: &str,
    command: &str,
    args: &[String],
) -> io::Result<ExitStatus> {
    let mut spinner = SpinnerGuard::start(spinner_enabled(disable_env), title);
    let status = Command::new(command)
        .args(args)
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status();
    spinner.stop();
    status
}

pub fn wait_for_pid_with_spinner(
    title: &str,
    disable_env: &str,
    pid: u32,
    poll_interval: Duration,
) -> io::Result<()> {
    let mut spinner = SpinnerGuard::start(spinner_enabled(disable_env), title);
    while process_exists(pid)? {
        thread::sleep(poll_interval);
    }
    spinner.stop();
    Ok(())
}

fn process_exists(pid: u32) -> io::Result<bool> {
    let status = Command::new("/bin/kill")
        .arg("-0")
        .arg(pid.to_string())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()?;
    Ok(status.success())
}
