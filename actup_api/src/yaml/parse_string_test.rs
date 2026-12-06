use crate::yaml::{YamlStringScalar, parse_string_scalar};

fn parse_and_test_result(input: &str, expected: Result<YamlStringScalar, ()>) {
    let actual = parse_string_scalar(input);
    assert_eq!(actual.is_ok(), expected.is_ok());
    if let Ok(actual) = actual
        && let Ok(expected) = expected
    {
        assert_eq!(actual.content, expected.content, "on input: {input}");
        assert_eq!(actual.comment, expected.comment, "on input: {input}");
    }
}

#[test]
fn test_parse_string_scalar_unquoted() {
    for (input, expected) in [
        (
            "value",
            Ok(YamlStringScalar {
                content: "value".into(),
                comment: None,
            }),
        ),
        (
            "  value  ",
            Ok(YamlStringScalar {
                content: "value".into(),
                comment: None,
            }),
        ),
        (
            "value # comment",
            Ok(YamlStringScalar {
                content: "value".into(),
                comment: Some(" comment".into()),
            }),
        ),
        (
            "value #comment",
            Ok(YamlStringScalar {
                content: "value".into(),
                comment: Some("comment".into()),
            }),
        ),
        (
            "value # comment # comment",
            Ok(YamlStringScalar {
                content: "value".into(),
                comment: Some(" comment # comment".into()),
            }),
        ),
        (
            "value#not-comment",
            Ok(YamlStringScalar {
                content: "value#not-comment".into(),
                comment: None,
            }),
        ),
    ] {
        parse_and_test_result(input, expected);
    }
}

#[test]
fn test_parse_single_tick_quoted_string() {
    for (input, expected) in [
        (
            "'value'",
            Ok(YamlStringScalar {
                content: "value".into(),
                comment: None,
            }),
        ),
        (
            "  'value'  ",
            Ok(YamlStringScalar {
                content: "value".into(),
                comment: None,
            }),
        ),
        (
            "'value' # comment",
            Ok(YamlStringScalar {
                content: "value".into(),
                comment: Some(" comment".into()),
            }),
        ),
        ("'value'# comment", Err(())),
        ("'value' '", Err(())),
        ("'value", Err(())),
        (r#"'value""#, Err(())),
    ] {
        parse_and_test_result(input, expected);
    }
}

#[test]
fn test_parse_double_tick_quoted_string() {
    for (input, expected) in [
        (
            r#""value""#,
            Ok(YamlStringScalar {
                content: "value".into(),
                comment: None,
            }),
        ),
        (
            r#"  "value"  "#,
            Ok(YamlStringScalar {
                content: "value".into(),
                comment: None,
            }),
        ),
        (
            r#""value" # comment"#,
            Ok(YamlStringScalar {
                content: "value".into(),
                comment: Some(" comment".into()),
            }),
        ),
        (r##""value"# comment"##, Err(())),
        (r#""value" ""#, Err(())),
        (r#""value"#, Err(())),
        (r#""va\"#, Err(())),
        (r#""value'"#, Err(())),
    ] {
        parse_and_test_result(input, expected);
    }
}
