use super::*;
type Links = Vec<(usize, usize)>;
type Graph = (Vec<String>, Links);
type Scores = BTreeMap<String, Value>;
fn reverse_walk_impact(index: usize, links: &[(usize, usize)]) -> usize {
    let mut dependents = std::collections::BTreeSet::from([index]);
    let mut pending = vec![index];
    while let Some(target) = pending.pop() {
        links.iter().for_each(|&(source, dependency)| {
            if dependency == target && dependents.insert(source) {
                pending.push(source);
            }
        });
    }
    dependents.len() - 1
}

fn score((nodes, links): &Graph) -> Scores {
    let edges: Vec<_> =
        links.iter().map(|&(source, target)| edge(&nodes[source], &nodes[target], "DEPENDS_ON")).collect();
    dependency_metrics(&json!({"nodes": nodes, "edges": edges}))
}
fn compare((nodes, links): &Graph, result: &Scores) {
    for (index, key) in nodes.iter().enumerate() {
        let incoming = links
            .iter()
            .filter(|&&(s, t)| s != t && t == index)
            .map(|&(s, _)| s)
            .collect::<std::collections::BTreeSet<_>>()
            .len();
        let outgoing = links
            .iter()
            .filter(|&&(s, t)| s != t && s == index)
            .map(|&(_, t)| t)
            .collect::<std::collections::BTreeSet<_>>()
            .len();
        let instability = if incoming + outgoing == 0 {
            serde_json::Value::Null
        } else {
            json!(outgoing as f64 / (incoming + outgoing) as f64)
        };
        assert_eq!(
            result[key],
            json!({"fanIn": incoming, "fanOut": outgoing,
            "transitiveChangeImpact": reverse_walk_impact(index, links), "instability": instability}),
            "{key}"
        );
    }
}

#[given("a metrics file in an unsupported language without symbols")]
fn unsupported(world: &mut World) {
    world.put(file("data.unknown", "not-a-grammar", b"not syntax"));
}

#[when("a measured class is added to the metrics file")]
fn class(world: &mut World) {
    let mut symbol = parsed_symbol(parse("python", b"class Brew: pass").root_node(), "class");
    symbol.line_count = Some(42);
    world.get_mut::<ParsedFile>().symbols.push(symbol.clone());
    world.put(symbol);
}

#[then("metrics leaves the class and source unchanged")]
fn unchanged(world: &mut World) {
    let symbol = world.get::<Symbol>();
    let file = world.get::<ParsedFile>();
    assert_eq!(serde_json::to_value(&file.symbols).unwrap(), json!([symbol]));
    assert_eq!(file.source.source, b"not syntax");
}

#[given("all 512 three-node metrics graphs")]
fn all_graphs(world: &mut World) {
    let mut graphs: Vec<Graph> = vec![];
    for mask in 0..512 {
        let links = (0..9).filter(|bit| mask & (1 << bit) != 0).map(|bit| (bit / 3, bit % 3)).collect();
        graphs.push(((0..3).map(|i| i.to_string()).collect(), links));
    }
    world.put(graphs);
}

#[when("metrics calculates peer counts, instability and impact")]
fn score_all(world: &mut World) {
    world.put(world.get::<Vec<Graph>>().iter().map(score).collect::<Vec<_>>());
}

#[then("metrics matches distinct peer counts and a reverse walk from every node")]
fn walk(world: &mut World) {
    for (graph, scores) in world.get::<Vec<Graph>>().iter().zip(world.get::<Vec<Scores>>()) {
        compare(graph, scores);
    }
}

#[given("metrics graphs with diamond merges and cycles of up to 70 nodes")]
fn diamonds(world: &mut World) {
    let mut graphs: Vec<Graph> = vec![];
    graphs.push((
        ["a", "b", "c", "d", "isolated"].into_iter().map(String::from).collect(),
        vec![(0, 1), (0, 2), (1, 3), (2, 3), (3, 2), (0, 0), (0, 1)],
    ));
    let mut links: Vec<_> = (0..70).map(|i| (i, (i + 1) % 70)).collect();
    links.extend((132..160).map(|i| (i, if i == 159 { 132 } else { i + 1 })));
    links.extend([(0, 130), (0, 131), (130, 132), (131, 132), (131, 132)]);
    graphs.push(((0..160).map(|i| format!("{i:03}")).collect(), links));
    world.put(graphs);
}

#[given("a metrics edge from a to b, a self-edge, missing peers and an isolate")]
fn missing_peers(world: &mut World) {
    let view = json!({"nodes": ["a", "b", "isolated"], "edges": [
        edge("a", "b", "DEPENDS_ON"),
        edge("a", "missing", "DEPENDS_ON"),
        edge("missing", "b", "DEPENDS_ON"),
        edge("a", "a", "DEPENDS_ON")
    ]});
    world.put(view);
}

#[when("metrics computes dependency scores")]
fn dependency(world: &mut World) {
    world.put(dependency_metrics(world.get::<Value>()));
}

#[then("metrics counts only a and b as peers and keeps the isolated node")]
fn isolate(world: &mut World) {
    let metrics = world.get::<Scores>();
    assert_eq!(metrics.len(), 3);
    assert_eq!(metrics["a"], json!({"fanIn": 0, "fanOut": 1, "transitiveChangeImpact": 0, "instability": 1.0}));
    assert_eq!(metrics["b"], json!({"fanIn": 1, "fanOut": 0, "transitiveChangeImpact": 1, "instability": 0.0}));
    assert_eq!(metrics["isolated"], json!({"fanIn": 0, "fanOut": 0, "transitiveChangeImpact": 0, "instability": null}));
}

#[given("a metrics dependency chain of 4096 nodes")]
fn chain(world: &mut World) {
    let count = 4096;
    let nodes: Vec<_> = (0..count).map(|i| format!("n{i:04}")).collect();
    let edges: Vec<_> = nodes.windows(2).map(|pair| edge(&pair[0], &pair[1], "DEPENDS_ON")).collect();
    world.put(json!({"nodes":nodes,"edges":edges}));
}

#[then("metrics reports impact zero at the start and 4095 at the end")]
fn ends(world: &mut World) {
    let metrics = world.get::<Scores>();
    assert_eq!(metrics["n4095"]["transitiveChangeImpact"], 4095);
    assert_eq!(metrics["n0000"]["transitiveChangeImpact"], 0);
}

#[given(regex = r"^the metrics settings are (.+)$")]
fn settings(world: &mut World, source: String) {
    world.put(serde_json::from_str::<Value>(&source).unwrap());
}
#[when("metrics validates line limits")]
fn validate(world: &mut World) {
    world.put(validate_config(world.get::<Value>()).map_err(|e| e.to_string()));
}
#[then(regex = r"^metrics allows (\d+) file lines and (\d+) function lines$")]
fn defaults(world: &mut World, file: u64, function: u64) {
    let config = world.get::<Result<Value, String>>().as_ref().unwrap();
    assert_eq!(config["maxFileLines"], file);
    assert_eq!(config["maxFunctionLines"], function);
}
#[then("metrics rejects the file limit without coercion")]
fn reject(world: &mut World) {
    assert!(world.get::<Result<Value, String>>().is_err());
}
#[when("metrics validates project settings")]
fn project(world: &mut World) {
    world.put(validate_project_config(world.get::<Value>()).map_err(|e| e.to_string()));
}
#[then("metrics rejects the unknown project option")]
fn unknown(world: &mut World) {
    assert!(world.get::<Result<Value, String>>().is_err());
}
