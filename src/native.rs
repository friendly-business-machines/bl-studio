//! The Linux frontend uses the Flatpak runtime's Zenity dialogs and a local
//! service. Keep blocking Git and async worker operations off the GPUI thread.
use crate::protocol::*;
use bl_studio_server::local::Desktop;
use std::{env, path::PathBuf, process::Command, sync::LazyLock};
use tokio::runtime::Runtime;

static RUNTIME: LazyLock<Runtime> = LazyLock::new(|| Runtime::new().expect("Desktop workers"));
static SERVICE: LazyLock<Desktop> = LazyLock::new(|| {
    let base = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| PathBuf::from(env::var_os("HOME").expect("HOME")).join(".local/share"));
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

fn dialog(args: &[&str]) -> Option<String> {
    let result = Command::new("zenity")
        .arg("--title=BL Studio")
        .args(args)
        .output()
        .ok()?;
    if !result.status.success() {
        return None;
    }
    Some(
        String::from_utf8(result.stdout)
            .ok()?
            .trim_end_matches('\n')
            .to_owned(),
    )
}

pub fn prompt(message: &str, default: &str) -> Option<String> {
    dialog(&["--entry", "--text", message, "--entry-text", default])
}

pub fn confirm(message: &str) -> bool {
    dialog(&["--question", "--no-markup", "--text", message]).is_some()
}

pub fn pick(folder: bool) -> Option<PathBuf> {
    let path = if folder {
        dialog(&[
            "--file-selection",
            "--directory",
            "--title=Open a trusted Git repository",
        ])?
    } else {
        dialog(&["--file-selection", "--file-filter=*.bl blkit.toml"])?
    };
    std::fs::canonicalize(path).ok()
}

pub fn download(name: &str, data: &[u8]) -> bool {
    let Some(path) = dialog(&["--file-selection", "--save", "--filename", name]) else {
        return false;
    };
    if std::path::Path::new(&path).exists() && !confirm("Replace this existing file?") {
        return false;
    }
    std::fs::write(path, data).is_ok()
}
