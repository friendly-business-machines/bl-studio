//! Deterministic preview of peer processes. No generated code, external tasks,
//! timers or persistence. Replaying with more answers resumes at a human step.
use crate::{model::Project, revision::Revision};
use rust_decimal::Decimal;
use std::collections::BTreeMap;

pub type Answers = BTreeMap<String, BTreeMap<String, String>>;
#[derive(Debug)]
pub struct Field {
    pub key: String,
    pub ty: String,
    pub choices: Vec<String>,
}
#[derive(Debug)]
pub struct Request {
    pub node: String,
    pub prompt: String,
    pub fields: Vec<Field>,
}
#[derive(Debug)]
pub struct Step {
    pub node: String,
    pub inputs: Vec<(String, String)>,
    pub outputs: Vec<(String, String)>,
    pub notes: Vec<String>,
}
#[derive(Debug, Default)]
pub struct Trace {
    pub steps: Vec<Step>,
    pub request: Option<Request>,
    pub outcome: String,
}

type Env = BTreeMap<String, Value>;
#[derive(Clone, Debug, PartialEq)]
enum Value {
    Number(Decimal),
    Bool(bool),
    Text(String),
    Record(Env),
    Variant(String),
}

impl Value {
    fn boolean(&self) -> Result<bool, String> {
        if let Self::Bool(b) = self {
            Ok(*b)
        } else {
            Err("Expected a Bool".into())
        }
    }
    fn show(&self) -> String {
        match self {
            Self::Number(n) => n.normalize().to_string(),
            Self::Bool(b) => b.to_string(),
            Self::Text(t) | Self::Variant(t) => t.clone(),
            Self::Record(fields) => fields
                .iter()
                .map(|(k, v)| format!("{k} = {}", v.show()))
                .collect::<Vec<_>>()
                .join(", "),
        }
    }
    fn binary(self, op: &str, b: Self) -> Result<Self, String> {
        use Value::*;
        match op {
            "=" | "==" => return Ok(Bool(self == b)),
            "!=" => return Ok(Bool(self != b)),
            "and" => return Ok(Bool(self.boolean()? && b.boolean()?)),
            "or" => return Ok(Bool(self.boolean()? || b.boolean()?)),
            _ => {}
        }
        let order = match (self, b) {
            (Number(a), Number(b)) => a.cmp(&b),
            (Text(a), Text(b)) => a.cmp(&b),
            _ => return Err(format!("Unsupported operands for {op} in simulation")),
        };
        Ok(Bool(match op {
            ">" => order.is_gt(),
            "<" => order.is_lt(),
            ">=" => order.is_ge(),
            "<=" => order.is_le(),
            _ => return Err(format!("Unsupported operator {op} in simulation")),
        }))
    }
}

fn display(env: &Env) -> Vec<(String, String)> {
    env.iter().map(|(k, v)| (k.clone(), v.show())).collect()
}

// Both pinned compilers expose the same AST through distinct Rust types.
mod current {
    use blkit_current as kit;
    include!("simulation/engine.rs");
}
mod previous {
    use blkit_transpiler as kit;
    include!("simulation/engine.rs");
}

pub fn preview(
    project: &Project,
    file: usize,
    process: &str,
    answers: &Answers,
) -> Result<Trace, String> {
    if file >= project.files.len() {
        return Err("Select a process file".into());
    }
    match project.revision()? {
        Revision::Current => current::run(project, file, process, answers),
        Revision::Previous => previous::run(project, file, process, answers),
    }
}
#[cfg(test)]
#[path = "simulation/tests.rs"]
mod tests;
