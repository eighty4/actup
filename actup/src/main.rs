use std::collections::HashMap;
use std::path::PathBuf;
use std::process::{ExitCode, exit};

use actup_api::{
    UpgradeActions, UpgradeActionsSpecificity, WorkflowUpgradeResult, perform_upgrade,
};

use crate::ansi::red_error;
use crate::args::{ParsedArgs, WorkflowTarget::*};
use crate::color::ColorDepth;
use crate::fs::{
    find_workflows_directory, list_workflow_files, read_workflows, write_upgraded_workflows,
};
use crate::gh_token::find_gh_token;
use crate::http::UpgradeActionsBlockingHttp;
use crate::on_results::on_workflow_upgrades;

mod ansi;
mod args;
mod color;
mod fs;
mod gh_token;
mod http;
mod on_results;

type WorkflowUpgrades<T> = HashMap<T, WorkflowUpgradeResult>;

pub fn print_help() {
    let actup_version = env!("CARGO_PKG_VERSION");
    println!(
        r#"ActUp v{actup_version}
Upgrading tool for GitHub Actions

      actup [[-f WORKFLOW_YAML]...] [--exact-from-refs] [--dry-run]

   Running `actup` without `-f` will upgrade workflows in `.github/workflows`.

   Use `--exact-from-refs` to thoroughly resolve what GitHub action refs are
   being upgraded from.

   Your GitHub auth token will be expected in GH_TOKEN or from the `gh` CLI.

   Enhance security with a fine-grained personal access token limited to
   `Public repositories` access. Create one at:
      https://github.com/settings/personal-access-tokens.
"#
    );
}

pub fn main() -> ExitCode {
    let color = ColorDepth::resolve();
    let args = match ParsedArgs::init() {
        Err(err) => error_exit(&color, &err),
        Ok(args) => args,
    };
    if args.print_help {
        print_help();
        exit(0);
    }
    run_upgrade(&color, args).unwrap_or_else(|err| error_exit(&color, &err))
}

/// TODO print log of commit messages of repo actions and print the github.com compare URL
fn run_upgrade(color: &ColorDepth, args: ParsedArgs) -> Result<ExitCode, String> {
    let gh_token = find_gh_token().ok_or_else(|| "a GitHub auth token could not be snatched from the GH_TOKEN environment variable or `gh` cli".to_string())?;
    let workflow_paths = match args.workflows {
        Directory => {
            let workflows_dir = find_workflows_directory().ok_or_else(|| {
                "your project directory does not have a `.github/workflows` directory".to_string()
            })?;
            let workflow_paths = list_workflow_files(&workflows_dir);
            if workflow_paths.is_empty() {
                Err("your project's `.github/workflows` directory has no YAML files".to_string())?;
            }
            workflow_paths
        }
        Files(workflow_paths) => workflow_paths,
    };

    let workflows = read_workflows(&workflow_paths)?;
    let opts = UpgradeActions {
        gh_token,
        http_transport: Box::new(UpgradeActionsBlockingHttp::default()),
        specificity: if args.exact_from_refs {
            UpgradeActionsSpecificity::ExactFromRefs
        } else {
            UpgradeActionsSpecificity::Lightweight
        },
        workflows,
    };
    let upgrade_result = perform_upgrade(opts).map_err(|err| err.to_string())?;
    let workflow_upgrades: WorkflowUpgrades<PathBuf> =
        workflow_paths.into_iter().zip(upgrade_result).collect();
    if !args.dry_run {
        write_upgraded_workflows(&workflow_upgrades)?;
    }
    let workflow_upgrades: WorkflowUpgrades<String> = workflow_upgrades
        .into_iter()
        .map(|(p, result)| (p.file_name().unwrap().to_string_lossy().to_string(), result))
        .collect();
    on_workflow_upgrades(color, &workflow_upgrades)
        .map_err(|_| "an io error occurred writing to stdout".to_string())
}

fn print_error(color: &ColorDepth, msg: &str) {
    eprintln!("{} {msg}", red_error(color));
}

fn error_exit(color: &ColorDepth, msg: &str) -> ! {
    print_error(color, msg);
    exit(1);
}
