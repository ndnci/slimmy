//! `slimmy`: the command line. Works on its own; it talks to the daemon only for what the
//! daemon owns (its schedule, pausing).

fn main() -> std::process::ExitCode {
    let code = slimmy_cli::run(std::env::args_os());
    std::process::ExitCode::from(code.clamp(0, 255) as u8)
}
