use std::path::PathBuf;

use crate::{
    GitHubRepoAction,
    github::graphql::alias::{
        RepoActionUpgradeGraphAlias, alias_for_repo_action_upgrade_from_tag_comment_graph,
        alias_for_repo_action_upgrade_from_version_ref_graph,
        alias_for_repo_action_upgrade_to_graph, parse_graph_alias,
    },
};

#[test]
fn test_alias_for_repo_action_upgrade_to_graph() {
    for (owner, repo, subpath, result) in [
        (
            "eighty4",
            "telescreen",
            None,
            "_65696768747934_74656c6573637265656e_",
        ),
        (
            "eighty4",
            "telescreen",
            Some("path/to/action"),
            "_65696768747934_74656c6573637265656e_706174682f746f2f616374696f6e",
        ),
    ] {
        let repo_action = GitHubRepoAction {
            owner: owner.into(),
            repo: repo.into(),
            subpath: subpath.map(PathBuf::from),
        };
        let alias_str = alias_for_repo_action_upgrade_to_graph(&repo_action);
        assert_eq!(alias_str, result.to_string());
        if let RepoActionUpgradeGraphAlias::To(parsed_repo_action) = parse_graph_alias(&alias_str) {
            assert_eq!(repo_action, parsed_repo_action);
        } else {
            panic!();
        }
    }
}

#[test]
fn test_alias_for_repo_action_upgrade_from_version_ref_graph() {
    for (owner, repo, subpath, version, result) in [
        (
            "eighty4",
            "telescreen",
            None,
            "187".to_string(),
            "_65696768747934_74656c6573637265656e__vr313837",
        ),
        (
            "eighty4",
            "telescreen",
            Some("path/to/action"),
            "187".to_string(),
            "_65696768747934_74656c6573637265656e_706174682f746f2f616374696f6e_vr313837",
        ),
    ] {
        let repo_action = GitHubRepoAction {
            owner: owner.into(),
            repo: repo.into(),
            subpath: subpath.map(PathBuf::from),
        };
        let alias_str =
            alias_for_repo_action_upgrade_from_version_ref_graph(&repo_action, &version);
        assert_eq!(alias_str, result.to_string());
        if let RepoActionUpgradeGraphAlias::FromVersionRef(parsed_repo_action, parsed_version) =
            parse_graph_alias(&alias_str)
        {
            assert_eq!(repo_action, parsed_repo_action);
            assert_eq!(version, parsed_version);
        } else {
            panic!();
        }
    }
}

#[test]
fn test_alias_for_repo_action_upgrade_from_tag_comment_graph() {
    for (owner, repo, subpath, version, result) in [
        (
            "eighty4",
            "telescreen",
            None,
            "187".to_string(),
            "_65696768747934_74656c6573637265656e__tc313837",
        ),
        (
            "eighty4",
            "telescreen",
            Some("path/to/action"),
            "187".to_string(),
            "_65696768747934_74656c6573637265656e_706174682f746f2f616374696f6e_tc313837",
        ),
    ] {
        let repo_action = GitHubRepoAction {
            owner: owner.into(),
            repo: repo.into(),
            subpath: subpath.map(PathBuf::from),
        };
        let alias_str =
            alias_for_repo_action_upgrade_from_tag_comment_graph(&repo_action, &version);
        assert_eq!(alias_str, result.to_string());
        if let RepoActionUpgradeGraphAlias::FromTagComment(parsed_repo_action, parsed_version) =
            parse_graph_alias(&alias_str)
        {
            assert_eq!(repo_action, parsed_repo_action);
            assert_eq!(version, parsed_version);
        } else {
            panic!();
        }
    }
}
