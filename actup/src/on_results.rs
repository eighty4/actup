use std::{
    io::{BufWriter, Result, StdoutLock, Write, stdout},
    process::ExitCode,
};

use crate::{WorkflowUpgrades, ansi::green_checkmark, color::ColorDepth};
use actup_api::{RepoActionUpgradeResult, UpgradedWorkflow, WorkflowUpgradeResult};

struct PrintResultState {
    all_up_to_date: bool,
    any_workflow_errors: bool,
    print_widths: CalculatedPrintWidths,
    /// Includes RepoActionUpgradeResult::{Documented, Rewritten, Upgraded}.
    upgraded_count: usize,
}

//  TITLE_COLUMN          RESULT_COLUMN
// `  ci_verify.sh`
// `    actions/checkout    abcdefabcdefabcdefabcdefabcdefabcdefabcd -> Already up to date!`
// `    pnpm/setup                                                   -> v1.2.3`
//  | |                 |
//  | |                 \------- RESULT_MARGIN pads between title column and result column
//  | \------------------------- ACTION_INDENT indents repo action names under workflow name
//  \--------------------------- VIEW_OFFSET indents all result output
const ACTION_INDENT: usize = 2;
const RESULT_MARGIN: usize = 4;
const VIEW_OFFSET: usize = 2;

#[derive(Default)]
struct CalculatedPrintWidths {
    action_name_max: usize,
    version_ref_max: usize,
    workflow_name_max: usize,
}

impl CalculatedPrintWidths {
    fn action_title_width(&self) -> usize {
        self.workflow_title_width() - ACTION_INDENT
    }

    fn workflow_title_width(&self) -> usize {
        self.workflow_name_max
            .max(self.action_name_max + ACTION_INDENT)
            + RESULT_MARGIN
    }
}

impl From<&WorkflowUpgrades<String>> for PrintResultState {
    fn from(workflows: &WorkflowUpgrades<String>) -> Self {
        let mut all_up_to_date = true;
        let mut any_workflow_errors = false;
        let mut print_widths = CalculatedPrintWidths::default();
        let mut upgraded_count = 0;
        for (filename, workflow_result) in workflows {
            print_widths.workflow_name_max = print_widths.workflow_name_max.max(filename.len());
            if let WorkflowUpgradeResult::Error(_) = workflow_result {
                any_workflow_errors = true;
                all_up_to_date = false;
            }
            if let WorkflowUpgradeResult::Upgraded(upgraded_workflow) = workflow_result {
                all_up_to_date = false;
                for repo_action in &upgraded_workflow.repo_actions {
                    print_widths.action_name_max = print_widths
                        .action_name_max
                        .max(repo_action.location.to_string().chars().count());
                    for from in &repo_action.from {
                        print_widths.version_ref_max =
                            print_widths.version_ref_max.max(format!("{from}").len());
                    }
                    if let RepoActionUpgradeResult::Documented(_)
                    | RepoActionUpgradeResult::Rewritten(_)
                    | RepoActionUpgradeResult::Upgraded(_) = &repo_action.to
                    {
                        upgraded_count += 1;
                    }
                }
            }
        }
        PrintResultState {
            all_up_to_date,
            any_workflow_errors,
            print_widths,
            upgraded_count,
        }
    }
}

pub fn on_workflow_upgrades(
    color: &ColorDepth,
    workflows: &WorkflowUpgrades<String>,
) -> Result<ExitCode> {
    use WorkflowUpgradeResult::*;
    let print_state = PrintResultState::from(workflows);
    let stdout = stdout();
    let mut w = BufWriter::new(stdout.lock());
    if print_state.all_up_to_date {
        writeln!(
            w,
            "{} Checked {} {} and all GitHub actions are up to date!",
            green_checkmark(color),
            workflows.len(),
            if workflows.len() == 1 {
                "workflow"
            } else {
                "workflows"
            }
        )?;
        w.flush()?;
        return Ok(ExitCode::SUCCESS);
    }
    let wtw = &print_state.print_widths.workflow_title_width();
    let mut workflows: Vec<_> = workflows.iter().collect();
    workflows.sort_unstable_by(|w1, w2| w1.0.cmp(w2.0));

    writeln!(w)?;
    for (filename, workflow_result) in &workflows {
        match workflow_result {
            AlreadyUpToDate => {
                writeln!(w, "{:VIEW_OFFSET$}{filename:<wtw$}already up to date", "")?;
            }
            Error(err) => {
                writeln!(
                    w,
                    "{:VIEW_OFFSET$}{filename:<wtw$}uh-oh, spaghetti-o's! {err}",
                    ""
                )?;
            }
            NothingToUpgrade => {
                writeln!(
                    w,
                    "{:VIEW_OFFSET$}{filename:<wtw$}no actions to upgrade",
                    ""
                )?;
            }
            Upgraded(upgraded_workflow) => {
                writeln!(w, "{:VIEW_OFFSET$}{filename}", "")?;
                print_workflow_upgrades(&print_state.print_widths, &mut w, upgraded_workflow)?;
            }
        }
        writeln!(w)?;
    }
    writeln!(
        w,
        "{} Upgraded {} GitHub {}!",
        green_checkmark(color),
        print_state.upgraded_count,
        match print_state.upgraded_count {
            1 => "action",
            _ => "actions",
        }
    )?;
    w.flush()?;
    Ok(if print_state.any_workflow_errors {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
}

fn print_workflow_upgrades(
    print_widths: &CalculatedPrintWidths,
    w: &mut BufWriter<StdoutLock>,
    upgraded_workflow: &UpgradedWorkflow,
) -> Result<()> {
    use RepoActionUpgradeResult::*;
    let mut repo_actions: Vec<_> = upgraded_workflow.repo_actions.iter().collect();
    repo_actions.sort_unstable_by(|a, b| a.location.cmp(&b.location));
    let atw = &print_widths.action_title_width();
    let vw = &print_widths.version_ref_max;
    let indent = ACTION_INDENT + VIEW_OFFSET;
    for repo_action in &repo_actions {
        match &repo_action.to {
            AlreadyUpToDate => {
                writeln!(
                    w,
                    "{:indent$}{:<atw$}{:>vw$}",
                    "", repo_action.location, "already up to date!",
                )?;
            }
            Documented(_) => {
                writeln!(
                    w,
                    "{:indent$}{:<atw$}{:>vw$}",
                    "", repo_action.location, "updated tag comment (non-upgrade)",
                )?;
            }
            NotFound => {
                writeln!(
                    w,
                    "{:indent$}{:<atw$}{:>vw$}",
                    "", repo_action.location, "not found!",
                )?;
            }
            Rewritten(_) => {
                writeln!(
                    w,
                    "{:indent$}{:<atw$}{:>vw$}",
                    "", repo_action.location, "rewrote to `@{sha} # {tag}` (non-upgrade)",
                )?;
            }
            Upgraded(to) => {
                match repo_action.from.first() {
                    None => continue,
                    Some(from) => {
                        writeln!(
                            w,
                            "{:indent$}{:<atw$}{:>vw$} -> {}",
                            "", repo_action.location, from, to.tag_name,
                        )?;
                    }
                }
                for from in repo_action.from.iter().skip(1) {
                    writeln!(w, "{:indent$}{:<atw$}{:>vw$}", "", "", from,)?;
                }
            }
        }
    }
    Ok(())
}
