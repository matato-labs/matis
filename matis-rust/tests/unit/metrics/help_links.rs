use super::*;
struct Report(Value);
struct Check(Value);

#[given("metrics violations across files, functions, imports and analysis")]
fn violations(world: &mut World) {
    let report = json!({"nodes": [
        {"kind": "file", "level": "file", "metrics": {"lineCount": 1000, "transitiveChangeImpact": 2, "instability": 1, "fanIn": 31, "fanOut": 21}},
        {"kind": "function", "metrics": {"lineCount": 200, "parameterCount": 4,
            "weightedComplexity": 9, "maxDecisionDepth": 4, "nestedLoops": 1}}
    ], "summary": {"circularImportGroups": 1}, "circularImports": [],
        "diagnostics": [{"path": "broken.rs", "message": "Parse error"}]});
    world.put(Report(report));
}

#[when("metrics generates findings with those guide settings")]
fn check(world: &mut World) {
    world.put(Check(build_check(&world.get::<Report>().0, world.get::<Value>()).unwrap()));
}

#[then("metrics links all twelve findings to their own guide sections")]
fn sections(world: &mut World) {
    let check = &world.get::<Check>().0;
    let guide = include_str!("../../../../docs/check-fixes.md");
    let findings = check["findings"].as_array().unwrap();
    assert_eq!(findings.len(), 12);
    for finding in findings {
        let rule = finding["rule"].as_str().unwrap();
        assert!(guide.contains(&format!("## {rule}\n")), "{rule}");
        let expected =
            format!("https://github.com/matato-labs/matis/blob/main/docs/check-fixes.md#{}", rule.to_lowercase());
        assert_eq!(finding["helpUrl"], expected);
        assert!(render_check(check).contains(&format!("How to fix: <{expected}>")));
    }
}

#[given("a metrics function over the line and parameter limits")]
fn long_function(world: &mut World) {
    let report = json!({"nodes": [{"kind": "function", "metrics": {"lineCount": 200, "parameterCount": 4,
        "weightedComplexity": 0, "maxDecisionDepth": 0, "nestedLoops": 0}}],
        "summary": {"circularImportGroups": 0}, "diagnostics": []});
    world.put(Report(report));
}

#[then("metrics retains the function length guide and displays the parameter override")]
fn team(world: &mut World) {
    let check = &world.get::<Check>().0;
    assert_eq!(
        check["findings"][0]["helpUrl"],
        "https://github.com/matato-labs/matis/blob/main/docs/check-fixes.md#maxfunctionlines"
    );
    assert_eq!(check["findings"][1]["helpUrl"], "https://example.com/parameters#team");
    assert!(render_check(check).contains("How to fix: <https://example.com/parameters#team>"));
}

#[given("a metrics report without violations")]
fn clean(world: &mut World) {
    world.put(Report(json!({"nodes":[],"diagnostics":[],"summary":{"circularImportGroups":0}})));
}

#[then("metrics guide settings create no findings")]
fn none(world: &mut World) {
    assert_eq!(world.get::<Check>().0, json!({"findings":[]}));
}

#[given("a metrics file shared.rs over both dependency limits")]
fn shared(world: &mut World) {
    let report = json!({"nodes": [{"kind": "file", "level": "file", "path": "shared.rs",
        "metrics": {"lineCount": 1, "fanIn": 31, "fanOut": 21}}],
        "summary": {"circularImportGroups": 0}, "diagnostics": []});
    world.put(Report(report));
}

#[then("metrics shows both configured dependency guides")]
fn fan(world: &mut World) {
    let check = &world.get::<Check>().0;
    let config = world.get::<Value>();
    let findings = check["findings"].as_array().unwrap();
    assert_eq!(findings.len(), 2);
    for finding in findings {
        let rule = finding["rule"].as_str().unwrap();
        assert_eq!(finding["helpUrl"], config["helpLinks"][rule]);
        assert!(render_check(check).contains(finding["helpUrl"].as_str().unwrap()));
    }
}

#[when("metrics excludes shared.rs from dependency checks")]
fn exclude(world: &mut World) {
    world.get_mut::<Value>()["fanExclude"] = json!(["shared.rs"]);
}

#[given("a metrics parse error in broken.rs")]
fn broken(world: &mut World) {
    let report = json!({"nodes": [], "summary": {"circularImportGroups": 0},
        "diagnostics": [{"path": "broken.rs", "message": "Parse error"}]});
    world.put(Report(report));
}

#[then("metrics uses the unmodified analysis URL as an autolink")]
fn autolink(world: &mut World) {
    let check = &world.get::<Check>().0;
    let url = world.get::<Value>()["helpLinks"]["analysis"].as_str().unwrap();
    assert_eq!(check["findings"][0]["helpUrl"], url);
    assert!(render_check(check).ends_with(&format!("How to fix: <{url}>")));
}

#[given("metrics IPv6 guide URLs with credentials, quotes and Markdown punctuation")]
fn ipv6(world: &mut World) {
    let urls = vec![
        ("http://[::1]:8080/guide", "http://[::1]:8080/guide"),
        ("HTTPS://user:password@[2001:db8::1]/guide", "HTTPS://user:password@[2001:db8::1]/guide"),
        (
            "https://[::1]/[guide]?a=\"x\"&b='y'&c=&quot;#*help*",
            "https://[::1]/[guide]?a=&quot;x&quot;&amp;b=&#39;y&#39;&amp;c=&amp;quot;#*help*",
        ),
        (
            "https://[::1]/[x](https://evil.example)/`code`~~strike~~_em_!#help",
            "https://[::1]/[x](https://evil.example)/`code`~~strike~~_em_!#help",
        ),
    ];
    world.put(urls);
}

#[when("metrics renders each IPv6 analysis finding")]
fn html(world: &mut World) {
    let report = &world.get::<Report>().0;
    let rendered = world
        .get::<Vec<(&str, &str)>>()
        .iter()
        .map(|&(url, escaped)| {
            let check = build_check(report, &json!({"helpLinks":{"analysis":url}})).unwrap();
            (url, escaped, check)
        })
        .collect::<Vec<_>>();
    world.put(rendered);
}

#[then("metrics escapes HTML attributes and link text without changing JSON URLs")]
fn escaped(world: &mut World) {
    for (url, escaped, check) in world.take::<Vec<(&str, &str, Value)>>() {
        assert_eq!(check["findings"][0]["helpUrl"], url);
        let markdown = render_check(&check);
        assert!(markdown.contains(&format!("How to fix: <a href=\"{escaped}\">&#")), "{url}");
        if url == "http://[::1]:8080/guide" {
            assert!(markdown.ends_with("&#104;&#116;&#116;&#112;&#58;&#47;&#47;&#91;&#58;&#58;&#49;&#93;&#58;&#56;&#48;&#56;&#48;&#47;&#103;&#117;&#105;&#100;&#101;</a>"));
        }
    }
}

#[then("both metrics formats explain the forbidden analysis URL backslash")]
fn backslashes(world: &mut World) {
    for result in world.get::<[Result<Value, String>; 2]>() {
        let error = result.as_ref().unwrap_err();
        assert!(error.contains("helpLinks.analysis") && error.contains("backslashes"), "{error}");
    }
}
#[given(regex = r"^the metrics analysis guide URL is (.+)$")]
fn analysis(world: &mut World, url: String) {
    world.put(json!({"helpLinks":{"analysis":url}}));
}
