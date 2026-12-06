use std::str::FromStr;

use crate::github::parsed_workflow::{
    ParseGitHubActionError::*,
    ParsedGitHubAction::{self, *},
};

#[test]
fn test_parse_github_action_happy_paths() {
    use std::sync::Arc;

    use crate::{GitHubRepoAction, github::parsed_workflow::ParsedGitHubRepoAction};

    for (specifier, result) in [
        (
            "docker://betty.ceviche",
            Ok(Docker {
                uri: "docker://betty.ceviche".into(),
            }),
        ),
        (
            "./action",
            Ok(Filesystem {
                path: "./action".into(),
            }),
        ),
        (
            "$/cut",
            Ok(SelfRepoRef {
                path: "./cut".into(),
                original_specifier: "$/cut".into(),
            }),
        ),
        (
            "eighty4/actup@900dcafeb007f4c3347sbee5eedf00d900913bad",
            Ok(Repository(ParsedGitHubRepoAction {
                location: Arc::new(GitHubRepoAction {
                    owner: "eighty4".into(),
                    repo: "actup".into(),
                    subpath: None,
                }),
                version_ref: "900dcafeb007f4c3347sbee5eedf00d900913bad".into(),
                tag_comment: None,
            })),
        ),
        (
            "eighty4/actup@900dcafeb007f4c3347sbee5eedf00d900913bad # v8.6.7",
            Ok(Repository(ParsedGitHubRepoAction {
                location: Arc::new(GitHubRepoAction {
                    owner: "eighty4".into(),
                    repo: "actup".into(),
                    subpath: None,
                }),
                version_ref: "900dcafeb007f4c3347sbee5eedf00d900913bad".into(),
                tag_comment: Some("v8.6.7".into()),
            })),
        ),
        (
            "eighty4/actup@900dcafeb007f4c3347sbee5eedf00d900913bad #  v8.6.7",
            Ok(Repository(ParsedGitHubRepoAction {
                location: Arc::new(GitHubRepoAction {
                    owner: "eighty4".into(),
                    repo: "actup".into(),
                    subpath: None,
                }),
                version_ref: "900dcafeb007f4c3347sbee5eedf00d900913bad".into(),
                tag_comment: Some("v8.6.7".into()),
            })),
        ),
        (
            "eighty4/actup@v3",
            Ok(Repository(ParsedGitHubRepoAction {
                location: Arc::new(GitHubRepoAction {
                    owner: "eighty4".into(),
                    repo: "actup".into(),
                    subpath: None,
                }),
                version_ref: "v3".into(),
                tag_comment: None,
            })),
        ),
        (
            "eighty4/actup/nested/subpath@v3",
            Ok(Repository(ParsedGitHubRepoAction {
                location: Arc::new(GitHubRepoAction {
                    owner: "eighty4".into(),
                    repo: "actup".into(),
                    subpath: Some("nested/subpath".into()),
                }),
                version_ref: "v3".into(),
                tag_comment: None,
            })),
        ),
        (
            "homebrew/actions/setup-homebrew@b5774e604ae5b43db5b6eb59a831cb604f1ce660 # 2026.12.07.1",
            Ok(Repository(ParsedGitHubRepoAction {
                location: Arc::new(GitHubRepoAction {
                    owner: "homebrew".into(),
                    repo: "actions".into(),
                    subpath: Some("setup-homebrew".into()),
                }),
                version_ref: "b5774e604ae5b43db5b6eb59a831cb604f1ce660".into(),
                tag_comment: Some("2026.12.07.1".into()),
            })),
        ),
        (
            "eighty4/actup v3",
            Err(InvalidActionSpecifier(
                "GitHub action needs be specified like `actions/checkout@v1`".into(),
            )),
        ),
        (
            "'actions/checkout' 'v3'",
            Err(InvalidActionYaml(
                "GitHub action `uses:` content is invalid YAML".into(),
            )),
        ),
    ] {
        assert_eq!(
            ParsedGitHubAction::from_str(specifier),
            result,
            "parsing {specifier}"
        );
    }
}
