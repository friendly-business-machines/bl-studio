//! Native operations. No paths from the HTTP API may enter this service.
use crate::{User, git, invoke, jobs, protocol::*};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

// GUI launchers may omit Cargo and Homebrew from PATH. Only search absolute
// directories and never search the open project for an executable.
pub(super) fn tool(name: &str) -> Option<PathBuf> {
    let filename = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    let path = std::env::var_os("PATH").unwrap_or_default();
    let mut dirs = std::env::split_paths(&path)
        .filter(|d| d.is_absolute())
        .collect::<Vec<_>>();
    if let Some(home) = std::env::home_dir() {
        dirs.push(home.join(".cargo/bin"));
        dirs.push(home.join(".local/bin"));
    }
    if cfg!(target_os = "macos") {
        dirs.extend(["/opt/homebrew/bin".into(), "/usr/local/bin".into()]);
    }
    dirs.into_iter()
        .map(|d| d.join(&filename))
        .find(|p| p.is_file())
}

pub fn command(name: &str) -> Option<tokio::process::Command> {
    let mut cmd = tokio::process::Command::new(tool(name)?);
    #[cfg(windows)]
    cmd.creation_flags(0x08000000);
    cmd.kill_on_drop(true);
    Some(cmd)
}

#[derive(Default)]
pub struct Desktop {
    data: PathBuf,
    user: Arc<User>,
}

impl Desktop {
    pub fn new(data: PathBuf) -> Self {
        Self {
            data,
            user: Arc::default(),
        }
    }

    pub fn git(&self, req: GitRequest) -> Result<GitStatus, String> {
        let _guard = self.user.git.lock().map_err(|_| "Project unavailable")?;
        let path = match &req.action {
            GitAction::Open(name) => name,
            GitAction::Import { .. } => "",
            _ => req.workspace.as_str(),
        };
        if Path::new(path).is_absolute() {
            return git::Repo::local(path.to_owned())?.run(req.action);
        }
        // Managed examples and new projects live under XDG_DATA_HOME.
        let workspace = if matches!(req.action, GitAction::Open(_) | GitAction::Import { .. }) {
            String::new()
        } else {
            req.workspace
        };
        git::dispatch(
            &self.data,
            "local",
            GitRequest {
                workspace,
                action: req.action,
            },
        )
    }

    pub async fn jobs(&self, req: JobRequest) -> Result<JobList, String> {
        let data = self.data.clone();
        jobs::dispatch(
            jobs::Environment::Desktop,
            self.user.clone(),
            req,
            move |id| {
                if Path::new(&id).is_absolute() {
                    git::Repo::local(id)?.files()
                } else {
                    git::snapshot(&data, "local", id)
                }
            },
        )
        .await
        .map_err(|(_, msg)| msg)
    }

    pub async fn agent(&self, req: AgentRequest) -> Result<Reply, String> {
        let _guard = self
            .user
            .chat
            .try_lock()
            .map_err(|_| "Another chat request is running.")?;
        tokio::time::timeout(
            Duration::from_secs(150),
            invoke(
                req.request,
                None,
                command("codex").ok_or("Install Codex via Help → Desktop tools.")?,
            ),
        )
        .await
        .map_err(|_| "Agent timed out.")?
        .map_err(|(_, msg)| msg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn missing_tools_are_optional_and_git_is_resolved_absolutely() {
        assert!(command("bl-studio-uninstalled").is_none());
        assert!(tool("git").unwrap().is_absolute());
    }

    #[test]
    fn local_checkout_saves_unstaged_and_rejects_external_edits() {
        let tmp = tempfile::tempdir().unwrap();
        let service = Desktop::new(tmp.path().to_owned());
        let request = |workspace: &str, action| {
            service.git(GitRequest {
                workspace: workspace.into(),
                action,
            })
        };
        request("", GitAction::Open(String::new())).unwrap();
        let root = tmp
            .path()
            .join("local/projects/order-service")
            .canonicalize()
            .unwrap();
        let workspace = root.to_str().unwrap();
        let opened = request("", GitAction::Open(workspace.into())).unwrap();
        assert_eq!(opened.workspace, workspace);
        let (path, original) = opened.files[0].clone();
        let save = |old: String| {
            request(
                workspace,
                GitAction::Save {
                    path: path.clone(),
                    original: Some(old),
                    text: "updated".into(),
                },
            )
        };
        let status = save(original).unwrap();
        assert_eq!(status.changes[0].unstaged, 'M');
        assert_eq!(status.changes[0].staged, ' ');
        let file = root.join(path.clone());
        assert_eq!(fs::read_to_string(&file).unwrap(), "updated");
        fs::write(&file, "external").unwrap();
        assert!(save("updated".into()).is_err());
        assert_eq!(fs::read_to_string(file).unwrap(), "external");
    }
}
