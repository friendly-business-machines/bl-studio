//! Native operations. No paths from the HTTP API may enter this service.
use crate::{User, git, invoke, jobs, protocol::*};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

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
        jobs::dispatch(self.user.clone(), req, move |id| {
            if Path::new(&id).is_absolute() {
                git::Repo::local(id)?.files()
            } else {
                git::snapshot(&data, "local", id)
            }
        })
        .await
        .map_err(|(_, msg)| msg)
    }

    pub async fn agent(&self, req: AgentRequest) -> Result<Reply, String> {
        let _guard = self
            .user
            .chat
            .try_lock()
            .map_err(|_| "Another chat request is running.")?;
        tokio::time::timeout(Duration::from_secs(150), invoke(req.request, None))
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
