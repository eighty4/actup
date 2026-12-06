use std::str::FromStr;

use crate::semver::Semver;

impl Semver {
    pub fn new(
        major: u32,
        minor: u32,
        patch: u32,
        prerelease: Option<String>,
        build: Option<String>,
    ) -> Self {
        Self {
            major,
            minor,
            patch,
            prerelease,
            build,
        }
    }
}

#[test]
fn test() {
    for (input, result) in [
        ("v1.2.3", Ok(Semver::new(1, 2, 3, None, None))),
        (
            "v1.2.3-123.abc",
            Ok(Semver::new(1, 2, 3, Some("123.abc".into()), None)),
        ),
        (
            "v1.2.3+123.abc",
            Ok(Semver::new(1, 2, 3, None, Some("123.abc".into()))),
        ),
        ("v3", Err(())),
        (
            "v4294967295.0.0",
            Ok(Semver::new(4294967295, 0, 0, None, None)),
        ),
        ("v4294967296.0.0", Err(())),
    ] {
        assert_eq!(Semver::from_str(input), result);
    }
}
