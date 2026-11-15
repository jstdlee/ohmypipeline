//! `ompp --pipeline` without a window. The worker writes the CSV.

use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;

use graph::{Document, Job, JobOp, RunMode, TABLE_WINDOW, ancestors, sinks};

use crate::worker;

pub struct CliRequest {
    pub pipeline: PathBuf,
    pub inputs: Vec<String>,
    /// `--set name=value` texts for the document's variables.
    pub overrides: std::collections::BTreeMap<String, String>,
    pub output: Option<PathBuf>,
    pub node: Option<String>,
    pub full: bool,
}

pub fn run_pipeline(request: CliRequest) -> i32 {
    let doc = match Document::load(&request.pipeline) {
        Ok(doc) => doc,
        Err(err) => {
            eprintln!("{err}");
            return 2;
        }
    };
    let graph = doc.graph();
    if let Err(message) = graph::apply_overrides(&graph.variables, &request.overrides) {
        eprintln!("{message}");
        return 2;
    };
    let sources: Vec<_> = graph
        .nodes
        .iter()
        .filter(|node| {
            matches!(
                node.feature.as_str(),
                "read_csv" | "read_excel" | "read_sql"
            )
        })
        .map(|node| node.id.clone())
        .collect();
    let mut inputs = std::collections::BTreeMap::new();
    if let Err(message) = apply_inputs(&sources, &request.inputs, &mut inputs) {
        eprintln!("{message}");
        return 2;
    }
    let node = match request.node.clone().or_else(|| {
        let sinks = sinks(graph);
        if sinks.len() == 1 {
            Some(sinks[0].clone())
        } else {
            None
        }
    }) {
        Some(node) => node,
        None => {
            let sinks = sinks(graph);
            eprintln!("choose a node with --node. sinks: {}", sinks.join(", "));
            return 3;
        }
    };
    if graph.node(&node).is_none() {
        eprintln!("unknown node {node}");
        return 3;
    }
    if ancestors(graph, &node).is_err() {
        eprintln!("{node}");
        eprintln!("cycle");
        return 3;
    }
    let mode = if request.full {
        RunMode::Full
    } else {
        RunMode::Preview
    };
    let output = request.output.clone().unwrap_or_else(|| {
        std::env::temp_dir().join(format!("ompp-{}-{}.csv", std::process::id(), node))
    });
    let job = Job {
        generation: 1,
        mode,
        graph: graph.clone(),
        node: node.clone(),
        base_dir: request
            .pipeline
            .parent()
            .map(|path| path.display().to_string()),
        inputs,
        op: JobOp::Export,
        output: Some(output.display().to_string()),
        window: Some(if request.full { TABLE_WINDOW } else { 10_000 }),
        stats: false,
        nodes: Vec::new(),
        // The worker parses these again per the declared kind.
        overrides: request.overrides.clone(),
    };
    match worker::run_job(&job) {
        Ok(reply) => {
            if let Some(error) = reply.error {
                eprintln!("{}", error.node);
                eprintln!("{}", error.message);
                return 3;
            }
            let writer = graph.node(&node).is_some_and(|record| {
                matches!(
                    record.feature.as_str(),
                    "to_csv" | "to_excel" | "to_json" | "to_parquet" | "to_sql"
                )
            });
            if writer && reply.written.is_none() {
                // A preview caps the readers, so the writer leaves its file
                // alone. Say so on stderr; stdout stays the table.
                eprintln!("preview: {node} did not write its file. Add --full to write it.");
            }
            if request.output.is_none() {
                match fs::read(&output) {
                    Ok(bytes) => {
                        let _ = io::stdout().write_all(&bytes);
                        let _ = fs::remove_file(&output);
                    }
                    Err(err) => {
                        eprintln!("{node}");
                        eprintln!("{err}");
                        return 3;
                    }
                }
            }
            0
        }
        Err(err) => {
            eprintln!("{node}");
            eprintln!("{err}");
            3
        }
    }
}

fn absolute_input(path: &str) -> String {
    let path = PathBuf::from(path);
    if path.is_absolute() {
        path.display().to_string()
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(path)
            .display()
            .to_string()
    }
}

fn apply_inputs(
    sources: &[String],
    inputs: &[String],
    overrides: &mut std::collections::BTreeMap<String, String>,
) -> Result<(), String> {
    if inputs.is_empty() {
        return Ok(());
    }
    let bare: Vec<_> = inputs
        .iter()
        .filter(|item| !item.contains('='))
        .cloned()
        .collect();
    let named: Vec<_> = inputs
        .iter()
        .filter(|item| item.contains('='))
        .cloned()
        .collect();
    if sources.len() <= 1 {
        if bare.len() > 1 || !named.is_empty() {
            return Err("one source takes a single --input path".into());
        }
        if let Some(path) = bare.first() {
            if let Some(id) = sources.first() {
                overrides.insert(id.clone(), absolute_input(path));
            } else {
                return Err("the pipeline has no source to replace".into());
            }
        }
        return Ok(());
    }
    if !bare.is_empty() {
        return Err(format!(
            "this pipeline has more than one source. name them: {}",
            sources
                .iter()
                .map(|id| format!("--input {id}=path"))
                .collect::<Vec<_>>()
                .join(" ")
        ));
    }
    for item in named {
        let Some((id, path)) = item.split_once('=') else {
            continue;
        };
        if !sources.iter().any(|source| source == id) {
            return Err(format!("unknown source {id}"));
        }
        overrides.insert(id.to_string(), absolute_input(path));
    }
    Ok(())
}

pub fn usage() -> &'static str {
    "\
ompp run file.pp [--set key=value]... [--input id=path]... [--node id] [--output path] [--full]
ompp [--pipeline file.pp] [--input path] [--input id=path] [--output path] [--node id] [--full]
ompp gui
ompp file.pp
ompp --version
ompp --demo empty|graph|preview|link-snap|link-reject|inspector|chart|dark|light"
}

pub fn run_usage() -> &'static str {
    "\
ompp run file.pp [--set key=value]... [--input id=path]... [--node id] [--output path] [--full]

--set name=value  a value for a pipeline variable, parsed per its declared kind
--input id=path   replaces the path of a source node
--node id         the node to export; default is the single sink
--output path     where the CSV goes; without it the CSV goes to stdout
--full            no 10,000-row preview cap"
}

pub fn version_line() -> String {
    format!("ompp {} {}", env!("CARGO_PKG_VERSION"), env!("OMPP_TARGET"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use graph::VarKind;
    use graph::Variable;
    use serde_json::json;

    fn declared() -> Vec<Variable> {
        vec![
            Variable {
                name: "rows".into(),
                kind: VarKind::Int,
                value: json!(3),
            },
            Variable {
                name: "data".into(),
                kind: VarKind::Path,
                value: json!("orders.csv"),
            },
        ]
    }

    #[test]
    fn override_validation_names_the_problem() {
        let mut good = std::collections::BTreeMap::new();
        good.insert("rows".to_string(), "2".to_string());
        assert!(graph::apply_overrides(&declared(), &good).is_ok());
        let mut unknown = std::collections::BTreeMap::new();
        unknown.insert("nope".to_string(), "2".to_string());
        let message = graph::apply_overrides(&declared(), &unknown).unwrap_err();
        assert!(message.contains("unknown variable nope"), "{message}");
        let mut bad = std::collections::BTreeMap::new();
        bad.insert("rows".to_string(), "two".to_string());
        let message = graph::apply_overrides(&declared(), &bad).unwrap_err();
        assert!(message.contains("rows"), "{message}");
    }

    #[test]
    fn the_example_variables_file_validates() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/vars.pp");
        let doc = Document::load(&path).expect("vars.pp loads");
        let variables = &doc.graph().variables;
        assert_eq!(variables.len(), 2);
        let mut good = std::collections::BTreeMap::new();
        good.insert("rows".to_string(), "2".to_string());
        good.insert("data".to_string(), "orders.csv".to_string());
        assert!(graph::apply_overrides(variables, &good).is_ok());
        let mut bad = std::collections::BTreeMap::new();
        bad.insert("rows".to_string(), "many".to_string());
        assert!(graph::apply_overrides(variables, &bad).is_err());
    }
}
