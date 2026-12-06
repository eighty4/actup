use std::range::Range;
use std::str::FromStr;

use crate::WorkflowUpgradeError;
use crate::github::parsed_workflow::{
    ParseGitHubActionError, ParsedGitHubAction, ParsedGitHubRepoAction,
};
use crate::yaml::{FoundJobUsingActions, find_jobs_using_actions};

pub type ParseWorkflowResult = Result<WorkflowWork, WorkflowUpgradeError>;

pub type WorkflowWork = Option<Vec<ActionWork>>;

#[derive(Debug)]
pub struct ActionWork {
    pub range: Range<usize>,
    pub work: ParsedActionWork,
}

#[derive(Debug)]
pub enum ParsedActionWork {
    RepoAction(ParsedGitHubRepoAction),
}

pub fn parse_workflow_work(workflow_yaml: &str) -> ParseWorkflowResult {
    let result = match find_jobs_using_actions(workflow_yaml) {
        None => None,
        Some(jobs_using_actions) => Some(jobs_using_actions.into_iter().try_fold(
            Vec::new(),
            |mut work, job_using_actions| {
                work.extend(parse_work_from_job_using_actions(
                    workflow_yaml,
                    job_using_actions,
                )?);
                Ok::<_, WorkflowUpgradeError>(work)
            },
        )?),
    };
    Ok(result)
}

fn parse_work_from_job_using_actions(
    workflow_yaml: &str,
    job_using_actions: FoundJobUsingActions,
) -> Result<Vec<ActionWork>, WorkflowUpgradeError> {
    let mut result: Vec<ActionWork> = Vec::with_capacity(job_using_actions.uses_actions.len());
    for range in job_using_actions.uses_actions {
        let parsed_action = ParsedGitHubAction::from_str(&workflow_yaml[range.start..range.end])
            .map_err(|err| match err {
                ParseGitHubActionError::InvalidActionSpecifier(message) => {
                    WorkflowUpgradeError::InvalidActionSpecifier {
                        job: job_using_actions.job_name.clone(),
                        message,
                        range,
                    }
                }
                ParseGitHubActionError::InvalidActionYaml(message) => {
                    WorkflowUpgradeError::InvalidActionYaml {
                        job: job_using_actions.job_name.clone(),
                        message,
                        range,
                    }
                }
            })?;
        result.push(match parsed_action {
            ParsedGitHubAction::Repository(repo_action) => ActionWork {
                range,
                work: ParsedActionWork::RepoAction(repo_action),
            },
            _ => continue,
        });
    }
    Ok(result)
}
