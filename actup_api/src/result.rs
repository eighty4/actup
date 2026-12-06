use std::{
    error::Error,
    fmt::{Display, Formatter},
    path::PathBuf,
    range::Range,
    sync::Arc,
};

pub type UpgradeActionsResult = Result<Vec<WorkflowUpgradeResult>, UpgradeActionsError>;

#[derive(Debug)]
pub enum UpgradeActionsError {
    /// GraphQL API auth failure communicated with a 401 or 403 response
    GitHubAuth,
    /// GraphQL API rate limit exceeded communicated with a 403 response
    GraphQLRateLimited,
    /// Error message returned by [UpgradeActionsHttpTransport]
    HttpRequest(String),
    /// Status code of authorized HTTP requests that resulted in non-200 responses
    HttpResponse(u16),
}

impl Error for UpgradeActionsError {}

impl Display for UpgradeActionsError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let api: &str = "GitHub GraphQL API";
        match self {
            Self::GitHubAuth => write!(f, "{api} auth failed"),
            Self::GraphQLRateLimited => write!(f, "{api} rate limit exceeded"),
            Self::HttpRequest(err) => write!(f, "{api} request resulted in an error: {err}"),
            Self::HttpResponse(status_code) => {
                write!(f, "{api} status code {status_code} was unexpected")
            }
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum WorkflowUpgradeResult {
    AlreadyUpToDate,
    Error(WorkflowUpgradeError),
    NothingToUpgrade,
    Upgraded(UpgradedWorkflow),
}

#[derive(Debug, PartialEq)]
pub struct UpgradedWorkflow {
    pub repo_actions: Vec<UpgradedRepoAction>,
    pub yaml_content: String,
}

#[derive(Debug, PartialEq)]
pub enum WorkflowUpgradeError {
    InvalidActionYaml {
        job: String,
        message: String,
        range: Range<usize>,
    },
    InvalidActionSpecifier {
        job: String,
        message: String,
        range: Range<usize>,
    },
}

impl Error for WorkflowUpgradeError {}

impl Display for WorkflowUpgradeError {
    fn fmt(&self, _f: &mut Formatter<'_>) -> std::fmt::Result {
        todo!();
    }
}

#[derive(Debug, PartialEq)]
pub struct UpgradedRepoAction {
    pub location: Arc<GitHubRepoAction>,
    pub from: Vec<RepoActionSourceVersion>,
    pub to: RepoActionUpgradeResult,
}

#[derive(Debug, PartialEq, Eq, Hash)]
pub enum RepoActionSourceVersion {
    Branch(GitRepoBranch),
    CommitOid(String),
    Tag(GitRepoTag),
    Unresolved(String),
}

impl Display for RepoActionSourceVersion {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let display = match self {
            Self::Branch(branch) => &branch.branch_name,
            Self::CommitOid(oid) => oid,
            Self::Tag(tag) => &tag.tag_name,
            Self::Unresolved(specifier) => specifier,
        };
        write!(f, "{display}")
    }
}

/// Outcome of upgrading a [GitHubRepoAction] after it has been successfully parsed from a workflow.
#[derive(Debug, PartialEq)]
pub enum RepoActionUpgradeResult {
    /// The GitHub action was already at the repository's latest release and correctly documented.
    AlreadyUpToDate,
    /// The GitHub action's ref was an already up-to-date commit SHA, but the commented tag name was missing or incorrect and has been updated.
    Documented(GitRepoTag),
    /// The GitHub action's repository could not be found.
    NotFound,
    /// The GitHub action's ref resolved to a tag or batch that point to the latest release's commit SHA and the action's ref was updated to use the stable commit SHA.
    Rewritten(GitRepoTag),
    /// The GitHub action was upgraded to this tag.
    Upgraded(GitRepoTag),
}

#[derive(Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct GitHubRepoAction {
    pub owner: String,
    pub repo: String,
    pub subpath: Option<PathBuf>,
}

impl Display for GitHubRepoAction {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let s = match &self.subpath {
            None => format!("{}/{}", self.owner, self.repo),
            Some(subpath) => format!("{}/{}/{}", self.owner, self.repo, subpath.to_string_lossy()),
        };
        f.pad(&s)
    }
}

#[derive(Debug, PartialEq, Eq, Hash)]
pub struct GitRepoBranch {
    pub commit_oid: String,
    pub branch_name: String,
}

#[derive(Debug, PartialEq, Eq, Hash)]
pub struct GitRepoTag {
    pub commit_oid: String,
    pub tag_name: String,
}
