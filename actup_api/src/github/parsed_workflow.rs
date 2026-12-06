use std::{path::PathBuf, str::FromStr, sync::Arc};

use crate::{
    GitHubRepoAction,
    yaml::{YamlStringScalar, parse_string_scalar},
};

#[cfg_attr(test, derive(PartialEq))]
#[derive(Debug)]
pub enum ParseGitHubActionError {
    InvalidActionYaml(String),
    InvalidActionSpecifier(String),
}

#[derive(Debug, PartialEq)]
pub enum ParsedGitHubAction {
    /// https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#example-using-a-docker-hub-action
    Docker {
        uri: String,
    },
    /// https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#example-using-an-action-in-the-same-repository-as-the-workflow-at-the-running-commit-recommended
    SelfRepoRef {
        path: PathBuf,
        original_specifier: String,
    },
    /// https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#example-using-an-action-in-the-same-repository-as-the-workflow
    Filesystem {
        path: PathBuf,
    },
    Repository(ParsedGitHubRepoAction),
}

impl FromStr for ParsedGitHubAction {
    type Err = ParseGitHubActionError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s: YamlStringScalar = parse_string_scalar(s).map_err(|_| {
            ParseGitHubActionError::InvalidActionYaml(
                "GitHub action `uses:` content is invalid YAML".into(),
            )
        })?;
        if s.content.starts_with("docker://") {
            Ok(Self::Docker { uri: s.content })
        } else if s.content.starts_with("./") {
            Ok(Self::Filesystem {
                path: PathBuf::from(s.content),
            })
        } else if let Some(self_repo_prefix_stripped) = s.content.strip_prefix("$/") {
            Ok(Self::SelfRepoRef {
                path: PathBuf::from(format!("./{self_repo_prefix_stripped}")),
                original_specifier: s.content,
            })
        } else {
            ParsedGitHubRepoAction::try_from(s)
                .map(Self::Repository)
                .map_err(ParseGitHubActionError::InvalidActionSpecifier)
        }
    }
}

#[derive(Debug, Eq, Hash, PartialEq)]
pub struct ParsedGitHubRepoAction {
    pub location: Arc<GitHubRepoAction>,
    /// Specified with ref in `{owner}/{repo}@{ref}`.
    pub version_ref: String,
    /// Specified in the yaml comment like ` # v1.2.3`.
    pub tag_comment: Option<String>,
}

impl ParsedGitHubRepoAction {
    fn on_uses_action_parse_error() -> String {
        "GitHub action needs be specified like `actions/checkout@v1`".into()
    }

    fn on_uses_action_whitespace_error() -> String {
        "GitHub action valid commit SHAs or tag names cannot contain whitespace".into()
    }
}

// TODO support parsing the variances of double-quoted and literal block multi-line strings
impl TryFrom<YamlStringScalar> for ParsedGitHubRepoAction {
    type Error = String;

    fn try_from(s: YamlStringScalar) -> Result<Self, Self::Error> {
        let (name_with_owner, version_specifier) = s
            .content
            .split_once('@')
            .ok_or_else(Self::on_uses_action_parse_error)?;
        let (owner, repo) = name_with_owner
            .split_once('/')
            .ok_or_else(Self::on_uses_action_parse_error)?;
        let (repo, subpath) = match repo.split_once('/') {
            Some((repo, subpath)) => (repo.to_string(), Some(PathBuf::from(subpath))),
            None => (repo.to_string(), None),
        };
        if version_specifier.contains(char::is_whitespace) {
            Err(Self::on_uses_action_whitespace_error())
        } else {
            Ok(ParsedGitHubRepoAction {
                location: Arc::new(GitHubRepoAction {
                    owner: owner.into(),
                    repo,
                    subpath,
                }),
                version_ref: version_specifier.to_string(),
                tag_comment: s.comment.map(|tag_comment| tag_comment.trim().to_string()),
            })
        }
    }
}
