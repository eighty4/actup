use std::range::Range;

use crate::yaml::{FoundJobUsingActions, find_jobs_using_actions};

fn verify_range(yaml: &str, range: &Range<usize>, expected: &str) {
    assert_eq!(&yaml[*range], expected, "{:?}", range);
}

fn verify_job(yaml: &str, job: &FoundJobUsingActions, name: &str, expected: &[&str]) {
    assert_eq!(job.job_name, name.to_string());
    assert_eq!(job.uses_actions.len(), expected.len());
    for (i, expected) in expected.iter().enumerate() {
        verify_range(yaml, &job.uses_actions[i], expected);
    }
}

fn verify_result(
    yaml: &str,
    result: &Option<Vec<FoundJobUsingActions>>,
    expected: Vec<(&str, Vec<&str>)>,
) {
    match result {
        None => panic!(),
        Some(jobs) => {
            assert_eq!(jobs.len(), expected.len());
            for i in 0..jobs.len() {
                verify_job(yaml, &jobs[i], expected[i].0, &expected[i].1);
            }
        }
    }
}

#[test]
fn find_when_uses_is_and_is_not_first_in_step_sequence() {
    let yaml = r"
on:
  push:
jobs:
  whack-a-mole:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      - if: true
        uses: actions/upload-artifact@v3
";
    let result = find_jobs_using_actions(yaml);
    verify_result(
        yaml,
        &result,
        vec![(
            "whack-a-mole",
            vec!["actions/checkout@v3", "actions/upload-artifact@v3"],
        )],
    )
}

#[test]
fn find_when_steps_sandwiched_between_mapping_entries() {
    let yaml = r"
on:
  push:
jobs:
  whack-a-mole:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
    if: inputs.kapow
";
    let result = find_jobs_using_actions(yaml);
    verify_result(
        yaml,
        &result,
        vec![("whack-a-mole", vec!["actions/checkout@v3"])],
    )
}

#[test]
fn find_when_uses_action_range_to_end_of_line_with_comment() {
    let yaml = r"
on:
  push:
jobs:
  whack-a-mole:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3 # this is a comment
    if: inputs.kapow
";
    let result = find_jobs_using_actions(yaml);
    verify_result(
        yaml,
        &result,
        vec![(
            "whack-a-mole",
            vec!["actions/checkout@v3 # this is a comment"],
        )],
    )
}

#[test]
fn find_when_steps_preceeded_by_nested_mapping() {
    let yaml = r"
on:
  push:
jobs:
  whack-a-mole:
    runs-on: ubuntu-latest
    env:
      BOOM: crash
    steps:
      - uses: actions/checkout@v3
    if: inputs.kapow
";
    let result = find_jobs_using_actions(yaml);
    verify_result(
        yaml,
        &result,
        vec![("whack-a-mole", vec!["actions/checkout@v3"])],
    )
}

#[test]
fn find_when_steps_found_in_successive_jobs() {
    let yaml = r"
on:
  push:
jobs:
  whack-a-mole:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
  comic-book-diahrrea:
    runs-on: windows-latest
    steps:
      - uses: actions/checkout@v3
";
    let result = find_jobs_using_actions(yaml);
    verify_result(
        yaml,
        &result,
        vec![
            ("whack-a-mole", vec!["actions/checkout@v3"]),
            ("comic-book-diahrrea", vec!["actions/checkout@v3"]),
        ],
    )
}

#[test]
fn find_when_actions_configured_with_opts() {
    let yaml = r"
jobs:
  whack-a-mole:
    steps:
      - uses: actions/checkout@v3
        with:
          fetch-depth: 0
      - run: ls
";
    let result = find_jobs_using_actions(yaml);
    verify_result(
        yaml,
        &result,
        vec![("whack-a-mole", vec!["actions/checkout@v3"])],
    );
}

#[test]
fn find_does_not_infinite_loop_on_blank_lines() {
    let yaml = r"
jobs:
  whack-a-mole:
    steps:
      - uses: actions/checkout@v3
        with:
          fetch-depth: 0
      - run: ls

    comic-book-diahrrea:
      runs-on: windows-latest
      steps:
        - uses: actions/checkout@v3
";
    let result = find_jobs_using_actions(yaml);
    verify_result(
        yaml,
        &result,
        vec![
            ("whack-a-mole", vec!["actions/checkout@v3"]),
            ("comic-book-diahrrea", vec!["actions/checkout@v3"]),
        ],
    );
}

#[test]
fn find_does_not_infinite_loop_on_commented_lines() {
    let yaml = r"
jobs:
  peeking_and_looping:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
    # these comments
    # might cause
    # parse_steps to
    # infinite loop
    # on peeking
    # w/o iterating
";
    let result = find_jobs_using_actions(yaml);
    verify_result(
        yaml,
        &result,
        vec![(
            "peeking_and_looping",
            vec!["actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1"],
        )],
    )
}
