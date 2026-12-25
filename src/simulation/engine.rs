use super::*;
use kit::{
    Program, Type,
    decision::{DecisionKind, DecisionModel},
    expr::Expr,
    graph::{PeerKind, SourceGraph},
};

fn program(project: &Project, file: usize) -> Result<Program, String> {
    let read = |i: usize| {
        kit::parse(&project.files[i].text).map_err(|e| format!("{}  {e}", project.files[i].path))
    };
    let mut p = read(file)?;
    for i in project.related(file) {
        if i == file {
            continue;
        }
        let mut other = read(i)?;
        p.records.append(&mut other.records);
        p.enums.append(&mut other.enums);
        p.tasks.append(&mut other.tasks);
        p.processes.append(&mut other.processes);
        p.decisions.append(&mut other.decisions);
        p.peer_nodes.append(&mut other.peer_nodes);
        p.external_tasks.append(&mut other.external_tasks);
    }
    kit::validate(&p)?;
    Ok(p)
}

fn fields(
    p: &Program,
    ports: &[(String, Type)],
    prefix: &str,
    out: &mut Vec<Field>,
) -> Result<(), String> {
    if prefix.matches('.').count() > 12 || out.len() > 128 {
        return Err("Input record is too large for the simulator".into());
    }
    for (port, t) in ports {
        let key = format!("{prefix}{port}");
        let ty = t.to_string();
        if let Some(record) = p.records.iter().find(|r| r.name == ty) {
            fields(p, &record.fields, &format!("{key}."), out)?;
            continue;
        }
        let choices = match ty.as_str() {
            "Bool" => vec!["false".into(), "true".into()],
            "Number" | "String" => vec![],
            _ => p
                .enums
                .iter()
                .find(|e| e.name == ty)
                .map(|e| e.variants.clone())
                .ok_or_else(|| format!("Simulation does not support {ty} inputs yet."))?,
        };
        out.push(Field { key, ty, choices });
    }
    Ok(())
}

fn collect(request: &Request, raw: &BTreeMap<String, String>) -> Result<Env, String> {
    let mut result = Env::new();
    for field in &request.fields {
        let key = &field.key;
        let s = raw.get(key).ok_or_else(|| format!("Provide {key}"))?;
        let v = match field.ty.as_str() {
            "Number" => Value::Number(
                Decimal::from_str_exact(s.trim())
                    .map_err(|_| format!("Enter a valid number for {key}."))?,
            ),
            "Bool" => Value::Bool(
                s.parse()
                    .map_err(|_| format!("Choose true or false for {key}."))?,
            ),
            "String" => Value::Text(s.clone()),
            ty if field.choices.contains(s) => Value::Variant(format!("{ty}.{s}")),
            _ => return Err(format!("Invalid choice for {key}")),
        };
        let mut record = &mut result;
        let mut path = key.split('.').peekable();
        while let Some(name) = path.next() {
            if path.peek().is_none() {
                record.insert(name.into(), v);
                break;
            }
            let Value::Record(inner) = record
                .entry(name.to_owned())
                .or_insert_with(|| Value::Record(Env::new()))
            else {
                return Err("Conflicting input fields".into());
            };
            record = inner;
        }
    }
    Ok(result)
}

fn eval(e: &Expr, env: &Env, p: &Program) -> Result<Value, String> {
    use Expr::*;
    match e {
        Number(n) => Decimal::from_str_exact(n)
            .map(Value::Number)
            .map_err(|_| format!("Invalid number {n}")),
        Bool(b) => Ok(Value::Bool(*b)),
        String(s) => Ok(Value::Text(s.clone())),
        Name(k) => env
            .get(k)
            .cloned()
            .ok_or_else(|| format!("Value unavailable for {k}")),
        Field(base, k) => {
            if let Name(t) = base.as_ref()
                && p.enums
                    .iter()
                    .any(|e| e.name == *t && e.variants.contains(k))
            {
                return Ok(Value::Variant(format!("{t}.{k}")));
            }
            if let Value::Record(map) = eval(base, env, p)?
                && let Some(v) = map.get(k)
            {
                return Ok(v.clone());
            }
            Err(format!("Missing field {k}"))
        }
        Not(a) => Ok(Value::Bool(!eval(a, env, p)?.boolean()?)),
        Binary(a, op, b) => {
            let left = eval(a, env, p)?;
            if (op == "and" && left == Value::Bool(false))
                || (op == "or" && left == Value::Bool(true))
            {
                return Ok(left);
            }
            let right = eval(b, env, p)?;
            if let (Value::Number(a), Value::Number(b)) = (&left, &right)
                && matches!(op.as_str(), "+" | "-" | "*" | "/" | "%" | "**")
            {
                return kit::number_ops::arithmetic(op, *a, *b).map(Value::Number);
            }
            left.binary(op, right)
        }
        _ => Err("This expression is not supported in simulation yet.".into()),
    }
}

fn describe(expr: &Expr) -> String {
    match expr {
        Expr::Number(n) | Expr::Name(n) => n.clone(),
        Expr::Bool(b) => b.to_string(),
        Expr::String(s) => format!("{s:?}"),
        Expr::Field(base, k) => format!("{}.{}", describe(base), k),
        Expr::Not(arg) => format!("not {}", describe(arg)),
        Expr::Binary(a, op, b) => format!("({} {op} {})", describe(a), describe(b)),
        _ => "…".into(),
    }
}

fn decision(
    p: &Program,
    model: &DecisionModel,
    inputs: &Env,
    notes: &mut Vec<String>,
) -> Result<Env, String> {
    let mut env = inputs.clone();
    let mut remaining: Vec<_> = model.nodes.iter().collect();
    while !remaining.is_empty() {
        let i = remaining
            .iter()
            .position(|node| {
                model
                    .links
                    .iter()
                    .all(|(from, to)| to != &node.name || env.contains_key(from))
            })
            .ok_or("Unresolved decision dependencies")?;
        let node = remaining.remove(i);
        let v = match &node.kind {
            DecisionKind::Literal(e) => {
                notes.push(describe(e));
                eval(e, &env, p)?
            }
            DecisionKind::Context { entries, result } => {
                let mut local = env.clone();
                for (key, _, e) in entries {
                    local.insert(key.clone(), eval(e, &local, p)?);
                }
                eval(result, &local, p)?
            }
            DecisionKind::Table(t) => {
                if !matches!(t.policy.as_str(), "FIRST" | "UNIQUE")
                    || t.outputs.len() != 1
                    || t.aggregation.is_some()
                {
                    return Err("Simulation supports single-output FIRST and UNIQUE tables.".into());
                }
                let mut local = env.clone();
                for (key, _, e) in &t.inputs {
                    local.insert(key.clone(), eval(e, &env, p)?);
                }
                let mut matched = None;
                for (i, (test, result)) in t.rules.iter().enumerate() {
                    if eval(test, &local, p)?.boolean()? {
                        if matched.is_some() {
                            return Err("Multiple matching UNIQUE rules".into());
                        }
                        matched = Some(result);
                        notes.push(format!(
                            "{} matched rule {}  {}",
                            node.name,
                            i + 1,
                            describe(test)
                        ));
                        if t.policy == "FIRST" {
                            break;
                        }
                    }
                }
                if matched.is_none() {
                    notes.push(format!("{} used the default", node.name));
                }
                let e = matched
                    .or(t.default.as_ref())
                    .and_then(|v| v.first())
                    .ok_or("No matching decision rule or default")?;
                eval(e, &local, p)?
            }
        };
        notes.push(format!("{} = {}", node.name, v.show()));
        env.insert(node.name.clone(), v);
    }
    model
        .outputs
        .iter()
        .map(|(port, _, source)| {
            Ok((
                port.clone(),
                env.get(source)
                    .ok_or_else(|| format!("Missing decision output {source}"))?
                    .clone(),
            ))
        })
        .collect()
}

fn next<'a>(
    p: &Program,
    g: &'a SourceGraph,
    at: &str,
    env: &Env,
    notes: &mut Vec<String>,
) -> Result<&'a str, String> {
    let mut fallback = None;
    let mut choices = vec![];
    for (_, dest) in g.flows.iter().filter(|(from, _)| from == at) {
        if let Some(route) = g
            .routes
            .iter()
            .find(|r| r.source == at && r.target == *dest)
        {
            if route.fallback {
                fallback = Some(dest);
                continue;
            }
            if route.outcome.is_some() {
                return Err("Subprocess outcomes are not simulated.".into());
            }
            if let Some(guard) = &route.condition {
                let take = eval(guard, env, p)?.boolean()?;
                notes.push(format!("Route to {dest} evaluated to {take}"));
                if !take {
                    continue;
                }
            }
        }
        choices.push(dest);
    }
    if choices.len() > 1 {
        return Err(format!("Multiple active routes at {at} are not supported."));
    }
    if choices.is_empty()
        && let Some(dest) = fallback
    {
        notes.push(format!("Took the fallback to {dest}"));
        return Ok(dest);
    }
    choices
        .first()
        .map(|s| s.as_str())
        .ok_or_else(|| format!("No route from {at}"))
}

pub(super) fn run(
    project: &Project,
    file: usize,
    process: &str,
    answers: &Answers,
) -> Result<Trace, String> {
    let p = program(project, file)?;
    let g = p
        .processes
        .iter()
        .find(|pr| pr.name == process)
        .and_then(|pr| pr.source_graph.as_ref())
        .ok_or("Choose a process with flow statements.")?;
    if !g.repetitions.is_empty() || !g.multi_instances.is_empty() {
        return Err("Loops and multi-instance tasks are not supported in simulation yet.".into());
    }
    let mut starts = p.peer_nodes.iter().filter(|n| {
        matches!(n.kind, PeerKind::Start { .. }) && g.flows.iter().any(|(a, _)| a == &n.name)
    });
    let mut at = starts
        .next()
        .ok_or("No start event in this process.")?
        .name
        .as_str();
    if starts.next().is_some() {
        return Err("Simulation requires a single start event.".into());
    }
    let mut trace = Trace::default();
    let mut env = Env::new();
    while trace.steps.len() < 256 {
        if env.contains_key(at) {
            return Err(format!("Simulation cannot repeat {at}."));
        }
        let mut inputs = Env::new();
        for b in g.bindings.iter().filter(|b| b.target == at) {
            if let Some(Value::Record(ports)) = env.get(&b.source) {
                let value = ports
                    .get(&b.output)
                    .ok_or_else(|| format!("Missing output {}.{}", b.source, b.output))?;
                if inputs.insert(b.input.clone(), value.clone()).is_some() {
                    return Err(format!("Ambiguous input {at}.{}", b.input));
                }
            }
        }
        let mut step = Step {
            node: at.into(),
            inputs: display(&inputs),
            outputs: vec![],
            notes: vec![],
        };
        let mut outputs = Env::new();
        if let Some(peer) = p.peer_nodes.iter().find(|n| n.name == at) {
            match &peer.kind {
                PeerKind::Start { outputs: ports }
                | PeerKind::InputRequest { outputs: ports, .. } => {
                    let prompt = match &peer.kind {
                        PeerKind::InputRequest { prompt, .. } => prompt.clone(),
                        _ => String::new(),
                    };
                    let mut request = Request {
                        node: at.into(),
                        prompt,
                        fields: vec![],
                    };
                    fields(&p, ports, "", &mut request.fields)?;
                    if let Some(raw) = answers.get(at) {
                        outputs = collect(&request, raw)?;
                        if !request.prompt.is_empty() {
                            step.notes.push(request.prompt);
                        }
                    } else {
                        if !trace.steps.is_empty() {
                            trace.steps.push(step);
                        }
                        trace.request = Some(request);
                        return Ok(trace);
                    }
                }
                PeerKind::End { inputs: ports } => {
                    if ports.iter().any(|(key, _)| !inputs.contains_key(key)) {
                        return Err(format!("Incomplete bindings at {at}"));
                    }
                    trace.outcome = "Completed".into();
                }
                PeerKind::Terminal { kind } => trace.outcome = kind.to_string(),
                PeerKind::PauseFor(d) => step.notes.push(format!("Skipped a {d:?} wait")),
                PeerKind::Split { kind: "xor" } => {}
                _ => return Err(format!("Simulation does not support the node {at} yet.")),
            }
        } else if let Some(model) = p.decisions.iter().find(|d| d.name == at) {
            outputs =
                decision(&p, model, &inputs, &mut step.notes).map_err(|e| format!("{at} — {e}"))?;
        } else {
            return Err(format!("Task {at} cannot run in this preview."));
        }
        step.outputs = display(&outputs);
        env.insert(at.into(), Value::Record(outputs));
        if !trace.outcome.is_empty() {
            trace.steps.push(step);
            return Ok(trace);
        }
        at = next(&p, g, at, &env, &mut step.notes)?;
        trace.steps.push(step);
    }
    Err("Simulation stopped at the 256 step limit.".into())
}
