use anyhow::{Result, anyhow};
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};

fn key(node: &Value) -> &str {
    node["stableKey"].as_str().unwrap()
}
fn path(node: &Value) -> &str {
    node["path"].as_str().unwrap_or_default()
}

// Derive the visible hierarchy from production files. This also prunes folders
// containing only tests. Measurement inputs below deliberately remain unfiltered.
fn visible_paths(nodes: &[Value]) -> HashSet<&str> {
    let tests = Regex::new(concat!(
        r"(?:^|/)(?:tests?|specs?|__tests__|integrationTests?|androidTest|testFixtures)/|",
        r"\.(?:test|spec)\.[^./]+$|(?:^|/)test_[^/]+\.py$|_test\.(?:py|go|exs|rb|rs|dart)$|",
        r"_spec\.rb$|[^/](?:Tests?|TestCase|Spec)\.(?:java|kt|kts|scala|groovy|cs)$"
    ))
    .unwrap();
    let mut paths = HashSet::new();
    for file in nodes.iter().filter(|n| n["level"] == "file") {
        if !tests.is_match(path(file)) {
            add_path(&mut paths, path(file));
        }
    }
    paths
}

fn add_path<'a>(paths: &mut HashSet<&'a str>, mut current: &'a str) {
    while paths.insert(current) {
        let Some((parent, _)) = current.rsplit_once('/') else { break };
        current = parent;
    }
}

fn visible(node: &Value) -> bool {
    node["kind"] == "directory" || node["level"] == "file" || node["level"] == "callable"
}

// Types and language namespaces do not get cards. Attribute their edges to
// the closest visible owner, never to an external or hidden node.
fn owners<'a>(nodes: &'a [Value], ids: &HashMap<&str, usize>, paths: &HashSet<&str>) -> HashMap<&'a str, usize> {
    let parents: HashMap<_, _> = nodes.iter().map(|n| (key(n), n["parentStableKey"].as_str())).collect();
    let owner = |node: &'a Value| {
        let mut current = key(node);
        for _ in 0..nodes.len() {
            if let Some(id) = ids.get(current) {
                return Some((key(node), *id));
            }
            current = parents.get(current).copied().flatten()?;
        }
        None
    };
    nodes.iter().filter(|n| paths.contains(path(n)) && n["level"] != "external").filter_map(owner).collect()
}

fn links(edges: &[Value], owners: &HashMap<&str, usize>) -> Vec<Value> {
    let mut counts = BTreeMap::new();
    for edge in edges.iter().filter(|e| e["type"] != "CONTAINS") {
        let endpoint = |field: &str| owners.get(edge[field].as_str()?).copied();
        let (Some(from), Some(to)) = (endpoint("sourceStableKey"), endpoint("targetStableKey")) else { continue };
        if from != to {
            *counts.entry((from, to, edge["type"].as_str().unwrap())).or_insert(0usize) += 1;
        }
    }
    counts.into_iter().map(|((from, to, kind), count)| json!([from, to, kind, count])).collect()
}

pub(super) fn build(graph: &Value) -> Result<Value> {
    let nodes = graph["nodes"].as_array().ok_or_else(|| anyhow!("Missing graph nodes"))?;
    let edges = graph["edges"].as_array().ok_or_else(|| anyhow!("Missing graph edges"))?;
    let paths = visible_paths(nodes);
    let shown: Vec<_> = nodes.iter().filter(|n| visible(n) && paths.contains(path(n))).collect();
    let ids = shown.iter().enumerate().map(|(i, n)| (key(n), i)).collect();
    let owners = owners(nodes, &ids, &paths);
    let by_path: HashMap<_, _> =
        shown.iter().enumerate().filter(|(_, n)| n["level"] != "callable").map(|(i, n)| (path(n), i)).collect();
    let measures = crate::metrics::report::measurements(nodes, edges)?;
    let metrics: HashMap<_, _> = measures.iter().map(|n| (key(n), &n["metrics"])).collect();
    let cards: Vec<_> = shown
        .iter()
        .map(|n| {
            let parent = if n["level"] == "callable" {
                by_path.get(path(n))
            } else {
                path(n).rsplit_once('/').and_then(|(p, _)| by_path.get(p))
            };
            json!({"parent":parent, "name":n["name"], "kind":n["kind"], "level":n["level"],
            "path":path(n), "line":n["startLine"], "language":n["language"], "metrics":metrics.get(key(n))})
        })
        .collect();
    let name =
        nodes.iter().find(|n| n["level"] == "repository").and_then(|n| n["name"].as_str()).unwrap_or("Repository");
    Ok(json!({"version":1,"name":name,"nodes":cards,"edges":links(edges,&owners)}))
}
