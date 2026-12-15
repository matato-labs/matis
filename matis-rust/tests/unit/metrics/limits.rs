use super::*;
fn count_check(actual: Value, maximum: Value) -> Value {
    let mut config = config_without_limits();
    config["maxFileLines"] = maximum;
    let report = json!({"summary": {"circularImportGroups": 0}, "circularImports": [], "diagnostics": [],
        "nodes": [{"subject": "a.py", "kind": "file", "level": "file", "path": "a.py", "line": null,
            "metrics": {"lineCount": actual}}]});
    build_check(&report, &config).unwrap()
}

#[given("a metrics project without configuration")]
fn default_project(world: &mut World) {
    let root = tempfile::tempdir().unwrap();
    assert_eq!(load_config(root.path()).unwrap(), default_config());
    world.put(root);
}

#[when("the metrics project sets null file lines, zero instability and a mutation rule")]
fn configure(world: &mut World) {
    let root = world.get::<tempfile::TempDir>();
    std::fs::write(
        root.path().join("matis.json"),
        r#"{"maxFileLines":null,"maxInstability":0,"mutations":{"rules":["logical.and-to-or"]}}"#,
    )
    .unwrap();
}

#[then("metrics loads zero instability but exposes mutations only through project settings")]
fn separate(world: &mut World) {
    let root = world.get::<tempfile::TempDir>();
    let config = load_config(root.path()).unwrap();
    assert!(config.get("mutations").is_none());
    assert_eq!(config["maxInstability"], json!(0.0));
    assert_eq!(load_project_config(root.path()).unwrap()["mutations"]["rules"], json!(["logical.and-to-or"]));
}

#[given("a metrics limit of 400 nines")]
fn huge(world: &mut World) {
    world.put(serde_json::from_str::<Value>(&"9".repeat(400)).unwrap());
}

#[when("metrics loads that file line limit from disk")]
fn disk(world: &mut World) {
    let integer = world.get::<Value>().to_string();
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("matis.json"), format!("{{\"maxFileLines\":{integer}}}")).unwrap();
    world.put(load_config(root.path()).unwrap()["maxFileLines"].to_string());
}

#[then("metrics keeps every integer limit exact and accepts equality")]
fn exact(world: &mut World) {
    let number = world.take::<Value>();
    assert_eq!(world.get::<String>(), &"9".repeat(400));
    for rule in [
        "maxFileLines",
        "maxFunctionLines",
        "maxParameters",
        "maxWeightedComplexity",
        "maxDecisionDepth",
        "maxNestedLoops",
        "maxNestedTryCatches",
        "maxCircularImportGroups",
        "maxChangeImpact",
        "maxFanIn",
        "maxFanOut",
    ] {
        assert_eq!(validate_config(&json!({rule: number})).unwrap()[rule], number);
    }
    assert_eq!(count_check(number.clone(), number)["findings"], json!([]));
}

#[when("metrics checks one circular import group against that limit")]
fn cycle_limit(world: &mut World) {
    let maximum = world.take::<Value>();
    let report = json!({"nodes": [], "summary": {"circularImportGroups": 1}, "circularImports": [], "diagnostics": []});
    world.put(build_check(&report, &json!({"maxCircularImportGroups":maximum})).unwrap());
}

#[then("the metrics check contains no findings")]
fn passed(world: &mut World) {
    assert_eq!(world.get::<Value>(), &json!({"findings":[]}));
}

#[given("a negative metrics file limit with 100 nines")]
fn negative(world: &mut World) {
    world.put(format!(r#"{{"maxFileLines":-{}}}"#, "9".repeat(100)));
}

#[when("metrics loads the invalid project configuration")]
fn invalid(world: &mut World) {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("matis.json"), world.get::<String>()).unwrap();
    let error = load_project_config(root.path()).unwrap_err().to_string();
    world.put((root, error));
}

#[then("metrics abbreviates the negative integer in the lower bound error")]
fn abbreviated(world: &mut World) {
    let error = &world.get::<(tempfile::TempDir, String)>().1;
    let abbreviated = format!("-{}...{}", "9".repeat(24), "9".repeat(24));
    assert!(error.contains(&format!("[type=greater_than_equal, input_value={abbreviated}, input_type=int]")));
}

#[given("a metrics instability marker string alongside a NaN parameter limit")]
fn marker(world: &mut World) {
    world.put(r#"{"maxInstability":"\u0000matis:nonfinite:NaN","maxParameters":NaN}"#.to_owned());
}

#[then("metrics reports both a string and a nonfinite parameter count")]
fn both(world: &mut World) {
    let error = &world.get::<(tempfile::TempDir, String)>().1;
    assert!(error.contains("type=float_type"));
    assert!(error.contains("type=int_type, input_value=nan"));
}

#[given(regex = r"^metrics counts (.+) file lines$")]
fn lines(world: &mut World, actual: String) {
    world.put(serde_json::from_str::<Value>(&actual).unwrap());
}
#[when(regex = r"^metrics checks a file limit of (\d+)$")]
fn compare(world: &mut World, limit: String) {
    let actual = world.get::<Value>().clone();
    let limit: Value = serde_json::from_str(&limit).unwrap();
    let check = count_check(actual.clone(), limit.clone());
    world.put((actual, limit));
    world.put(check);
}
#[then(regex = r"^metrics returns (\d+) file limit findings$")]
fn findings(world: &mut World, count: usize) {
    let findings = world.get::<Value>()["findings"].as_array().unwrap();
    assert_eq!(findings.len(), count);
    if count > 0 {
        let (actual, limit) = world.get::<(Value, Value)>();
        assert_eq!(&findings[0]["actual"], actual);
        assert_eq!(&findings[0]["limit"], limit);
    }
}

#[given(regex = r"^the invalid metrics configuration is (.+)$")]
fn input(world: &mut World, source: String) {
    world.put(source);
}
#[then(regex = r"^the metrics error includes (.+)$")]
fn diagnostic(world: &mut World, expected: String) {
    let error = &world.get::<(tempfile::TempDir, String)>().1;
    assert!(error.contains(&expected), "{error}");
}
#[then(regex = r"^metrics identifies (.+) as nonfinite instability$")]
fn nonfinite(world: &mut World, representation: String) {
    let (root, error) = world.get::<(tempfile::TempDir, String)>();
    assert_eq!(
        *error,
        format!(
            "Invalid {}: 1 validation error for ProjectConfig\nmaxInstability\n  Input should be a finite number [type=finite_number, input_value={representation}, input_type=float]\n    For further information visit https://errors.pydantic.dev/2.14/v/finite_number",
            root.path().join("matis.json").display()
        )
    );
}
