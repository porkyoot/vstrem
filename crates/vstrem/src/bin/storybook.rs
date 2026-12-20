//! Standalone Storybook CLI binary (`--check-all`, `--export-png`, `--snapshot-dir`, interactive window).

use std::process::ExitCode;

use clap::Parser;
use vstrem::storybook::cli::{StorybookArgs, run_storybook_check_all, run_storybook_snapshots};
use vstrem::storybook::export::run_storybook_export;
use vstrem::storybook::window::run_storybook_window;

fn run_storybook(args: &StorybookArgs) -> ExitCode {
    if args.check_all {
        return match run_storybook_check_all(args) {
            Ok(summary) => {
                println!("{summary}");
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("storybook verify FAILED: {err}");
                ExitCode::FAILURE
            }
        };
    }
    if args.export.export_png.is_some() {
        return match run_storybook_export(args) {
            Ok(files) => {
                println!("storybook export OK: wrote {} PNGs", files.len());
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("storybook export FAILED: {err}");
                ExitCode::FAILURE
            }
        };
    }
    if let Some(dir) = &args.snapshot_dir {
        return match run_storybook_snapshots(args, dir) {
            Ok(files) => {
                println!(
                    "storybook snapshots OK: wrote {} PNGs to {}",
                    files.len(),
                    dir.display()
                );
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("storybook snapshots FAILED: {err}");
                ExitCode::FAILURE
            }
        };
    }
    if let Err(err) = run_storybook_window(args) {
        eprintln!("storybook window FAILED: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

#[derive(Debug, Parser)]
#[command(
    name = "storybook",
    about = "Interactive vstrem Atomic Design Storybook"
)]
struct Cli {
    #[command(flatten)]
    args: StorybookArgs,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    run_storybook(&cli.args)
}

#[cfg(test)]
mod tests {
    use std::process::ExitCode;

    use clap::Parser;

    use super::{Cli, run_storybook};

    #[test]
    fn check_all_flag_returns_success_exit_code() {
        let cli = Cli::parse_from(["storybook", "--check-all"]);
        assert_eq!(run_storybook(&cli.args), ExitCode::SUCCESS);
    }
}
