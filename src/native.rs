//! Desktop dialogs and in-process services. Keep Git and worker tasks off the UI thread.
use crate::protocol::*;
use bl_studio_server::local::Desktop;
use std::{path::PathBuf, sync::LazyLock};
use tokio::runtime::Runtime;

static RUNTIME: LazyLock<Runtime> = LazyLock::new(|| Runtime::new().expect("Desktop workers"));
static SERVICE: LazyLock<Desktop> = LazyLock::new(|| {
    let base = dirs::data_local_dir().expect("Cannot find your application data folder");
    Desktop::new(base.join("bl-studio"))
});

pub async fn git(req: GitRequest) -> Result<GitStatus, String> {
    RUNTIME
        .spawn_blocking(move || SERVICE.git(req))
        .await
        .map_err(|e| e.to_string())?
}

pub async fn jobs(req: JobRequest) -> Result<JobList, String> {
    RUNTIME
        .spawn(SERVICE.jobs(req))
        .await
        .map_err(|e| e.to_string())?
}

pub async fn agent(req: AgentRequest) -> Result<Reply, String> {
    RUNTIME
        .spawn(SERVICE.agent(req))
        .await
        .map_err(|e| e.to_string())?
}

pub async fn delay(ms: u64) {
    let _ = RUNTIME
        .spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(ms)).await;
        })
        .await;
}

pub fn confirm(message: &str) -> bool {
    rfd::MessageDialog::new()
        .set_title("BL Studio")
        .set_description(message)
        .set_buttons(rfd::MessageButtons::YesNo)
        .show()
        == rfd::MessageDialogResult::Yes
}

pub fn pick(folder: bool) -> Option<PathBuf> {
    let dialog = rfd::FileDialog::new();
    let path = if folder {
        dialog
            .set_title("Open a trusted Git repository")
            .pick_folder()?
    } else {
        dialog
            .add_filter("BLKit files", &["bl", "toml"])
            .pick_file()?
    };
    path.canonicalize().ok()
}

pub fn download(name: &str, data: &[u8]) -> bool {
    let Some(path) = rfd::FileDialog::new()
        .set_file_name(name)
        .add_filter("ZIP archive", &["zip"])
        .save_file()
    else {
        return false;
    };
    if path.exists() && !confirm("Replace this existing file?") {
        return false;
    }
    std::fs::write(path, data).is_ok()
}

#[derive(Default)]
pub struct Tools {
    pub versions: Vec<String>,
    pub login: bool,
    pub busy: bool,
    pub notice: &'static str,
}

async fn probe(name: &str, args: &[&str], seconds: u64) -> Option<std::process::Output> {
    let mut command = bl_studio_server::local::command(name)?;
    command.current_dir(std::env::temp_dir()).args(args);
    if args != ["--version"] {
        // Login output can contain account details. Only inspect the exit status.
        command
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
    }
    tokio::time::timeout(std::time::Duration::from_secs(seconds), command.output())
        .await
        .ok()?
        .ok()
        .filter(|o| o.status.success())
}

pub async fn tools(login: bool) -> Tools {
    RUNTIME
        .spawn(detect_tools(login))
        .await
        .unwrap_or_else(|_| Tools {
            notice: "Could not check tools. Try refreshing.",
            ..Default::default()
        })
}

async fn detect_tools(login: bool) -> Tools {
    let mut tools = Tools::default();
    if login {
        probe("codex", &["login"], 180).await;
    }
    for name in ["git", "codex", "cargo", "rustc"] {
        let output = probe(name, &["--version"], 6).await;
        let Some(output) = output else {
            tools.versions.push(format!("{name} · Unavailable"));
            continue;
        };
        let version = String::from_utf8_lossy(&output.stdout);
        tools.versions.push(
            version
                .lines()
                .next()
                .unwrap_or(name)
                .chars()
                .take(80)
                .collect(),
        );
        if name == "codex" {
            tools.login = probe("codex", &["login", "status"], 6).await.is_none();
            let state = if tools.login {
                "Sign-in required"
            } else {
                "Signed in"
            };
            tools.versions.push(format!("Codex · {state}"));
        }
    }
    tools.notice = if std::path::Path::new("/app/bin/bl-studio-install-codex").is_file() {
        "Optional tools for Flatpak\n\nflatpak run --command=bl-studio-install-codex io.github.friendly_business_machines.BlStudio\n\nflatpak install --user flathub org.freedesktop.Sdk.Extension.rust-stable//25.08\n\nRestart Studio after installing Rust."
    } else {
        "Install Git for your projects. For chat, install the Codex CLI. For compilation, install Rust using rustup and your system’s build tools. Restart Studio after changing PATH."
    };
    tools
}

pub fn allow_job(action: &JobAction, ask: impl FnOnce(&str) -> bool) -> bool {
    !matches!(action, JobAction::Start(JobKind::Compile))
        || ask(
            "Compile this saved project with Cargo? Rust may download dependencies and run build scripts on your device. Continue only if you trust this project.",
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compile_needs_consent_each_time_but_other_jobs_do_not() {
        let compile = JobAction::Start(JobKind::Compile);
        assert!(allow_job(&compile, |_| true));
        assert!(!allow_job(&compile, |_| false));
        for action in [
            JobAction::Start(JobKind::Tests),
            JobAction::Start(JobKind::Transpile),
            JobAction::List,
            JobAction::Cancel(1),
        ] {
            assert!(allow_job(&action, |_| panic!("unexpected consent prompt")));
        }
    }
}
