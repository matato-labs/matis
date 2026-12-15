//! Finite equality reachability for prefix aliases, including expanding cycles.
use std::collections::{BTreeMap, BTreeSet};

/// Paths are ground terms: `a.b.c` applies `.c` to the term `a.b`.
/// Alias equations permit replacement of an equal prefix, not cancellation of a suffix.
/// Congruence closure needs only observed terms and their prefixes; it creates no paths.
pub(super) fn reaches(aliases: &[(String, String)], source: &str, targets: &BTreeSet<String>) -> bool {
    if targets.is_empty() {
        return false;
    }
    let mut graph = AliasGraph::default();
    graph.add_node();
    let source = graph.path(source);
    let targets: Vec<_> = targets.iter().map(|path| graph.path(path)).collect();
    let equations: Vec<_> = aliases.iter().map(|(left, right)| (graph.path(left), graph.path(right))).collect();
    for (left, right) in equations {
        graph.merge(left, right);
    }
    targets.into_iter().any(|target| graph.find(source) == graph.find(target))
}

#[derive(Default)]
struct AliasGraph {
    parents: Vec<usize>,
    sizes: Vec<usize>,
    fields: Vec<BTreeMap<String, usize>>,
}

impl AliasGraph {
    fn add_node(&mut self) -> usize {
        let id = self.parents.len();
        self.parents.push(id);
        self.sizes.push(1);
        self.fields.push(BTreeMap::new());
        id
    }

    fn path(&mut self, path: &str) -> usize {
        let mut current = 0;
        for component in path.split('.') {
            current = match self.fields[current].get(component).copied() {
                Some(id) => id,
                None => {
                    let next = self.add_node();
                    self.fields[current].insert(component.to_owned(), next);
                    next
                }
            };
        }
        current
    }

    fn find(&mut self, mut node: usize) -> usize {
        while self.parents[node] != node {
            self.parents[node] = self.parents[self.parents[node]];
            node = self.parents[node];
        }
        node
    }

    fn merge(&mut self, left: usize, right: usize) {
        let mut pending = vec![(left, right)];
        while let Some((left, right)) = pending.pop() {
            let (mut left, mut right) = (self.find(left), self.find(right));
            if left == right {
                continue;
            }
            if self.sizes[left] < self.sizes[right] {
                std::mem::swap(&mut left, &mut right);
            }
            self.parents[right] = left;
            self.sizes[left] += self.sizes[right];
            self.merge_fields(left, right, &mut pending);
        }
    }

    fn merge_fields(&mut self, left: usize, right: usize, pending: &mut Vec<(usize, usize)>) {
        // Union by size bounds every field's moves; matching applications are queued once.
        for (field, target) in std::mem::take(&mut self.fields[right]) {
            if let Some(previous) = self.fields[left].get(&field) {
                pending.push((*previous, target));
            } else {
                self.fields[left].insert(field, target);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use cucumber::{given, then, when};

    type Equations = Vec<(String, String)>;

    #[given(regex = r"^receiver aliases are (.+)$")]
    fn aliases(world: &mut crate::World, assignments: String) {
        let equations: Equations = assignments
            .split(", ")
            .filter(|s| *s != "absent")
            .map(|s| {
                let (left, right) = s.split_once('=').unwrap();
                (left.to_owned(), right.to_owned())
            })
            .collect();
        world.put(equations);
    }

    fn path(value: String) -> String {
        if value == "deep" { format!("x{}", ".field".repeat(4096)) } else { value }
    }

    #[when(regex = r"^receiver alias lookup compares (\S+) with (\S+)$")]
    fn compare(world: &mut crate::World, source: String, target: String) {
        let result = reaches(world.get::<Equations>(), &path(source), &[path(target)].into());
        world.put(result);
    }

    #[then(regex = r"^receiver alias reachability is (true|false)$")]
    fn reachability(world: &mut crate::World, expected: bool) {
        assert_eq!(*world.get::<bool>(), expected);
    }

    fn expansions(path: &str, equations: &[(String, String)]) -> Vec<String> {
        equations
            .iter()
            .flat_map(|(left, right)| [(left, right), (right, left)])
            .filter(|(from, _)| path == from.as_str() || path.starts_with(&format!("{from}.")))
            .map(|(from, to)| format!("{to}{}", &path[from.len()..]))
            .collect()
    }

    fn finite_expansion(source: &str, equations: &[(String, String)]) -> BTreeSet<String> {
        let mut seen: BTreeSet<_> = [source.to_owned()].into();
        let mut pending = vec![source.to_owned()];
        while let Some(path) = pending.pop() {
            pending.extend(expansions(&path, equations).into_iter().filter(|path| seen.insert(path.clone())));
        }
        seen
    }

    #[when(regex = r"^receiver aliases expand from (\S+)$")]
    fn expand(world: &mut crate::World, source: String) {
        let expanded = finite_expansion(&source, world.get::<Equations>());
        world.put((source, expanded));
    }

    #[then("receiver alias lookup matches explicit expansion including absent paths")]
    fn equivalence(world: &mut crate::World) {
        let equations = world.get::<Equations>();
        let (source, expanded) = world.get::<(String, BTreeSet<String>)>();
        let targets: BTreeSet<_> = expanded.iter().cloned().chain(["absent".into(), "rooted.child".into()]).collect();
        for target in targets {
            assert_eq!(
                reaches(equations, source, &[target.clone()].into()),
                expanded.contains(&target),
                "{source} -> {target}: {equations:?}"
            );
        }
    }
}
