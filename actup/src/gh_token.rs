use std::{env::var, process::Command};

pub fn find_gh_token() -> Option<String> {
    let token_methods: &[fn() -> Option<String>] = &[gh_token_env_var, gh_cli_token];
    token_methods.iter().find_map(|f| f())
}

fn gh_cli_token() -> Option<String> {
    Command::new("gh")
        .args(["auth", "token"])
        .output()
        .ok()
        .and_then(|output| {
            if output.status.success() {
                Some(String::from_utf8(output.stdout).expect("`gh auth token` output to be utf-8"))
            } else {
                None
            }
        })
}

fn gh_token_env_var() -> Option<String> {
    ["GH_TOKEN", "GITHUB_TOKEN"]
        .iter()
        .find_map(|name| var(name).ok())
}
