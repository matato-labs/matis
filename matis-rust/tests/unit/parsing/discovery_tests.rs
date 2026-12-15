//! Rule-policy tests need paths and ignore specs, not a filesystem or parser.
use super::*;

fn rules(base: &str, text: &str) -> Rc<Rules> {
    Rc::new(Rules { base: base.into(), spec: IgnoreSpec::new(text).unwrap() })
}

use cucumber::{gherkin::Step, given, then, when};

#[given("source rules exclude Python in Git and blocked.py in Matis")]
fn parent_rules(world: &mut crate::World) {
    let parent = DirectoryContext {
        base: "/repo".into(),
        git: vec![rules("/repo", "*.py\n")],
        matis: vec![rules("/repo", "blocked.py\n")],
        use_gitignore: true,
    };

    world.put(parent);
}

#[when("the source rules for src allow keep.py and blocked.py in Git")]
fn child_rules(world: &mut crate::World) {
    let parent = world.get::<DirectoryContext>();
    let mut child = DirectoryContext { base: "/repo/src".into(), ..parent.clone() };

    child.git.push(rules("/repo/src", "!keep.py\n!blocked.py\n"));
    let sibling = DirectoryContext { base: "/repo/other".into(), ..parent.clone() };

    world.put((child, sibling));
}

#[then("source rules share parent exclusions but only src includes keep.py and blocked.py stays excluded")]
fn isolation(world: &mut crate::World) {
    let parent = world.get::<DirectoryContext>();
    let (child, sibling) = world.get::<(DirectoryContext, DirectoryContext)>();
    assert!(Rc::ptr_eq(&parent.git[0], &child.git[0]));
    assert!(Rc::ptr_eq(&parent.matis[0], &child.matis[0]));

    assert!(child.include_file(Path::new("/repo/src/keep.py")));
    assert!(!child.include_file(Path::new("/repo/src/blocked.py")));
    assert!(!parent.include_file(Path::new("/repo/keep.py")));
    assert!(!sibling.include_file(Path::new("/repo/other/keep.py")));
}

#[given("source rules inherit 320 patterns")]
fn inherited(world: &mut crate::World) {
    let patterns = (0..32).map(|i| format!("ignored-{i}/\n!keep-{i}.py\n")).collect::<String>();
    let context = DirectoryContext {
        base: "/repo/src".into(),
        git: (0..4).map(|_| rules("/repo", &patterns)).collect(),
        matis: vec![rules("/repo", &patterns)],
        use_gitignore: true,
    };

    world.put(context);
}

#[when("source rules are cloned 500 times")]
fn clone_rules(world: &mut crate::World) {
    let context = world.get::<DirectoryContext>();
    let start = std::time::Instant::now();
    for _ in 0..500 {
        std::hint::black_box(std::hint::black_box(context).clone());
    }

    world.put(start.elapsed());
}

#[then("source rule cloning time is reported")]
fn duration(world: &mut crate::World) {
    eprintln!("500 directory-context clones, 320 patterns: {:?}", world.get::<std::time::Duration>());
}

#[given("source rules ignore Python files and cache directories")]
fn nested_parent(world: &mut crate::World) {
    world.put(vec![rules("/repo", "*.py\ncache/\n")]);
}

#[when("source rules except keep.py and exclude unrelated.txt under src")]
fn nested(world: &mut crate::World) {
    let mut nested = world.get::<Vec<Rc<Rules>>>().clone();
    nested.push(rules("/repo/src", "!keep.py\nunrelated.txt\n"));
    world.put(Rc::new(nested));
}

#[then("source rules retain unmatched parent rules and distinguish files from directories")]
fn overrides(world: &mut crate::World, step: &Step) {
    let nested = world.get::<Rc<Vec<Rc<Rules>>>>();
    for row in &step.table().unwrap().rows[1..] {
        let path = Path::new("/repo/src").join(&row[0]);
        assert_eq!(is_ignored(&path, nested, row[1] == "directory"), row[2] == "ignored", "{path:?}");
    }
    assert!(is_ignored(Path::new("/repo/src/keep.py"), world.get::<Vec<Rc<Rules>>>(), false));
}

#[given(regex = r"^source directory rules use (Git|default) exclusions alongside Matis$")]
fn directories(world: &mut crate::World, mode: String) {
    let use_gitignore = mode == "Git";
    let context = DirectoryContext {
        base: "/repo".into(),
        git: vec![rules("/repo", "git-only/\n!matis-only/\n!.git/\n")],
        matis: vec![rules("/repo", "matis-only/\n!node_modules/\n")],
        use_gitignore,
    };

    world.put(context);
}

#[when("source discovery evaluates directory exceptions")]
fn evaluate(world: &mut crate::World) {
    let context = world.get::<DirectoryContext>();
    let use_gitignore = context.use_gitignore;
    let mut allowed = vec![];
    for name in [".git", "node_modules", "my-generated-code", "git-only", "matis-only", "src"] {
        if context.include_directory(&context.base.join(name)) {
            allowed.push(name);
        }
    }
    if !use_gitignore {
        for name in IGNORED_DIRECTORIES {
            assert!(!context.include_directory(&context.base.join(name)), "{name}");
        }
    }
    world.put(allowed);
}

#[then(regex = r"^source directory rules allow only (.+)$")]
fn allowed_dirs(world: &mut crate::World, names: String) {
    assert_eq!(world.get::<Vec<&str>>().join(" "), names);
}

#[given("source rules contain conflicting Git and Matis file exceptions")]
fn file_rules(world: &mut crate::World) {
    let context = DirectoryContext {
        base: "/repo".into(),
        git: vec![rules("/repo", "*.py\n!keep.py\n!matis.py\n")],
        matis: vec![rules("/repo", "matis.py\n!drop.py\n!.git\n")],
        use_gitignore: true,
    };

    world.put(context);
}

#[then("source rules require both policies to include a file")]
fn included(world: &mut crate::World, step: &Step) {
    let context = world.get::<DirectoryContext>();
    for row in &step.table().unwrap().rows[1..] {
        assert_eq!(context.include_file(&context.base.join(&row[0])), row[1] == "include", "{}", row[0]);
    }
}
