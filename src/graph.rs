use crate::model::*;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Default, Debug)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

pub struct Layout {
    pub positions: HashMap<String, Point>,
    pub width: f64,
    pub height: f64,
}

impl Index {
    pub fn layout(&self) -> Layout {
        let mut names = Vec::new();
        for e in &self.edges {
            for id in [&e.from, &e.to] {
                if !names.contains(&id) {
                    names.push(id);
                }
            }
        }
        if names.is_empty() {
            // Incomplete source may contain duplicate declarations.
            for b in &self.nodes {
                if !names.contains(&&b.name) {
                    names.push(&b.name);
                }
            }
        }
        let mut ranks = HashMap::new();
        let mut done = HashSet::new();
        // Longest path from the start. For cycles, break a tie in flow order.
        while done.len() < names.len() {
            let mut progress = false;
            for &name in &names {
                if done.contains(name) {
                    continue;
                }
                let mut incoming = self.edges.iter().filter(|e| e.to == *name);
                if incoming.all(|e| done.contains(&e.from)) {
                    let rank = self
                        .edges
                        .iter()
                        .filter(|e| e.to == *name)
                        .map(|e| ranks[&e.from] + 1)
                        .max()
                        .unwrap_or(0);
                    ranks.insert(name, rank);
                    done.insert(name);
                    progress = true;
                }
            }
            if !progress {
                let name = *names.iter().find(|n| !done.contains(**n)).unwrap();
                ranks.insert(name, ranks.values().max().map_or(0, |r| r + 1));
                done.insert(name);
            }
        }
        let mut columns = vec![vec![]; 1 + ranks.values().max().copied().unwrap_or(0)];
        for name in names {
            columns[ranks[name]].push(name);
        }
        let mut positions = HashMap::new();
        let mut x = 0.;
        let mut height: f64 = 0.;
        for col in &columns {
            let width = col
                .iter()
                .map(|name| match self.node(name).map(|b| b.kind.as_str()) {
                    Some(kind) if kind.ends_with("_event") => 50,
                    Some(kind) if kind.ends_with("_split") || kind.ends_with("_join") => 60,
                    _ => 144,
                })
                .max()
                .unwrap_or(0) as f64;
            let spread = 172. * (col.len() as f64 - 1.);
            height = height.max(spread);
            x += width / 2.;
            for (i, &name) in col.iter().enumerate() {
                positions.insert(
                    name.clone(),
                    Point {
                        x,
                        y: 172. * i as f64 - spread / 2.,
                    },
                );
            }
            x += width / 2. + 76.;
        }
        Layout {
            positions,
            width: x - 76.,
            height: height + 110.,
        }
    }
    pub fn node(&self, name: &str) -> Option<&Block> {
        self.nodes.iter().find(|b| b.name == name)
    }
}

pub fn insert_node(text: &mut String, process: &Block, edge: &Edge, kind: &str, id: &str) {
    // Insert on an existing flow. Preserve its routing condition and all data bindings.
    let body = match kind {
        "input_request" => "\n  prompt \"Continue?\";\n  output confirmed: Bool;\n",
        "pause_for" => " duration \"1s\"; ",
        "xor_split" => "",
        _ => {
            "\n  input value: Number;\n  output result: Number = compute;\n  literal_expression compute { output result: Number; expression value; }\n"
        }
    };
    text.insert_str(edge.span.end, &format!("\n  flow {id} -> {};", edge.to));
    text.replace_range(edge.target.clone(), id);
    text.insert_str(process.span.start, &format!("{kind} {id} {{{body}}}\n\n"));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layout_handles_incomplete_and_cyclic_graphs() {
        let mut project = Project::example();
        project.files[0].text = "start_event entry {} start_event entry {}".into();
        assert_eq!(project.index(0, 0).layout().positions.len(), 1);
        project.files[0]
            .text
            .push_str("process test { flow entry -> work; flow work -> entry; }");
        let layout = project.index(0, 0).layout();
        assert!(layout.positions["entry"].x < layout.positions["work"].x);
    }

    #[test]
    fn insertion_preserves_route() {
        let mut p = Project::example();
        let idx = p.index(0, 0);
        let layout = idx.layout();
        assert!(layout.positions["manual_review"].y < layout.positions["auto_approve"].y);
        insert_node(
            &mut p.files[0].text,
            &idx.processes[0],
            &idx.edges[2],
            "input_request",
            "confirm",
        );
        assert!(p.files[0].text.contains("-> confirm when check_order"));
        assert_eq!(p.problems(), vec![]);
    }
    #[test]
    fn multi_file() {
        let mut p = Project::example();
        let idx = p.index(0, 0);
        let t = p.files[0].text.split_off(idx.processes[0].span.start);
        p.files.push(File {
            path: "main.bl".into(),
            text: format!("namespace orders;\nversion \"1.0\";\n{t}"),
        });
        let b = p.index(5, 0).node("check_order").unwrap().clone();
        p.rename(&b, "verify").unwrap();
        assert_eq!(p.problems(), vec![]);
        assert_eq!(p.index(5, 0).layout().positions.len(), 6);
    }
}
