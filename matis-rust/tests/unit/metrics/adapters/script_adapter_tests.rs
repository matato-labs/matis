//! Native parser integration coverage for the Python and script adapter group.
use crate::domain::models::{Call, ParsedFile, ParsedRepository, SourceFile, Symbol};
use crate::metrics::adapters::resolution::{CallableIdentity, ImportBindings, Modules};
use crate::metrics::adapters::{adapter_for_language, javascript, python};
use crate::metrics::resolution_contract::{ImportRequest, ResolutionRequest};
use crate::metrics::resolution_syntax::Syntax;
use crate::metrics::resolver::CallResolver;
use std::collections::BTreeMap;
use std::path::PathBuf;

fn file(path: &str, language: &str, source: &str) -> ParsedFile {
    crate::parsing::parser::parse_file(SourceFile {
        path: path.into(),
        language: language.into(),
        absolute_path: PathBuf::from("/matis-script-tests").join(path),
        source: source.as_bytes().to_vec(),
    })
    .unwrap()
}
fn syntax(files: &[ParsedFile]) -> BTreeMap<String, Syntax> {
    files.iter().map(|f| (f.source.path.clone(), Syntax::new(f, adapter_for_language(&f.source.language)))).collect()
}
fn imports(files: Vec<ParsedFile>) -> ImportBindings {
    let syntax = syntax(&files);
    let repository = ParsedRepository { files };
    ImportBindings::new(&repository, &syntax, &Modules::new(&repository, &syntax))
}
fn names(symbols: &[Symbol]) -> Vec<&str> {
    symbols.iter().map(|s| s.name.as_str()).collect()
}
fn call(file: &ParsedFile, name: &str) -> Call {
    Call {
        file_path: file.source.path.clone(),
        name: name.into(),
        start_byte: 0,
        end_byte: 0,
        line: 1,
        evidence: format!("{name}()"),
        bare_target: true,
        qualifier: None,
        relationship: "CALLS".into(),
    }
}
fn selected(file: &ParsedFile, name: &str) -> Vec<Symbol> {
    let syntax = syntax(std::slice::from_ref(file));
    let identity = CallableIdentity::new(&ParsedRepository { files: vec![file.clone()] }, &syntax);
    identity.select(file, &call(file, name), file.symbols.iter().filter(|s| s.name == name).cloned().collect())
}
fn request<'a>(file: &'a ParsedFile, path: &str, source: &str) -> ImportRequest<'a> {
    let syntax = Syntax::new(file, adapter_for_language(&file.source.language));
    let position = syntax.nodes().into_iter().find(|n| syntax.text(*n) == source).map(|n| n.start_byte());
    ImportRequest { file, path: path.into(), source: source.into(), position }
}
use cucumber::{given, then, when};

#[when("the script adapter indexes imports")]
fn index_imports(world: &mut crate::World) {
    let files = world.take::<Vec<ParsedFile>>();
    world.put(imports(files));
}

#[given("the script adapter has Python packages, a source root and a plain module with a child")]
fn roots_files(world: &mut crate::World) {
    let main = file("main.py", "python", "");
    world.put(vec![
        main.clone(),
        file("lib/pkg/__init__.py", "python", ""),
        file("lib/pkg/tools.py", "python", "def run(): pass"),
        file("src/standalone.py", "python", ""),
        file("plain.py", "python", ""),
        file("plain/child.py", "python", ""),
    ]);
    world.put(main);
}

#[then("the script adapter resolves package and source roots but not the plain child")]
fn roots(world: &mut crate::World) {
    let main = world.take::<ParsedFile>();
    let index = world.take::<ImportBindings>();
    assert_eq!(index.files(&main, "pkg.tools", None)[0].source.path, "lib/pkg/tools.py");
    assert_eq!(index.files(&main, "standalone", None)[0].source.path, "src/standalone.py");
    assert!(index.files(&main, "plain.child", None).is_empty());
}

#[given("the script adapter has an aliased Python import followed by a missing module")]
fn multiple_files(world: &mut crate::World) {
    let main = file("main.py", "python", "import first as local, absent");
    world.put(vec![main.clone(), file("first.py", "python", "def run(): pass")]);
    world.put(main);
}

#[then("the script adapter keeps the alias and the unresolved target in order")]
fn multiple(world: &mut crate::World) {
    let main = world.take::<ParsedFile>();
    let ctx = world.take::<ImportBindings>();
    let req = request(&main, "first", "import first as local, absent");
    assert_eq!(
        python::import_targets(&ctx, &req),
        vec![("first".into(), Some("file:first.py".into())), ("absent".into(), None)]
    );
    let entries = python::import_item(&ctx, &req);
    assert_eq!(entries[0].0, "local");
    assert_eq!(names(&entries[0].1), ["run"]);
    assert_eq!(entries[1].0, "absent");
}

#[given("the script adapter has default, duplicate, type-only and forwarded TypeScript exports")]
fn exports_files(world: &mut crate::World) {
    let target = file(
        "tools.ts",
        "typescript",
        "function run() {}\nfunction hidden() {}\nexport {run as execute, run as execute};\nexport default run;\nexport type {hidden};\nexport {hidden as remote} from './remote';",
    );
    let main = file(
        "main.ts",
        "typescript",
        "import Default, {execute as local, type hidden} from './tools';\nimport * as tools from './tools';",
    );
    world.put(vec![main.clone(), target.clone()]);
    world.put((main, target));
}

#[then("the script adapter exposes only runtime aliases and default names to consumers")]
fn exports(world: &mut crate::World) {
    let (main, target) = world.take::<(ParsedFile, ParsedFile)>();
    let ctx = world.take::<ImportBindings>();
    let exports = javascript::export_bindings(&target, &ctx.syntax["tools.ts"]);
    assert_eq!(exports.keys().map(String::as_str).collect::<Vec<_>>(), ["default", "execute"]);
    assert_eq!(names(&exports["execute"]), ["run"]);
    let named = ctx.get(&main, "local", 0).unwrap();
    assert_eq!(names(&named.targets), ["run"]);
    assert!(ctx.get(&main, "hidden", 0).unwrap().targets.is_empty());
    let namespace = ctx.get(&main, "tools", 0).unwrap();
    assert_eq!(names(&namespace.member("execute")), ["run"]);
    assert!(namespace.member("run").is_empty());
}

#[given("the script adapter has a JavaScript namespace with an alias after two exports")]
fn order_files(world: &mut crate::World) {
    let target = file(
        "tools.js",
        "javascript",
        "export function zebra() {}\nexport function alpha() {}\nexport {zebra as again};",
    );
    let main = file("main.js", "javascript", "import * as tools from './tools';");
    world.put(vec![main.clone(), target]);
    world.put(main);
}

#[then("the script adapter preserves export order and repeats the aliased symbol")]
fn order(world: &mut crate::World) {
    let main = world.take::<ParsedFile>();
    let ctx = world.take::<ImportBindings>();
    let entries = javascript::import_item(&ctx, &request(&main, "./tools", "import * as tools from './tools';"));
    assert_eq!(names(&entries[0].1), ["zebra", "alpha", "zebra"]);
}

#[given("the script adapter has two Python packages named pkg")]
fn duplicate_files(world: &mut crate::World) {
    let main = file("main.py", "python", "");
    world.put(vec![main.clone(), file("a/pkg/__init__.py", "python", ""), file("b/pkg/__init__.py", "python", "")]);
    world.put(main);
}

#[then("the script adapter leaves pkg unresolved")]
fn duplicate(world: &mut crate::World) {
    assert!(world.get::<ImportBindings>().files(world.get::<ParsedFile>(), "pkg", None).is_empty());
}

#[given(expr = "the script adapter has a Python child module and package statement {string}")]
fn shadow(world: &mut crate::World, statement: String) {
    let main = file("pkg/main.py", "python", "from . import tools");
    world.put(vec![
        main.clone(),
        file("pkg/tools.py", "python", "def run(): pass"),
        file("pkg/__init__.py", "python", &statement),
    ]);
    world.put(main);
}

#[then(expr = "the script adapter binds tools as a package attribute with {int} declarations")]
fn attribute(world: &mut crate::World, count: usize) {
    let entries = python::import_item(
        world.get::<ImportBindings>(),
        &request(world.get::<ParsedFile>(), ".", "from . import tools"),
    );
    assert_eq!(entries.len(), 1);
    assert!(!entries[0].2);
    assert_eq!(entries[0].1.len(), count);
}

#[then("the script adapter imports the child namespace and its run function")]
fn child(world: &mut crate::World) {
    let main = world.take::<ParsedFile>();
    let ctx = world.take::<ImportBindings>();
    let req = request(&main, ".", "from . import tools");
    let entries = python::import_item(&ctx, &req);
    assert!(entries[0].2);
    assert_eq!(names(&entries[0].1), ["run"]);
    assert_eq!(python::import_targets(&ctx, &req), vec![(".tools".into(), Some("file:pkg/tools.py".into()))]);
}

#[given(expr = "a {word} file {word} exports run")]
fn exported_run(world: &mut crate::World, language: String, path: String) {
    world.put(file(&path, &language, "export function run() {}"));
}

#[given(expr = "the script adapter imports run from {word}")]
fn extensions(world: &mut crate::World, specifier: String) {
    let module = world.take::<ParsedFile>();
    let cases = ["javascript", "typescript", "tsx"].map(|importer| {
        let main = file("main.ts", importer, &format!("import {{run}} from '{specifier}';"));
        vec![main, module.clone()]
    });
    world.put(cases);
    world.put(specifier);
}

#[when("the script adapter resolves the import for JavaScript, TypeScript and TSX")]
fn resolve_extensions(world: &mut crate::World) {
    let cases = world.take::<[Vec<ParsedFile>; 3]>();
    world.put(cases.map(|files| (files[0].clone(), imports(files))));
}

#[then(expr = "the script adapter binds run from {word} in all three languages")]
fn bound(world: &mut crate::World, path: String) {
    for (main, ctx) in world.get::<[(ParsedFile, ImportBindings); 3]>() {
        assert_eq!(ctx.files(main, world.get::<String>(), None)[0].source.path, path);
        assert_eq!(names(&ctx.get(main, "run", 0).unwrap().targets), ["run"]);
    }
}

#[given(expr = "the script adapter can see {word}")]
fn available(world: &mut crate::World, paths: String) {
    let files = paths
        .split(',')
        .map(|path| {
            let language = match path.rsplit('.').next().unwrap() {
                "js" => "javascript",
                "tsx" => "tsx",
                "py" => "python",
                _ => "typescript",
            };
            file(path, language, "")
        })
        .collect::<Vec<_>>();
    world.put(files);
}

#[when(expr = "the script adapter resolves {word} from main.ts")]
fn lookup(world: &mut crate::World, specifier: String) {
    let matches = javascript::paths(&file("main.ts", "typescript", ""), &specifier, world.get::<Vec<ParsedFile>>());
    world.put(matches.first().map_or_else(|| "none".to_owned(), |f| f.source.path.clone()));
}

#[when("the script adapter selects runtime declarations of run")]
fn runtime(world: &mut crate::World) {
    let (lang, source) = world.get::<(String, String)>();
    let path = match lang.as_str() {
        "python" => "a.py",
        "javascript" => "a.js",
        _ => "a.ts",
    };
    world.put(selected(&file(path, lang, source), "run"));
}

#[then(expr = "the script adapter selects only the last {string} declaration")]
fn last(world: &mut crate::World, marker: String) {
    let matches = world.get::<Vec<Symbol>>();
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].start_byte, world.get::<(String, String)>().1.rfind(&marker).unwrap());
}

#[then("the script adapter selects no declaration")]
fn none(world: &mut crate::World) {
    assert!(world.get::<Vec<Symbol>>().is_empty());
}

#[when("the script adapter checks the inherited run method")]
fn inheritance(world: &mut crate::World) {
    let (language, source) = world.get::<(String, String)>();
    let file = file("a.py", language, source);
    let resolver = CallResolver::new(&ParsedRepository { files: vec![file.clone()] });
    let class = file.symbols.iter().find(|s| s.name == "Child").unwrap();
    world.put(!adapter_for_language(language).instance_members(&resolver, class, "run").is_empty());
}

#[then(expr = "the script adapter marks the receiver as usable: {word}")]
fn usable(world: &mut crate::World, allowed: bool) {
    assert_eq!(*world.get::<bool>(), allowed);
}

#[when("the Python adapter selects self.run")]
fn self_run(world: &mut crate::World) {
    let source = &world.get::<(String, String)>().1;
    let file = file("a.py", "python", source);
    let syntax = syntax(std::slice::from_ref(&file));
    let identity = CallableIdentity::new(&ParsedRepository { files: vec![file.clone()] }, &syntax);
    let mut site = call(&file, "run");
    site.start_byte = source.rfind("self.run()").unwrap();
    site.end_byte = site.start_byte + "self.run()".len();
    site.qualifier = Some("self".into());
    world.put(
        !identity.select(&file, &site, file.symbols.iter().filter(|s| s.name == "run").cloned().collect()).is_empty(),
    );
}

#[when("the JavaScript adapter checks the implicit receiver of this.run")]
fn this_run(world: &mut crate::World) {
    let source = &world.get::<(String, String)>().1;
    let file = file("a.js", "javascript", source);
    let resolver = CallResolver::new(&ParsedRepository { files: vec![file.clone()] });
    let method = file.symbols.iter().find(|s| s.name == "caller").unwrap();
    let mut site = call(&file, "run");
    site.start_byte = source.find("this.run()").unwrap();
    site.end_byte = site.start_byte + "this.run()".len();
    let req = ResolutionRequest {
        file: &file,
        call: &site,
        owner: resolver.owner(&site),
        name: "run".into(),
        qualifier: Some("this".into()),
    };
    world.put(javascript::implicit_receiver(&resolver, &req, method));
}

#[then("the Python adapter sees the class only in the comprehension iterable, outside the comprehension scope")]
fn visibility(world: &mut crate::World) {
    let source = &world.get::<(String, String)>().1;
    let syntax = world.get::<Syntax>();
    let class = syntax.nodes().into_iter().find(|n| n.kind() == "class_definition").unwrap();
    let comprehension = syntax.nodes().into_iter().find(|n| n.kind() == "list_comprehension").unwrap();
    let iterable = source.find("range(x)").unwrap();
    assert!(!syntax.visible(comprehension, iterable));
    assert!(syntax.visible(class, iterable));
    assert!(!syntax.visible(class, source.find("return x").unwrap() + 7));
    assert!(!syntax.visible(class, source.find("[x").unwrap() + 1));
}
