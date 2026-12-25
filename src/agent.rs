use crate::{model::Project, protocol::*};

impl Project {
    pub fn request(&self, active: usize, history: &[Message], provider: Provider) -> Request {
        Request {
            provider,
            active: self.files[active].path.clone(),
            history: history[history.len().saturating_sub(12)..].to_vec(),
            files: self
                .files
                .iter()
                .filter(|f| f.path.ends_with(".bl"))
                .map(|f| (f.path.clone(), f.text.clone()))
                .collect(),
            diagnostics: self.problems().into_iter().map(|(_, e)| e).collect(),
        }
    }

    /// Stage a complete proposal on a copy. An edit must identify exactly one
    /// occurrence in the evolving document, and can never introduce a path.
    pub fn stage(&self, edits: &[Edit]) -> Result<Project, String> {
        let mut next = self.clone();
        for e in edits {
            let file = next
                .files
                .iter_mut()
                .find(|f| f.path == e.path && f.path.ends_with(".bl"))
                .ok_or_else(|| format!("Unknown BL file {}", e.path))?;
            if e.find.is_empty()
                || file
                    .text
                    .find(&e.find)
                    .is_none_or(|i| Some(i) != file.text.rfind(&e.find))
            {
                return Err(format!(
                    "Ambiguous or missing text in {}. Ask for a revised change.",
                    file.path
                ));
            }
            file.text = file.text.replacen(&e.find, &e.replace, 1);
        }
        Ok(next)
    }
}

#[derive(Clone)]
pub struct Proposal {
    pub edits: Vec<Edit>,
    pub errors: Vec<String>,
    base: Project,
}
impl Proposal {
    pub fn new(base: Project, edits: Vec<Edit>) -> Result<Self, String> {
        let draft = base.stage(&edits)?;
        let errors = draft.problems().into_iter().map(|(_, e)| e).collect();
        Ok(Self {
            base,
            edits,
            errors,
        })
    }
    pub fn apply(&self, current: &Project) -> Result<Project, String> {
        if self.base.files != current.files {
            return Err("Workspace changed. Discard these edits and ask again.".into());
        }
        current.stage(&self.edits)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn edit(p: &Project, find: &str, replace: &str) -> Edit {
        Edit {
            path: p.files[0].path.clone(),
            find: find.into(),
            replace: replace.into(),
        }
    }
    #[test]
    fn proposal_can_update_multiple_files_in_one_step() {
        let mut p = Project::example();
        let process_at = p.index(0, 0).processes[0].span.start;
        let process = p.files[0].text.split_off(process_at);
        p.files.push(crate::model::File {
            path: "processes/main.bl".into(),
            text: format!("namespace orders;\nversion \"1.0\";\n{process}"),
        });
        let edits = p
            .files
            .iter()
            .filter(|f| f.text.contains("check_order"))
            .map(|f| Edit {
                path: f.path.clone(),
                find: f.text.clone(),
                replace: f.text.replace("check_order", "verify_order"),
            })
            .collect();
        let proposal = Proposal::new(p.clone(), edits).unwrap();
        assert!(proposal.errors.is_empty());
        let updated = proposal.apply(&p).unwrap();
        let graph = updated.index(updated.files.len() - 1, 0);
        assert_eq!(graph.edges[0].to, "verify_order");
        assert!(graph.node("verify_order").is_some());
        assert!(graph.node("check_order").is_none());
        assert_eq!(graph.layout().positions.len(), 6);
    }
    #[test]
    fn request_excludes_manifest_and_limits_conversation() {
        let p = Project::example();
        let history = vec![
            Message {
                user: true,
                text: "Explain the process".into()
            };
            24
        ];
        let req = p.request(0, &history, Provider::OpenAI);
        assert_eq!(req.history.len(), 12);
        assert_eq!(req.files.len(), 4);
        assert!(req.files.iter().all(|(path, _)| path.ends_with(".bl")));
    }
    #[test]
    fn edit_updates_graph_and_preserves_source() {
        let p = Project::example();
        let edits = vec![
            edit(&p, "1000", "500"),
            edit(
                &p,
                "flow check_order -> review_required;",
                "flow check_order -> manual_review;",
            ),
        ];
        let suggestion = Proposal::new(p.clone(), edits).unwrap();
        assert!(!suggestion.errors.is_empty());
        let new = suggestion.apply(&p).unwrap();
        assert_eq!(new.index(0, 0).edges[1].to, "manual_review");
        assert!(new.files[0].text.contains("amount > 500"));
        assert!(p.files[0].text.contains("amount > 1000"));
    }
    #[test]
    fn reject_invalid_or_stale_changes() {
        let mut p = Project::example();
        let first = edit(&p, "1000", "500");
        for bad in [
            edit(&p, "flow", "delete"),
            edit(&p, "missing", ""),
            Edit {
                path: "blkit.toml".into(),
                find: "crate".into(),
                replace: "".into(),
            },
        ] {
            assert!(p.stage(&[first.clone(), bad]).is_err());
        }
        let proposal = Proposal::new(p.clone(), vec![first]).unwrap();
        p.files[1].text.push('\n');
        assert!(proposal.apply(&p).is_err());
    }
}
