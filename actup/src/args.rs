use std::{env::args, path::PathBuf};

pub struct ParsedArgs {
    pub dry_run: bool,
    pub exact_from_refs: bool,
    pub print_help: bool,
    pub workflows: WorkflowTarget,
}

pub enum WorkflowTarget {
    Directory,
    Files(Vec<PathBuf>),
}

impl ParsedArgs {
    pub fn init() -> Result<Self, String> {
        let mut dry_run = false;
        let mut exact_from_refs = false;
        let mut print_help = false;
        let mut workflows: Option<Vec<PathBuf>> = None;
        let mut args = args().skip(1);
        while let Some(arg) = args.next() {
            match arg.as_ref() {
                "--exact-from-refs" => exact_from_refs = true,
                "--dry-run" => dry_run = true,
                "--help" | "-h" => print_help = true,
                "-f" => match args.next() {
                    None => return Err("`-f` path is missing".into()),
                    Some(p) => workflows.get_or_insert_default().push(p.into()),
                },
                "--color=always" => {}
                arg => return Err(format!("`{arg}` is not a supported CLI arg")),
            }
        }
        Ok(Self {
            dry_run,
            exact_from_refs,
            print_help,
            workflows: {
                if let Some(files) = workflows {
                    WorkflowTarget::Files(files)
                } else {
                    WorkflowTarget::Directory
                }
            },
        })
    }
}
