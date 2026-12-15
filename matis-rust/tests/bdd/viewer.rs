use crate::World;
use cucumber::{given, then, when};
use serde_json::{Value, json};
use std::process::Command;

fn render(world: &mut World, operation: &str) {
    let output = Command::new("node")
        .args(["tests/bdd/viewer.mjs", operation, &world.get::<Value>().to_string()])
        .output()
        .expect("Node.js is required for offline viewer scenarios");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    world.put(serde_json::from_slice::<Value>(&output.stdout).unwrap());
}

struct Cart(Value);

#[given("the viewer has a cart that imports a price file and calls its price function twice")]
fn cart(world: &mut World) {
    world.put(Cart(json!({
        "nodes": [
            {"name":"src", "level":"module", "parent":null},
            {"name":"orders", "level":"module", "parent":0},
            {"name":"cart.py", "level":"file", "parent":1},
            {"name":"total", "level":"callable", "parent":2},
            {"name":"lib", "level":"module", "parent":null},
            {"name":"price.py", "level":"file", "parent":4},
            {"name":"price", "level":"callable", "parent":5},
            {"name":"tax.py", "level":"file", "parent":null},
            {"name":"readme.py", "level":"file", "parent":1}
        ],
        "edges": [[2,5,"IMPORTS",1],[3,6,"CALLS",2],[6,7,"CALLS",1],[7,3,"CALLS",1]]
    })));
}

#[when(regex = r"^I open the (repository overview|orders folder|cart file|disconnected file)$")]
fn project(world: &mut World, focus: String) {
    let mut input = world.get::<Cart>().0.clone();
    input["focus"] = match focus.as_str() {
        "repository overview" => Value::Null,
        "orders folder" => json!(1),
        "cart file" => json!(2),
        "disconnected file" => json!(8),
        _ => unreachable!(),
    };
    world.put(input);
    render(world, "project");
}

#[then("the compact folder preserves the full cart path")]
fn trail(world: &mut World) {
    let view = world.get::<Value>();
    let folder = view["items"].as_array().unwrap().iter().find(|item| item["id"] == 1).unwrap();
    assert_eq!(folder, &json!({"id":1,"label":"src/orders"}));
    assert_eq!(view["trail"], json!([0, 1, 2]));
}

#[then("the overview combines imports and calls in the same direction")]
fn combined(world: &mut World) {
    assert_eq!(world.get::<Value>()["links"][0], json!({"from":1,"to":4,"count":3,"kinds":{"IMPORTS":1,"CALLS":2}}));
}

#[then("I see the disconnected file and one external dependency but no outside callers")]
fn boundary(world: &mut World) {
    let view = world.get::<Value>();
    let ids: Vec<_> = view["items"].as_array().unwrap().iter().map(|item| &item["id"]).collect();
    assert_eq!(json!(ids), json!([2, 8, 4]));
    assert_eq!(view["items"][2]["outside"], true);
    assert_eq!(view["links"].as_array().unwrap().len(), 1);
}

#[then("I see only the total function and its two calls to price")]
fn calls(world: &mut World) {
    let view = world.get::<Value>();
    assert_eq!(view["items"], json!([{"id":3,"label":"total"},{"id":6,"label":"price","outside":true}]));
    assert_eq!(view["links"], json!([{"from":3,"to":6,"count":2,"kinds":{"CALLS":2}}]));
}

#[then("the viewer shows no items or links")]
fn empty(world: &mut World) {
    let view = world.get::<Value>();
    assert_eq!(view["items"], json!([]));
    assert_eq!(view["links"], json!([]));
}

#[given("a diagram with a shared dependency, a cycle and an isolated node")]
fn shared(world: &mut World) {
    world.put(json!({"labels":["a","b","c","d","e","isolated"],"reverse":true,"edges":[[0,1],[1,2],[0,2],[3,4],[4,3]],"arrows":[]}));
}

#[given("a diagram with three rows of dependencies")]
fn rows(world: &mut World) {
    world.put(json!({"labels":["a","b","c","d","e","f"],"edges":[[0,3],[0,4],[4,5]],"arrows":[[0,4],[0,5],[5,0],[0,1],[0,2],[2,1]]}));
}

#[when("the viewer arranges the diagram")]
fn diagram(world: &mut World) {
    render(world, "diagram");
}

#[then("the shared dependency, cycle and isolated node have stable positions")]
fn positions(world: &mut World) {
    assert_eq!(
        world.get::<Value>()["positions"],
        json!([
            [0,{"x":32,"y":32}],[1,{"x":32,"y":150}],[2,{"x":304,"y":150}],
            [3,{"x":304,"y":32}],[4,{"x":576,"y":150}],[5,{"x":576,"y":32}]
        ])
    );
}

#[then("the arrows share gap midpoints and enter cards from above or the left")]
fn routes(world: &mut World) {
    assert_eq!(
        world.get::<Value>()["paths"],
        json!([
            "M142 110V130H414V150",
            "M142 110V130H-8V248H142V268",
            "M142 346V386H-8V71H32",
            "M252 71H304",
            "M252 71H278V130H550V71H576",
            "M686 110V130H278V71H304"
        ])
    );
}

#[given(regex = r"^the analyzer reports (unknown|\d+) nested try blocks$")]
fn nested(world: &mut World, count: String) {
    let mut measurements = json!({});
    if count != "unknown" {
        measurements["nestedTryCatches"] = json!(count.parse::<u32>().unwrap());
    }
    world.put(measurements);
}

#[when("the viewer prepares the measurements")]
fn measurements(world: &mut World) {
    render(world, "measurementRows");
}

#[then(regex = r"^the nested try/catch row is (absent|\d+)$")]
fn measurement(world: &mut World, display: String) {
    let expected =
        if display == "absent" { json!([]) } else { json!([["Nested try/catch", display.parse::<u32>().unwrap()]]) };
    assert_eq!(world.get::<Value>(), &expected);
}
