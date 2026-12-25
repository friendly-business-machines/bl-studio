use crate::revision::Revision;
// Each account has one FIFO worker. Only saved sources are copied into its scratch directory.
use crate::{Bridge, Failure, failed, git, protocol::*};
use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode},
};
use std::{
    collections::VecDeque,
    fs,
    path::Path,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tokio::{process::Command, sync::oneshot};

type Files = Vec<(String, String)>;
#[derive(Default)]
pub struct Queue {
    next: u64,
    busy: bool,
    entries: VecDeque<Entry>,
}
struct Entry {
    job: Job,
    workspace: String,
    started: Option<Instant>,
    source: Files,
    output: Files,
    cancel: Option<oneshot::Sender<()>>,
}

#[derive(Clone, Copy)]
pub(super) enum Environment {
    Desktop,
    Server,
}

impl Environment {
    fn compiler(self) -> Option<Command> {
        match self {
            Self::Server => runner().map(Command::new),
            Self::Desktop => {
                let rustc = crate::local::tool("rustc")?;
                let mut cmd = crate::local::command("cargo")?;
                cmd.args(["build", "--lib", "--quiet"]).env("RUSTC", rustc);
                Some(cmd)
            }
        }
    }
}

fn runner() -> Option<std::path::PathBuf> {
    std::env::var_os("BL_STUDIO_BUILD_RUNNER")
        .map(std::path::PathBuf::from)
        .filter(|p| p.is_absolute() && p.is_file())
}

impl Queue {
    fn enqueue(
        &mut self,
        workspace: String,
        kind: JobKind,
        source: Files,
    ) -> Result<bool, Failure> {
        if self.entries.iter().filter(|e| e.job.phase.active()).count() >= 8 {
            return Err((
                StatusCode::TOO_MANY_REQUESTS,
                "Queue full. Wait or cancel a job.".into(),
            ));
        }
        if self.entries.len() >= 30
            && let Some(pos) = self.entries.iter().position(|e| !e.job.phase.active())
        {
            self.entries.remove(pos);
        }
        self.next += 1;
        let job = Job {
            id: self.next,
            kind,
            phase: Phase::Queued,
            log: format!("Snapshot of {} saved files", source.len()),
            artifact: false,
            elapsed_ms: 0,
        };
        self.entries.push_back(Entry {
            job,
            workspace,
            source,
            output: vec![],
            cancel: None,
            started: None,
        });
        Ok(!std::mem::replace(&mut self.busy, true))
    }

    fn view(&mut self, workspace: &str, action: JobAction) -> Result<JobList, Failure> {
        let mut result = JobList::default();
        match action {
            JobAction::Clear => self
                .entries
                .retain(|e| e.workspace != workspace || e.job.phase.active()),
            JobAction::Cancel(id) | JobAction::Download(id) => {
                let entry = self
                    .entries
                    .iter_mut()
                    .find(|e| e.workspace == workspace && e.job.id == id)
                    .ok_or_else(|| failed("Job no longer available."))?;
                if matches!(action, JobAction::Download(_)) {
                    result.files = entry.output.clone();
                } else if entry.job.phase.active() {
                    if let Some(stop) = entry.cancel.take() {
                        let _ = stop.send(());
                    }
                    entry.source.clear();
                    entry.job.phase = Phase::Cancelled;
                    entry.job.log.push_str("\nCancelled by user.");
                }
            }
            _ => {}
        }
        result.jobs = self
            .entries
            .iter()
            .rev()
            .filter(|e| e.workspace == workspace)
            .map(|e| {
                let mut job = e.job.clone();
                if job.phase == Phase::Running
                    && let Some(t) = e.started
                {
                    job.elapsed_ms = t.elapsed().as_millis() as u64;
                }
                job
            })
            .collect();
        Ok(result)
    }
}

pub async fn handle(
    State(bridge): State<Bridge>,
    headers: HeaderMap,
    Json(req): Json<JobRequest>,
) -> Result<Json<JobList>, Failure> {
    let (user, state) = bridge.session(&headers)?;
    if !req.workspace.starts_with(&format!("{user}/")) {
        return Err((StatusCode::CONFLICT, "Reload your workspace.".into()));
    }
    dispatch(Environment::Server, state, req, move |id| {
        git::snapshot(&bridge.data, &user, id)
    })
    .await
    .map(Json)
}

pub(super) async fn dispatch(
    env: Environment,
    state: Arc<crate::User>,
    req: JobRequest,
    snapshot: impl FnOnce(String) -> Result<Files, String> + Send + 'static,
) -> Result<JobList, Failure> {
    let workspace = req.workspace;
    let jobs = state.jobs.clone();
    if let JobAction::Start(kind) = req.action {
        if kind == JobKind::Compile && env.compiler().is_none() {
            return Err(failed("Build runner is not configured."));
        }
        let id = workspace.clone();
        let files = tokio::task::spawn_blocking(move || {
            let _lock = state
                .git
                .lock()
                .map_err(|_| failed("Workspace unavailable."))?;
            snapshot(id).map_err(|e| failed(&e))
        })
        .await
        .map_err(|_| failed("Cannot snapshot project."))??;
        if jobs
            .lock()
            .unwrap()
            .enqueue(workspace.clone(), kind, files)?
        {
            tokio::spawn(drain(env, jobs.clone()));
        }
    }
    let mut view = jobs.lock().unwrap().view(&workspace, req.action)?;
    view.compiler = env.compiler().is_some();
    Ok(view)
}

async fn drain(env: Environment, jobs: Arc<Mutex<Queue>>) {
    loop {
        let (id, kind, source, mut cancelled) = {
            let mut q = jobs.lock().unwrap();
            let Some(entry) = q.entries.iter_mut().find(|e| e.job.phase == Phase::Queued) else {
                q.busy = false;
                return;
            };
            let (stop, rx) = oneshot::channel();
            entry.cancel = Some(stop);
            entry.started = Some(Instant::now());
            entry.job.phase = Phase::Running;
            entry.job.log.push_str("\nRunning BLKit…");
            (
                entry.job.id,
                entry.job.kind,
                std::mem::take(&mut entry.source),
                rx,
            )
        };
        let outcome = tokio::select! {
            _=&mut cancelled=>continue,
            result=tokio::time::timeout(Duration::from_secs(300),run(env,source,kind))=>result.unwrap_or_else(|_|Err("Job timed out after 5 minutes.".into())),
        };
        let mut q = jobs.lock().unwrap();
        if let Some(entry) = q
            .entries
            .iter_mut()
            .find(|e| e.job.id == id && e.job.phase == Phase::Running)
        {
            entry.job.elapsed_ms = entry.started.unwrap().elapsed().as_millis() as u64;
            entry.cancel = None;
            let log = match outcome {
                Ok((log, files)) => {
                    entry.job.phase = Phase::Passed;
                    entry.job.artifact = !files.is_empty();
                    entry.output = files;
                    log
                }
                Err(e) => {
                    entry.job.phase = Phase::Failed;
                    e
                }
            };
            entry.job.log.push('\n');
            entry.job.log.extend(log.chars().take(12000));
        }
    }
}

async fn run(env: Environment, source: Files, kind: JobKind) -> Result<(String, Files), String> {
    let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
    for (path, text) in source {
        let file = dir.path().join(path);
        fs::create_dir_all(file.parent().unwrap()).map_err(|e| e.to_string())?;
        fs::write(file, text).map_err(|e| e.to_string())?;
    }
    let mut worker = Command::new(std::env::current_exe().map_err(|e| e.to_string())?);
    worker
        .current_dir(dir.path())
        .arg("--bl-worker")
        .env_clear();
    #[cfg(windows)]
    worker.creation_flags(0x08000000);
    let mut log = execute(worker).await?;
    let root = dir.path().join(".blkit");
    if kind == JobKind::Compile {
        log.push_str(&compile(env, &root).await?);
        log.push_str("\nPASS   Compiled library");
    }
    let mut output = vec![];
    if kind == JobKind::Transpile {
        collect(&root, &root.join("src"), &mut output)?;
        // Remove machine-specific source paths from the downloaded package.
        output.push(("Cargo.toml".into(), portable_manifest(&root)?));
    }
    Ok((log, output))
}

async fn compile(env: Environment, root: &Path) -> Result<String, String> {
    let mut build = env.compiler().ok_or("Missing build runner")?;
    if matches!(env, Environment::Desktop) {
        fs::write(root.join("Cargo.toml"), portable_manifest(root)?).map_err(|e| e.to_string())?;
        build.env("CARGO_TARGET_DIR", root.join("target"));
    }
    build.current_dir(root);
    execute(build).await
}

async fn execute(mut cmd: Command) -> Result<String, String> {
    let out = cmd
        .kill_on_drop(true)
        .output()
        .await
        .map_err(|e| e.to_string())?;
    let log = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    if out.status.success() {
        Ok(log)
    } else {
        Err(format!("{}\n{log}", out.status))
    }
}

fn portable_manifest(root: &Path) -> Result<String, String> {
    let mut toml = fs::read_to_string(root.join("Cargo.toml")).map_err(|e| e.to_string())?;
    let rev = Revision::resolve(
        &fs::read_to_string(root.parent().unwrap().join("blkit.toml"))
            .map_err(|e| e.to_string())?,
    )?;
    let source = format!(
        r#"git = "https://github.com/friendly-business-machines/blkit.git", rev = "{}""#,
        rev.sha()
    );
    if let Some(i) = toml.find("path = ")
        && let Some(end) = toml[i..].find(", default-features")
    {
        toml.replace_range(i..i + end, &source);
    } else {
        toml = toml.replacen("blkit-core = { ", &format!("blkit-core = {{ {source}, "), 1);
    }
    Ok(toml)
}

fn collect(root: &Path, dir: &Path, files: &mut Files) -> Result<(), String> {
    for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.is_dir() {
            collect(root, &path, files)?;
        } else if path.extension().is_some_and(|e| e == "rs") {
            files.push((
                path.strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/"),
                fs::read_to_string(path).map_err(|e| e.to_string())?,
            ));
        }
    }
    Ok(())
}

// This fixed worker is also the project smoke suite. Never execute uploaded Rust,
// external extensions, project scripts or user-supplied command lines.
pub fn worker(dir: &Path) -> Result<(), String> {
    let manifest = fs::read_to_string(dir.join("blkit.toml"))
        .map_err(|_| "Add blkit.toml before running jobs.")?;
    let revision = Revision::resolve(&manifest)?;
    println!("BLKit experiment-01 · {}", revision.short());
    macro_rules! check {
        ($kit:ident) => {{
            let project = $kit::project::Project::load(dir)?;
            if !project.dependencies.is_empty() {
                return Err("External BLKit extensions are not supported by this worker.".into());
            }
            println!("PASS   Manifest and source discovery");
            let programs = project.programs()?;
            println!(
                "PASS   Parsed and validated {} namespace groups",
                programs.len()
            );
            project.transpile()?;
        }};
    }
    match revision {
        Revision::Current => check!(blkit_current),
        Revision::Previous => check!(blkit_transpiler),
    }
    println!("PASS   Transpiled to Rust");
    let mut files = vec![];
    let root = dir.join(".blkit");
    collect(&root, &root.join("src"), &mut files)?;
    if files.is_empty() {
        return Err("No generated Rust files.".into());
    }
    for (path, text) in &files {
        syn::parse_file(text).map_err(|e| format!("Generated syntax in {path}: {e}"))?;
    }
    println!("PASS   Rust syntax in {} generated files", files.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn queue_is_bounded_cancellable_and_scoped_to_project() {
        let mut q = Queue::default();
        let key = "alex/orders";
        assert!(q.enqueue(key.into(), JobKind::Tests, vec![]).unwrap());
        for _ in 0..7 {
            assert!(!q.enqueue(key.into(), JobKind::Compile, vec![]).unwrap());
        }
        assert!(q.enqueue(key.into(), JobKind::Tests, vec![]).is_err());
        assert!(q.view("alex/other", JobAction::Cancel(1)).is_err());
        let view = q.view(key, JobAction::Cancel(1)).unwrap();
        assert_eq!(view.jobs.last().unwrap().phase, Phase::Cancelled);
        assert_eq!(q.view(key, JobAction::Clear).unwrap().jobs.len(), 7);
        let (stop, mut rx) = oneshot::channel();
        q.entries[0].job.phase = Phase::Running;
        q.entries[0].cancel = Some(stop);
        q.view(key, JobAction::Cancel(2)).unwrap();
        assert!(rx.try_recv().is_ok());
    }

    #[test]
    fn server_never_autodetects_cargo() {
        assert_eq!(Environment::Server.compiler().is_some(), runner().is_some());
        assert!(Environment::Desktop.compiler().is_some());
    }

    #[test]
    fn generated_packages_match_both_pins() {
        check_packages(false);
    }

    #[test]
    #[ignore = "downloads and builds the pinned BLKit dependencies using Cargo"]
    fn compile_both_desktop_snapshots() {
        check_packages(true);
    }

    fn check_packages(build: bool) {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let s = git::dispatch(
            root,
            "a",
            GitRequest {
                workspace: String::new(),
                action: GitAction::Open("".into()),
            },
        )
        .unwrap();
        let dir = tempfile::tempdir().unwrap();
        for (path, text) in s.files {
            let file = dir.path().join(path);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
        }
        let path = dir.path().join("blkit.toml");
        let original = fs::read_to_string(&path).unwrap();
        for revision in Revision::SUPPORTED {
            fs::write(&path, revision.pin(&original)).unwrap();
            worker(dir.path()).unwrap();
            let manifest = portable_manifest(&dir.path().join(".blkit")).unwrap();
            assert!(manifest.contains(revision.sha()) && !manifest.contains("path = "));
            assert!(manifest.parse::<toml_edit::DocumentMut>().is_ok());
            if build {
                let root = dir.path().join(".blkit");
                tokio::runtime::Runtime::new()
                    .unwrap()
                    .block_on(compile(Environment::Desktop, &root))
                    .unwrap();
                assert!(root.join("target/debug").is_dir());
            }
        }
        fs::write(&path, original.replace("0.1.0", "9.9.9")).unwrap();
        assert!(
            worker(dir.path())
                .unwrap_err()
                .contains("Unsupported BLKit")
        );
    }
}
