use std::path::PathBuf;

use crate::GitHubRepoAction;

// TODO keeep alias gen state cached for optimizing creating and parsing
#[derive(Debug)]
pub enum RepoActionUpgradeGraphAlias {
    FromTagComment(GitHubRepoAction, String),
    FromVersionRef(GitHubRepoAction, String),
    To(GitHubRepoAction),
}

pub fn parse_graph_alias(s: &str) -> RepoActionUpgradeGraphAlias {
    debug_assert!(matches!(s.split('_').skip(1).count(), 3 | 4));
    let mut alias_parts = s.split('_').skip(1);
    let owner = hex_decode(alias_parts.next().expect("graph alias missing repo owner"));
    let repo = hex_decode(alias_parts.next().expect("graph alias missing repo name"));
    let subpath = hex_decode(
        alias_parts
            .next()
            .expect("graph alias missing repo subpath"),
    );
    let subpath = if subpath.is_empty() {
        None
    } else {
        Some(PathBuf::from(subpath))
    };
    let repo_action = GitHubRepoAction {
        owner,
        repo,
        subpath,
    };
    match alias_parts.next() {
        Some(version_suffix) => match &version_suffix[0..2] {
            "tc" => RepoActionUpgradeGraphAlias::FromTagComment(
                repo_action,
                hex_decode(&version_suffix[2..]),
            ),
            "vr" => RepoActionUpgradeGraphAlias::FromVersionRef(
                repo_action,
                hex_decode(&version_suffix[2..]),
            ),
            _ => panic!(),
        },
        None => RepoActionUpgradeGraphAlias::To(repo_action),
    }
}

pub fn alias_for_repo_action_upgrade_to_graph(repo_action: &GitHubRepoAction) -> String {
    const HEXED_PORTIONS: usize = 3;
    const HEXED_SEPARATORS: usize = HEXED_PORTIONS;
    let subpath = repo_action
        .subpath
        .as_deref()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();
    let hexed_len =
        HEXED_PORTIONS * (repo_action.owner.len() + repo_action.repo.len() + subpath.len());
    let mut alias = String::with_capacity(hexed_len + HEXED_SEPARATORS);
    alias.push('_');
    push_hex(&mut alias, &repo_action.owner);
    alias.push('_');
    push_hex(&mut alias, &repo_action.repo);
    alias.push('_');
    push_hex(&mut alias, &subpath);
    alias
}

pub fn alias_for_repo_action_upgrade_from_tag_comment_graph(
    repo_action: &GitHubRepoAction,
    tag_comment: &str,
) -> String {
    let repo_action_alias = alias_for_repo_action_upgrade_to_graph(repo_action);
    let version_alias_len = (tag_comment.len() * 2) + 3;
    let mut alias = String::with_capacity(repo_action_alias.len() + version_alias_len);
    alias.push_str(&repo_action_alias);
    alias.push_str("_tc");
    push_hex(&mut alias, tag_comment);
    alias
}

pub fn alias_for_repo_action_upgrade_from_version_ref_graph(
    repo_action: &GitHubRepoAction,
    version_ref: &str,
) -> String {
    let repo_action_alias = alias_for_repo_action_upgrade_to_graph(repo_action);
    let version_alias_len = (version_ref.len() * 2) + 3;
    let mut alias = String::with_capacity(repo_action_alias.len() + version_alias_len);
    alias.push_str(&repo_action_alias);
    alias.push_str("_vr");
    push_hex(&mut alias, version_ref);
    alias
}

const HEX: &[u8; 16] = b"0123456789abcdef";

fn push_hex(s: &mut String, v: &str) {
    for &b in v.as_bytes() {
        s.push(HEX[(b >> 4) as usize] as char);
        s.push(HEX[(b & 0x0f) as usize] as char);
    }
}

fn hex_decode(hex: &str) -> String {
    let input = hex.as_bytes();
    debug_assert!(input.len().is_multiple_of(2), "hex input has odd length");
    let mut bytes = Vec::with_capacity(input.len() / 2);
    let (pairs, _) = input.as_chunks::<2>();
    for pair in pairs {
        let high = hex_nibble(pair[0]);
        let low = hex_nibble(pair[1]);
        bytes.push((high << 4) | low);
    }
    String::from_utf8(bytes).expect("utf8 string from decoding hex")
}

fn hex_nibble(b: u8) -> u8 {
    match b {
        b'0'..=b'9' => b - b'0',
        b'a'..=b'f' => b - b'a' + 10,
        b'A'..=b'F' => b - b'A' + 10,
        hex_digit => panic!("invalid hex digit {hex_digit}"),
    }
}
