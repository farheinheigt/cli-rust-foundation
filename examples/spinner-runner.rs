use cli_rust_foundation::run_command_with_spinner;
use std::env;
use std::process;

fn main() {
    if let Err(err) = run() {
        eprintln!("{err}");
        process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let mut title = String::from("Operation en cours...");

    loop {
        match args.next().as_deref() {
            Some("--title") => {
                title = args
                    .next()
                    .ok_or_else(|| String::from("missing value after --title"))?;
            }
            Some("--") => break,
            Some(other) => return Err(format!("unexpected argument: {other}")),
            None => {
                return Err(String::from(
                    "usage: spinner-runner [--title <text>] -- <command>",
                ))
            }
        }
    }

    let command = args
        .next()
        .ok_or_else(|| String::from("missing command after --"))?;
    let rest = args.collect::<Vec<_>>();
    let status =
        run_command_with_spinner(&title, "CLI_RUST_FOUNDATION_NO_SPINNER", &command, &rest)
            .map_err(|err| err.to_string())?;
    process::exit(status.code().unwrap_or(1));
}
