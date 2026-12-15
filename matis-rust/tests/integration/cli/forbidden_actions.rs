use cucumber::{given, then, when};
use std::process::Output;
use tempfile::TempDir;

#[when(regex = r"^CLI checks project policies as (json|markdown)$")]
fn check_policy(world: &mut crate::World, format: String) {
    world.put(run(world.get::<TempDir>().path(), &format));
}
#[then("CLI reports no policy violations")]
fn clean(world: &mut crate::World) {
    let check = world.get::<Output>();
    assert_eq!(check.status.code(), Some(0), "{}", String::from_utf8_lossy(&check.stdout));
    assert!(source_findings(&check.stdout).is_empty());
}
fn violations(world: &crate::World) -> Vec<Value> {
    let check = world.get::<Output>();
    assert_eq!(check.status.code(), Some(1));
    source_findings(&check.stdout)
}
#[when("CLI removes the project policies")]
fn remove(world: &mut crate::World) {
    write_config(world.get::<TempDir>().path(), json!({}));
}

use crate::support::cli::invoke;
use matis::bootstrap::{migrate_database, repository_service};
use serde_json::{Value, json};
use std::{fs, path::Path, process::Command};

#[given("CLI has a clock policy across supported languages")]
fn languages(world: &mut crate::World) {
    let root = tempfile::tempdir().unwrap();
    let files = [
        ("action.py", "# clock.sleep()\nclock.sleep()", "clock.sleep"),
        ("action.js", "// setTimeout()\nsetTimeout(() => {}, 0);", "setTimeout"),
        ("action.jsx", "const label = <Timer />;\nReact /* comment */ .useEffect(() => {});", "React.useEffect"),
        (
            "action.test.ts",
            "const label = 'window.setTimeout()';\nwindow.setTimeout(() => {}, 0);",
            "window.setTimeout",
        ),
        ("action.tsx", "const label = <Widget />;\nWidget.tick();", "Widget.tick"),
        (
            "Action.java",
            "import com.ph.connection.AllowConnection;\nclass Action { void run() { AllowConnection.open(); } }",
            "com.ph.connection.AllowConnection.open",
        ),
        ("action.kt", "// Thread.sleep(1)\nfun run() { Thread.sleep(1) }", "Thread.sleep"),
        ("action.go", "package action\nfunc run() { clock.Sleep(1) }", "clock.Sleep"),
        ("action.rs", "// clock::sleep(1)\nfn run() { clock::sleep(1); }", "clock::sleep"),
        ("action.ex", "# Process.sleep(1)\nProcess.sleep(1)", "Process.sleep"),
    ];
    fs::create_dir(root.path().join("tests")).unwrap();
    for (file, source, _) in files {
        fs::write(root.path().join("tests").join(file), source).unwrap();
    }
    fs::write(root.path().join("action.ts"), "window.setTimeout(() => {}, 0);").unwrap();
    fs::write(root.path().join("action7.test.ts"), "window.setTimeout(() => {}, 0);").unwrap();
    fs::write(root.path().join("!action.js"), "setTimeout(() => {}, 0);").unwrap();
    fs::write(root.path().join(".matisignore"), "/tests/ignored.ts\n").unwrap();
    fs::write(root.path().join("tests/ignored.ts"), "window.setTimeout(() => {}, 0);").unwrap();
    write_config(
        root.path(),
        json!({"forbiddenCalls": [{"files": ["tests/**", "**/action[0-9].test.ts", "!action.js"],
        "calls": files.map(|(_, _, call)| call).into_iter().chain(["Timer", "Widget"]).collect::<Vec<_>>(),
        "message": "Use the project clock."}]}),
    );

    world.put(root);
    world.put(files);
}
#[then("CLI reports each forbidden call once only in matching nonignored files")]
fn matches(world: &mut crate::World) {
    let files = *world.get::<[(&str, &str, &str); 10]>();
    let findings = violations(world);
    for (file, _, name) in files {
        let path = format!("tests/{file}");
        assert!(
            findings.iter().any(|item| item["subject"] == name
                && item["files"] == json!([{"path": path, "line": 2}])
                && item["details"] == json!(["Use the project clock."])),
            "Missing {file}: {findings:?}"
        );
    }
    assert!(
        findings
            .iter()
            .any(|item| item["subject"] == "setTimeout" && item["files"] == json!([{"path": "!action.js", "line": 1}]))
    );
    assert!(findings.iter().any(|item| item["subject"] == "window.setTimeout"
        && item["files"] == json!([{"path": "action7.test.ts", "line": 1}])));
    assert_eq!(findings.len(), files.len() + 2, "{findings:?}");
}

#[given("CLI has constructor and call policies for Java and TypeScript")]
fn constructors(world: &mut crate::World) {
    let root = tempfile::tempdir().unwrap();
    fs::write(
        root.path().join("Action.java"),
        concat!(
            "import com.ph.connection.AllowConnection;\n",
            "class Action {\n",
            "  Object first() { return new AllowConnection(); }\n",
            "  Object second() { return new com.ph.connection.AllowConnection(); }\n",
            "  Object other() { return new other.AllowConnection(); }\n",
            "  Object ref() { return (java.util.function.Supplier<Object>) AllowConnection::new; }\n",
            "  Object local() { class AllowConnection {} return new AllowConnection(); }\n",
            "  void run() { AllowConnection.open(); }\n",
            "  void shadow(Safe AllowConnection) { AllowConnection.open(); }\n",
            "  java.util.function.Consumer<Safe> use = AllowConnection -> AllowConnection.open();\n",
            "  void qualified() { com.ph.connection.AllowConnection.open(); }\n",
            "  Object member(Outer outer) { return outer.new AllowConnection(); }\n",
            "}\n",
            "class Outer { class AllowConnection {} }\n",
        ),
    )
    .unwrap();
    fs::write(
        root.path().join("Other.java"),
        "import other.AllowConnection;\nclass Other { Object run() { return new AllowConnection(); } }",
    )
    .unwrap();
    fs::write(
        root.path().join("Shadow.java"),
        concat!(
            "import com.ph.connection.AllowConnection;\n",
            "class Shadow { static class AllowConnection {} Object run() { return new AllowConnection(); } }",
        ),
    )
    .unwrap();
    fs::write(root.path().join("action.ts"), "const timer = new Timer();\nTimer();").unwrap();
    let config = json!({
        "forbiddenConstructors": [{"files": ["**/*.java", "**/*.ts"],
            "types": ["com.ph.connection.AllowConnection", "Timer"], "message": "Use a *fake*."}],
        "forbiddenCalls": [
            {"files": ["**/*.java"], "calls": ["com.ph.connection.AllowConnection.open"]},
            {"files": ["*.ts"], "calls": ["Timer"]}
        ]
    });
    write_config(root.path(), config);
    world.put(root);
}
#[then("CLI distinguishes explicit constructors from calls, references and shadowed names")]
fn explicit(world: &mut crate::World) {
    let findings = violations(world);
    let locations: Vec<_> = findings.iter().map(|item| (&item["rule"], &item["files"][0])).collect();
    assert_eq!(
        locations,
        [
            (&json!("forbiddenConstructors"), &json!({"path": "Action.java", "line": 3})),
            (&json!("forbiddenConstructors"), &json!({"path": "Action.java", "line": 4})),
            (&json!("forbiddenCalls"), &json!({"path": "Action.java", "line": 8})),
            (&json!("forbiddenCalls"), &json!({"path": "Action.java", "line": 11})),
            (&json!("forbiddenConstructors"), &json!({"path": "action.ts", "line": 1})),
            (&json!("forbiddenCalls"), &json!({"path": "action.ts", "line": 2})),
        ]
    );
    assert_eq!(findings[0]["details"], json!(["Use a *fake*."]));
}
#[then("CLI Markdown includes the Java location and escaped advice")]
fn markdown(world: &mut crate::World) {
    let markdown = world.get::<Output>();
    assert_eq!(markdown.status.code(), Some(1));
    let markdown = String::from_utf8_lossy(&markdown.stdout);
    assert!(markdown.contains("`Action.java:3`"));
    assert!(markdown.contains(r"Use a \*fake\*\."), "{markdown}");
}
#[when("CLI configures an empty constructor policy list")]
fn empty(world: &mut crate::World) {
    write_config(world.get::<TempDir>().path(), json!({"forbiddenConstructors":[] }));
}

#[given("CLI has an initialized database and a policy forbidding tick")]
fn tick(world: &mut crate::World) {
    let workspace = tempfile::tempdir().unwrap();
    let root = workspace.path().join("repo");
    fs::create_dir(&root).unwrap();
    let database = workspace.path().join("graph.sqlite");
    migrate_database(Some(&database)).unwrap();
    let mut check = Command::new(env!("CARGO_BIN_EXE_matis"));
    check.current_dir(&root).env("DATABASE_PATH", &database).args(["check", "--save", "--format", "json"]);

    let source = root.join("clock.py");
    fs::write(&source, "def tick():\n    return 1\ntick()\n").unwrap();
    write_config(&root, json!({"forbiddenCalls": [{"files": ["*.py"], "calls": ["tick"]}]}));
    world.put(workspace);
    world.put(check);
}
#[when("CLI checks policies and saves the graph")]
fn save(world: &mut crate::World) {
    let result = world.get_mut::<Command>().output().unwrap();
    world.put(result);
}
#[then("CLI reports tick and saves its graph despite the violation")]
fn reported(world: &mut crate::World) {
    let database = world.get::<TempDir>().path().join("graph.sqlite");
    let result = world.get::<Output>();
    assert_eq!(result.status.code(), Some(1));
    assert!(result.stderr.is_empty(), "{}", String::from_utf8_lossy(&result.stderr));
    assert_eq!(source_findings(&result.stdout)[0]["subject"], "tick");
    let mut service = repository_service(Some(&database)).unwrap();
    let saved = service.list().unwrap().pop().unwrap();
    let graph = service.get_report_facts(&saved.id).unwrap().unwrap();
    assert!(graph["nodes"].as_array().unwrap().iter().any(|node| node["name"] == "tick"));

    world.put((saved.id, graph));
}
#[when("CLI replaces tick with tock and configures invalid paths, messages and types")]
fn invalid(world: &mut crate::World) {
    let root = world.get::<TempDir>().path().join("repo");
    let source = root.join("clock.py");
    fs::write(&source, "def tock():\n    return 2\n").unwrap();
    write_config(
        &root,
        json!({"forbiddenConstructors": [{"files": ["**"], "types": ["Bad Name"]}], "forbiddenCalls": [
            {"files": ["../outside/**"], "calls": ["setTimeout"], "message": "First\u{2028}Second"},
            {"files": ["**"], "calls": ["setTimeout"], "message": "First\u{2029}Second"}
        ]}),
    );
}
#[then("CLI reports all invalid policy fields and preserves the previous graph")]
fn preserved(world: &mut crate::World) {
    let result = world.get::<Output>();
    let database = world.get::<TempDir>().path().join("graph.sqlite");
    let mut service = repository_service(Some(&database)).unwrap();
    let (id, graph) = world.get::<(String, Value)>();
    let diagnostic = String::from_utf8_lossy(&result.stderr);
    assert_eq!(result.status.code(), Some(1));
    assert!(result.stdout.is_empty());
    assert!(diagnostic.contains("forbiddenCalls.0.files.0") && diagnostic.contains("project-relative"), "{diagnostic}");
    assert!(
        diagnostic.contains("forbiddenCalls.0.message") && diagnostic.contains("forbiddenCalls.1.message"),
        "{diagnostic}"
    );
    assert!(diagnostic.contains("single-line"), "{diagnostic}");
    assert!(
        diagnostic.contains("forbiddenConstructors.0.types.0") && diagnostic.contains("exact name without whitespace"),
        "{diagnostic}"
    );
    assert_eq!(&service.get_report_facts(id).unwrap().unwrap(), graph);
}

#[given("CLI has an Elixir timer policy covering calls and type names")]
fn elixir(world: &mut crate::World) {
    let root = tempfile::tempdir().unwrap();
    fs::write(
        root.path().join("timer.ex"),
        concat!(
            "defmodule Timer do\n",
            "  @spec tick(integer()) :: atom()\n",
            "  def tick(n), do: n\n",
            "  @callback tick(integer()) :: atom()\n",
            "  @type duration :: integer()\n",
            "  def run do\n",
            "    ref = &Timer.tick/1\n",
            "    fun = &Timer.tick(&1)\n",
            "    tick(1)\n",
            "  end\n",
            "end\n",
        ),
    )
    .unwrap();
    write_config(
        root.path(),
        json!({"forbiddenCalls": [{"files": ["*.ex"], "calls": ["tick", "Timer.tick", "integer", "atom"]}]}),
    );
    world.put(root);
}
#[then("CLI reports only the Elixir capture body and direct call")]
fn captures(world: &mut crate::World) {
    let findings: Vec<_> =
        violations(world).into_iter().map(|item| (item["subject"].clone(), item["files"][0].clone())).collect();
    assert_eq!(
        findings,
        [
            (json!("Timer.tick"), json!({"path": "timer.ex", "line": 8})),
            (json!("tick"), json!({"path": "timer.ex", "line": 9}))
        ]
    );
}

#[given("CLI has a Java clock policy with record and resource shadows")]
fn java(world: &mut crate::World) {
    let root = tempfile::tempdir().unwrap();
    fs::write(
        root.path().join("Timer.java"),
        concat!(
            "import demo.Clock;\n",
            "record Timer(Safe Clock) { void run() { Clock.tick(); } }\n",
            "class Later {\n",
            "  void run() throws Exception {\n",
            "    try (Safe Clock = acquire()) { Clock.tick(); }\n",
            "    Clock.tick();\n",
            "  }\n",
            "  Safe acquire() { return null; }\n",
            "}\n",
        ),
    )
    .unwrap();
    write_config(root.path(), json!({"forbiddenCalls": [{"files": ["*.java"], "calls": ["demo.Clock.tick"]}]}));
    world.put(root);
}
#[then("CLI reports only the imported Java clock outside shadow scopes")]
fn shadows(world: &mut crate::World) {
    let findings = violations(world);
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0]["files"], json!([{"path": "Timer.java", "line": 6}]));
}

#[given("CLI has a UI policy allowing storage access only through a service")]
fn architecture(world: &mut crate::World) {
    let root = tempfile::tempdir().unwrap();
    for directory in ["ui", "service", "storage"] {
        fs::create_dir(root.path().join(directory)).unwrap();
    }
    let ui = root.path().join("ui/page.ts");
    let allowed = concat!(
        "import { read } from '../service/reader';\n",
        "import type { Missing } from '../storage/missing';\n",
        "function local() { return read(); }\n",
        "export const result = local();\n",
    );
    fs::write(&ui, allowed).unwrap();
    fs::write(
        root.path().join("service/reader.ts"),
        "import type { Record } from '../storage/model';\nexport function read(): Record { return { id: 1 }; }\n",
    )
    .unwrap();
    fs::write(root.path().join("storage/model.ts"), "export interface Record { id: number }\n").unwrap();
    write_config(
        root.path(),
        json!({"forbiddenDependencies": [{
            "from": ["ui/**"], "to": ["storage/**/*.ts", "ui/**"],
            "message": "Use the service interface."
        }]}),
    );

    world.put(root);
    world.put(allowed.to_owned());
}
#[when("CLI project adds two direct imports of the storage model")]
fn direct(world: &mut crate::World) {
    let ui = world.get::<TempDir>().path().join("ui/page.ts");
    let allowed = world.get::<String>();

    fs::write(
        &ui,
        format!(
            "{allowed}import type {{ Record }} from '../storage/model';\n\
             import type {{ Record as Row }} from '../storage/model';\n\
             export const rows: [Record, Row] = [result, result];\n"
        ),
    )
    .unwrap();
}
#[then("CLI reports one forbidden dependency at the first import with service advice")]
fn dependency(world: &mut crate::World) {
    let findings = violations(world);
    assert_eq!(findings.len(), 1, "{findings:?}");
    assert_eq!(findings[0]["rule"], "forbiddenDependencies");
    assert_eq!(findings[0]["files"], json!([{"path": "ui/page.ts", "line": 5}, {"path": "storage/model.ts"}]));
    assert_eq!(findings[0]["details"], json!(["Use the service interface."]));
}

fn write_config(root: &Path, mut config: Value) {
    for limit in matis::metrics::config::LIMITS {
        config[limit] = Value::Null;
    }
    fs::write(root.join("matis.json"), config.to_string()).unwrap();
}

fn run(root: &Path, format: &str) -> std::process::Output {
    let output = invoke(&["check", "--folder", root.to_str().unwrap(), "--format", format]);
    assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
    output
}

fn source_findings(output: &[u8]) -> Vec<Value> {
    let check: Value = serde_json::from_slice(output).unwrap();
    check["findings"].as_array().unwrap().clone()
}
