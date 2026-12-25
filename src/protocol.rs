//! Wire format shared by the WebAssembly editor and its loopback companion.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq)]
pub enum Provider {
    #[default]
    OpenAI,
    Ollama,
    LMStudio,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Message {
    pub user: bool,
    pub text: String,
}
#[derive(Serialize, Deserialize)]
pub struct AgentRequest {
    pub workspace: String,
    #[serde(flatten)]
    pub request: Request,
}

#[derive(Serialize, Deserialize)]
pub struct Request {
    pub provider: Provider,
    pub active: String,
    pub files: Vec<(String, String)>,
    pub history: Vec<Message>,
    pub diagnostics: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Edit {
    pub path: String,
    pub find: String,
    pub replace: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reply {
    pub message: String,
    pub edits: Vec<Edit>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum GitAction {
    Open(String),
    Import {
        name: String,
        files: Vec<(String, String)>,
    },
    Status,
    Save {
        path: String,
        original: Option<String>,
        text: String,
    },
    Diff {
        path: String,
        staged: bool,
    },
    Stage {
        path: String,
        unstage: bool,
    },
    Commit {
        message: String,
        index: String,
    },
}

#[derive(Serialize, Deserialize)]
pub struct GitRequest {
    pub workspace: String,
    pub action: GitAction,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Change {
    pub path: String,
    pub staged: char,
    pub unstaged: char,
}

#[derive(Default, Debug, Serialize, Deserialize)]
pub struct GitStatus {
    pub workspace: String,
    pub name: String,
    pub projects: Vec<String>,
    pub branch: String,
    pub index: String,
    pub changes: Vec<Change>,
    pub files: Vec<(String, String)>,
    pub diff: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum JobKind {
    Tests,
    Transpile,
    Compile,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Phase {
    Queued,
    Running,
    Passed,
    Failed,
    Cancelled,
}

impl Phase {
    pub fn active(self) -> bool {
        matches!(self, Self::Queued | Self::Running)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Job {
    pub id: u64,
    pub kind: JobKind,
    pub phase: Phase,
    pub log: String,
    pub artifact: bool,
    pub elapsed_ms: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum JobAction {
    List,
    Start(JobKind),
    Cancel(u64),
    Clear,
    Download(u64),
}

#[derive(Serialize, Deserialize)]
pub struct JobRequest {
    pub workspace: String,
    pub action: JobAction,
}

#[derive(Default, Serialize, Deserialize)]
pub struct JobList {
    pub jobs: Vec<Job>,
    pub files: Vec<(String, String)>,
    pub compiler: bool,
}
