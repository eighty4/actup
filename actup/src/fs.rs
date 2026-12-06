use std::env::current_dir;
use std::fs::{read_dir, read_to_string, write};
use std::io::ErrorKind;
use std::path::{Path, PathBuf, absolute};

use actup_api::WorkflowUpgradeResult;

use crate::WorkflowUpgrades;

pub fn find_workflows_directory() -> Option<PathBuf> {
    let from_cwd = PathBuf::from(".github/workflows");
    if from_cwd.is_dir() {
        absolute(from_cwd).ok()
    } else {
        current_dir().ok().filter(|cwd| cwd.ends_with(from_cwd))
    }
}

pub fn list_workflow_files(workflows_dir: &Path) -> Vec<PathBuf> {
    read_dir(workflows_dir)
        .map(|dir_read| {
            dir_read
                .filter_map(Result::ok)
                .map(|entry| entry.path())
                .filter(|p| {
                    matches!(
                        p.extension().and_then(|ext| ext.to_str()),
                        Some("yaml" | "yml")
                    )
                })
                .collect()
        })
        .unwrap()
}

pub fn read_workflows(workflow_paths: &[PathBuf]) -> Result<Vec<String>, String> {
    let mut workflow_yamls: Vec<String> = Vec::with_capacity(workflow_paths.len());
    for workflow_path in workflow_paths {
        workflow_yamls.push(
            read_to_string(workflow_path).map_err(|err| match err.kind() {
                ErrorKind::NotFound => {
                    format!("the workflow file `{}` could not be found", workflow_path.to_string_lossy())
                }
                ErrorKind::PermissionDenied => {
                    format!(
                        "the current user's privileges are not sufficient for the workflow file `{}`",
                        workflow_path.to_string_lossy()
                    )
                }
                _ => format!("reading the workflow file `{}` errored with: {err}", workflow_path.to_string_lossy()),
            })?,
        );
    }
    Ok(workflow_yamls)
}

pub fn write_upgraded_workflows(workflows: &WorkflowUpgrades<PathBuf>) -> Result<(), String> {
    let mut errors: Option<Vec<PathBuf>> = None;
    for (path, workflow_result) in workflows {
        if let WorkflowUpgradeResult::Upgraded(upgraded_workflow) = workflow_result
            && write(path, &upgraded_workflow.yaml_content).is_err()
        {
            errors.get_or_insert_default().push(path.clone());
        }
    }
    if let Some(errors) = errors
        && !errors.is_empty()
    {
        let filenames: Vec<String> = errors
            .into_iter()
            .map(|path| path.file_name().unwrap().to_string_lossy().to_string())
            .collect();
        Err(format!(
            "failed writing results to workflow {} {}",
            match filenames.len() {
                1 => "file",
                _ => "files",
            },
            match filenames.split_last().unwrap() {
                (single, []) => format!("`{single}`"),
                (last, preceeding) => format!(
                    "{} and `{}`",
                    preceeding
                        .iter()
                        .map(|filename| format!("`{filename}`"))
                        .collect::<Vec<_>>()
                        .join(", "),
                    last
                ),
            }
        ))
    } else {
        Ok(())
    }
}
