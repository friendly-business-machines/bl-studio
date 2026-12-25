//! Persistent, server-managed Git repositories, one directory per user and project.
use crate::protocol::*;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
};

pub struct Repo {
    root: PathBuf,
    workspace: String,
}

type Result<T> = std::result::Result<T, String>;
fn io_error(e: std::io::Error) -> String {
    e.to_string()
}

pub fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 100
        && !id.starts_with('.')
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.@".contains(&b))
}

fn demo() -> Vec<(String, String)> {
    macro_rules! source {
        ($name:literal) => {
            (
                $name.to_string(),
                include_str!(concat!("../../examples/", $name)).to_string(),
            )
        };
    }
    vec![
        source!("processes/order_approval.bl"),
        source!("processes/approval.bl"),
        source!("decisions/pricing.bl"),
        source!("decisions/approve.bl"),
        source!("blkit.toml"),
    ]
}

// The authenticated identity is supplied by the server, never by the request body.
pub fn dispatch(data: &Path, user: &str, req: GitRequest) -> Result<GitStatus> {
    if !valid_id(user) {
        return Err("Invalid user ID.".into());
    }
    if !req.workspace.is_empty() && !req.workspace.starts_with(&format!("{user}/")) {
        return Err("Account changed. Reload your workspace.".into());
    }
    let home = data.join(user);
    let projects = home.join("projects");
    if home.is_symlink() || projects.is_symlink() {
        return Err("Invalid project directory.".into());
    }
    fs::create_dir_all(&projects).map_err(io_error)?;
    let current = home.join("current");
    let (name, init, action) = match req.action {
        GitAction::Open(name) if name.is_empty() => {
            let name = fs::read_to_string(&current).unwrap_or_else(|_| "order-service".into());
            let init = if name == "order-service" && !projects.join(&name).exists() {
                Some(demo())
            } else {
                None
            };
            (name, init, GitAction::Open(String::new()))
        }
        GitAction::Open(name) => (name, None, GitAction::Open(String::new())),
        GitAction::Import { name, files } => (name, Some(files), GitAction::Open(String::new())),
        action => {
            let name = req
                .workspace
                .strip_prefix(&format!("{user}/"))
                .ok_or("Workspace changed. Reload the page.")?;
            (name.to_owned(), None, action)
        }
    };
    if !valid_id(&name) {
        return Err(
            "Use letters, numbers, dots, hyphens or underscores for the project name.".into(),
        );
    }
    let root = projects.join(&name);
    let workspace = format!("{user}/{name}");
    if let Some(files) = init {
        if root.exists() {
            return Err("This project already exists. Use a different name.".into());
        }
        if files.is_empty() {
            return Err("Empty project.".into());
        }
        // Publish a complete initial checkout only after all paths and the initial commit succeed.
        let dir = tempfile::tempdir_in(&projects).map_err(io_error)?;
        let new = Repo {
            root: dir.path().into(),
            workspace: workspace.clone(),
        };
        new.git(&["init", "-q", "-b", "main"])?;
        for (path, text) in files {
            new.save(&path, None, text)?;
        }
        new.git(&["add", "--all"])?;
        new.git(&["commit", "-qm", "Import BL project"])?;
        fs::rename(dir.path(), &root).map_err(io_error)?;
    }
    if root.is_symlink() || root.join(".git").is_symlink() || !root.join(".git").is_dir() {
        return Err("Project not found.".into());
    }
    let repo = Repo { root, workspace };
    let opening = matches!(action, GitAction::Open(_));
    let mut status = repo.run(action)?;
    status.projects = fs::read_dir(projects)
        .map_err(io_error)?
        .flatten()
        .filter(|e| !e.path().is_symlink() && e.path().join(".git").is_dir())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| valid_id(n))
        .collect();
    status.projects.sort();
    if opening {
        fs::write(current, &name).map_err(io_error)?;
    }
    Ok(status)
}

pub fn snapshot(data: &Path, user: &str, workspace: String) -> Result<Vec<(String, String)>> {
    let name = workspace
        .strip_prefix(&format!("{user}/"))
        .filter(|s| valid_id(s))
        .ok_or("Unknown project")?;
    let root = data.join(user).join("projects").join(name);
    if root.is_symlink() || !root.join(".git").is_dir() {
        return Err("Missing project.".into());
    }
    Repo { root, workspace }.files()
}

impl Repo {
    // Called only by the desktop service after an explicit folder selection.
    pub(super) fn local(workspace: String) -> Result<Self> {
        let root = PathBuf::from(&workspace);
        if !root.is_absolute()
            || root.canonicalize().map_err(io_error)? != root
            || !root.join(".git").exists()
        {
            return Err("Choose the root of a trusted Git repository.".into());
        }
        Ok(Self { root, workspace })
    }

    fn git(&self, args: &[&str]) -> Result<String> {
        let mut command = Command::new("git");
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000);
        }
        command
            .current_dir(&self.root)
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .env("GIT_TERMINAL_PROMPT", "0")
            .arg("--literal-pathspecs");
        // Only direct desktop checkouts use the user's Git identity and configuration.
        if !Path::new(&self.workspace).is_absolute() {
            let user = self.workspace.split_once('/').unwrap().0;
            let null = if cfg!(windows) { "NUL" } else { "/dev/null" };
            command
                .env("GIT_CONFIG_GLOBAL", null)
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .args([
                    "-c",
                    &format!("core.hooksPath={null}"),
                    "-c",
                    &format!("user.name={user}"),
                    "-c",
                    &format!("user.email={user}@bl-studio.invalid"),
                ]);
        }
        let output = command.args(args).output().map_err(io_error)?;
        if !output.status.success()
            && !(args.contains(&"--no-index") && output.status.code() == Some(1))
        {
            return Err(String::from_utf8_lossy(&output.stderr)
                .trim()
                .chars()
                .take(500)
                .collect());
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }

    fn changes(&self) -> Result<Vec<Change>> {
        let status = self.git(&["status", "--porcelain=v1", "--no-renames", "-z", "-uall"])?;
        status
            .split_terminator('\0')
            .map(|entry| {
                let path = entry.get(3..).ok_or("Unexpected Git status")?.to_owned();
                let xy = entry.as_bytes();
                Ok(Change {
                    path,
                    staged: if xy[0] == b'?' { ' ' } else { xy[0] as char },
                    unstaged: xy[1] as char,
                })
            })
            .collect()
    }

    // Do not follow a symlink in any component while loading or saving sources.
    fn source_path(&self, path: &str) -> Result<PathBuf> {
        if !(path.ends_with(".bl") || path == "blkit.toml") || path.contains(['\\', ':', '\0']) {
            return Err("Expected a BL project file.".into());
        }
        let mut full = self.root.clone();
        for segment in path.split('/') {
            if segment.is_empty() || segment.starts_with('.') || segment == "target" {
                return Err("Invalid project path.".into());
            }
            full.push(segment);
            if full.is_symlink() {
                return Err("Refusing a symbolic link.".into());
            }
        }
        Ok(full)
    }

    pub(super) fn files(&self) -> Result<Vec<(String, String)>> {
        let paths = self.git(&[
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ])?;
        let mut files = vec![];
        for path in paths.split_terminator('\0') {
            if let Ok(full) = self.source_path(path)
                && full.is_file()
            {
                files.push((path.to_owned(), fs::read_to_string(full).map_err(io_error)?));
            }
        }
        files.sort_by_key(|(path, _)| {
            (
                !path.starts_with("processes/"),
                !path.ends_with(".bl"),
                path.clone(),
            )
        });
        files.dedup();
        if files.is_empty() {
            return Err("This repository has no .bl files or blkit.toml.".into());
        }
        Ok(files)
    }

    fn save(&self, path: &str, original: Option<String>, text: String) -> Result<()> {
        let full = self.source_path(path)?;
        let old = match fs::read_to_string(&full) {
            Ok(text) => Some(text),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(io_error(e)),
        };
        if old != original {
            return Err(format!(
                "{path} changed on disk. Export your edits and reopen the workspace."
            ));
        }
        let parent = full.parent().unwrap();
        fs::create_dir_all(parent).map_err(io_error)?;
        let mut temp = tempfile::NamedTempFile::new_in(parent).map_err(io_error)?;
        temp.write_all(text.as_bytes()).map_err(io_error)?;
        if old.is_some() {
            temp.as_file()
                .set_permissions(fs::metadata(&full).map_err(io_error)?.permissions())
                .map_err(io_error)?;
            temp.persist(full).map_err(|e| e.to_string())?;
        } else {
            temp.persist_noclobber(full).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    pub(super) fn run(&self, action: GitAction) -> Result<GitStatus> {
        use GitAction::*;
        let mut status = GitStatus {
            workspace: self.workspace.clone(),
            name: self
                .root
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned(),
            ..Default::default()
        };
        let preview = matches!(action, Diff { .. });
        match action {
            Open(_) | Import { .. } => status.files = self.files()?,
            Status => {}
            Save {
                path,
                original,
                text,
            } => self.save(&path, original, text)?,
            Stage { path, unstage }
            | Diff {
                path,
                staged: unstage,
            } => {
                let changes = self.changes()?;
                let change = changes
                    .iter()
                    .find(|c| c.path == path)
                    .ok_or("File status changed. Refresh Source Control.")?;
                if preview {
                    let args = if unstage {
                        vec![
                            "diff",
                            "--cached",
                            "--no-ext-diff",
                            "--no-textconv",
                            "--",
                            &path,
                        ]
                    } else if change.unstaged == '?' {
                        if self.root.join(&path).is_symlink() {
                            return Err("Cannot preview symbolic link.".into());
                        }
                        vec![
                            "diff",
                            "--no-index",
                            "--no-ext-diff",
                            "--no-textconv",
                            "--",
                            // Git’s --no-index sentinel is the same on Windows.
                            "/dev/null",
                            &path,
                        ]
                    } else {
                        vec!["diff", "--no-ext-diff", "--no-textconv", "--", &path]
                    };
                    let diff = self.git(&args)?;
                    status.diff = Some(diff.lines().take(1000).collect::<Vec<_>>().join("\n"));
                } else if unstage {
                    self.git(&["reset", "-q", "--", &path])?;
                } else {
                    self.git(&["add", "--", &path])?;
                }
            }
            Commit { message, index } => {
                if message.trim().is_empty() {
                    return Err("Enter a commit message.".into());
                }
                if self.git(&["write-tree"])?.trim() != index {
                    return Err("The index changed. Refresh and review staged files.".into());
                }
                self.git(&["commit", "-m", message.trim()])?;
            }
        }
        status.branch = self
            .git(&["symbolic-ref", "--short", "HEAD"])
            .or_else(|_| self.git(&["rev-parse", "--short", "HEAD"]))?
            .trim()
            .into();
        status.changes = self.changes()?;
        if status.changes.iter().any(|c| c.staged != ' ') {
            status.index = self.git(&["write-tree"]).unwrap_or_default().trim().into();
        }
        Ok(status)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use GitAction::*;

    fn run(data: &Path, user: &str, workspace: &str, action: GitAction) -> Result<GitStatus> {
        dispatch(
            data,
            user,
            GitRequest {
                workspace: workspace.into(),
                action,
            },
        )
    }

    #[test]
    fn accounts_have_distinct_projects_files_indexes_and_history() {
        let dir = tempfile::tempdir().unwrap();
        let create = |user: &str| {
            run(
                dir.path(),
                user,
                "",
                Import {
                    name: "orders".into(),
                    files: vec![("test.bl".into(), format!("{user}\n"))],
                },
            )
            .unwrap()
        };
        let a = create("alex");
        let b = create("sam");
        assert_ne!(a.workspace, b.workspace);
        let alex = |action| run(dir.path(), "alex", &a.workspace, action);
        let sam = |action| run(dir.path(), "sam", &b.workspace, action);
        let path = "test.bl".to_string();
        let save = Save {
            path: path.clone(),
            original: Some("alex\n".into()),
            text: "edited\n".into(),
        };
        assert!(run(dir.path(), "sam", &a.workspace, save.clone()).is_err());
        assert_eq!(alex(save.clone()).unwrap().changes[0].unstaged, 'M');
        assert!(alex(save).is_err());
        let diff = alex(Diff {
            path: path.clone(),
            staged: false,
        })
        .unwrap()
        .diff
        .unwrap();
        assert!(diff.contains("-alex") && diff.contains("+edited"));
        let stage = Stage {
            path: path.clone(),
            unstage: false,
        };
        let staged = alex(stage.clone()).unwrap();
        assert_eq!(staged.changes[0].staged, 'M');
        assert!(sam(Status).unwrap().changes.is_empty());
        let commit = Commit {
            message: "New content".into(),
            index: staged.index,
        };
        alex(Stage {
            path,
            unstage: true,
        })
        .unwrap();
        assert!(alex(commit.clone()).is_err());
        alex(stage).unwrap();
        assert!(alex(commit).unwrap().changes.is_empty());
        assert_eq!(alex(Open(String::new())).unwrap().files[0].1, "edited\n");
        assert_eq!(sam(Open(String::new())).unwrap().files[0].1, "sam\n");
        assert!(
            alex(Import {
                name: "orders".into(),
                files: demo()
            })
            .is_err()
        );
        alex(Import {
            name: "only-alex".into(),
            files: demo(),
        })
        .unwrap();
        assert!(sam(Open("only-alex".into())).is_err());
        assert_eq!(sam(Status).unwrap().projects, ["orders"]);
    }

    #[test]
    fn initial_checkout_is_persistent_and_import_is_scoped() {
        let dir = tempfile::tempdir().unwrap();
        let run = |action| run(dir.path(), "u", "u/order-service", action);
        let demo = run(Open(String::new())).unwrap();
        assert_eq!(demo.branch, "main");
        assert!(demo.changes.is_empty());
        assert_eq!(demo.files.len(), 5);
        let path = "nested/new.bl".to_string();
        run(Save {
            path: path.clone(),
            original: None,
            text: "new".into(),
        })
        .unwrap();
        assert!(
            run(Diff {
                path,
                staged: false
            })
            .unwrap()
            .diff
            .unwrap()
            .contains("+new")
        );
        assert_eq!(run(Open(String::new())).unwrap().files.len(), 6);
        assert!(
            run(Import {
                name: "extra".into(),
                files: vec![("../invalid.bl".into(), "".into())]
            })
            .is_err()
        );
        assert_eq!(run(Status).unwrap().projects, ["order-service"]);
    }
}
