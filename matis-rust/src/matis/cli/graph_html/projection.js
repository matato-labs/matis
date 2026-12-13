const labels = {
  lineCount: 'Lines', parameterCount: 'Parameters', functionCount: 'Functions',
  measuredFunctionCount: 'Measured functions', weightedComplexitySum: 'Total weighted complexity',
  cyclomaticComplexity: 'Cyclomatic complexity', weightedComplexity: 'Weighted complexity',
  nestedDecisionPenalty: 'Nesting penalty', nestedLoops: 'Nested loops',
  nestedTryCatches: 'Nested try/catch', maxDecisionDepth: 'Decision depth',
  fanIn: 'Fan-in', fanOut: 'Fan-out', transitiveChangeImpact: 'Change impact', instability: 'Instability',
};

export function measurementRows(measurements) {
  return Object.entries(labels)
    .filter(([key]) => Object.hasOwn(measurements, key))
    .map(([key, label]) => {
      const value = measurements[key];
      return [label, value == null ? 'N/A' : +value.toFixed(3)];
    });
}

// The exported data has numeric node IDs. Parent and edge lookups never use
// repository-controlled strings as object keys.
export class Projection {
  constructor({ nodes, edges }) {
    this.nodes = nodes.map((node, id) => ({
      ...node, id, children: [], level: node.level === 'module' ? 'folder' : node.level,
    }));
    this.roots = [];
    for (const node of this.nodes) {
      (this.nodes[node.parent]?.children ?? this.roots).push(node.id);
    }
    this.edges = edges;
  }

  trail(id) {
    const path = [];
    while (id != null) {
      path.push(id);
      id = this.nodes[id].parent;
    }
    return path.reverse();
  }

  compact(id) {
    const parts = [this.nodes[id].name];
    while (this.nodes[id].level === 'folder' && this.nodes[id].children.length === 1) {
      const child = this.nodes[id].children[0];
      if (this.nodes[child].level !== 'folder') break;
      id = child;
      parts.push(this.nodes[id].name);
    }
    return { id, label: parts.join('/') };
  }

  // Only local sources introduce outside targets. Never recurse through a boundary.
  project(scope) {
    const children = this.nodes[scope]?.children ?? this.roots;
    const local = new Map(children.map(id => [id, this.compact(id)]));
    const path = this.trail(scope);
    const file = this.nodes[scope]?.level === 'file';
    const outside = new Map();
    const groups = new Map();
    const owners = new Map();
    const owner = id => {
      if (!owners.has(id)) owners.set(id, local.get(this.trail(id)[path.length]));
      return owners.get(id);
    };
    const boundary = id => {
      const chain = this.trail(id);
      if (file && chain.includes(scope)) return null;
      const target = file ? id : chain.find((part, i) => part !== path[i]);
      if (target == null) return null;
      if (!outside.has(target)) outside.set(target, { ...this.compact(target), outside: true });
      return outside.get(target);
    };
    for (const [from, to, kind, count] of this.edges) {
      const source = owner(from);
      if (!source) continue;
      const target = owner(to) ?? boundary(to);
      if (!target || source.id === target.id) continue;
      const key = `${source.id}:${target.id}`;
      const link = groups.get(key) ?? { from: source.id, to: target.id, count: 0, kinds: {} };
      link.count += count;
      link.kinds[kind] = (link.kinds[kind] ?? 0) + count;
      groups.set(key, link);
    }
    const order = (a,b) => a.label.localeCompare(b.label, 'en') || a.id - b.id;
    const items = [...local.values()].sort(order).concat([...outside.values()].sort(order));
    return { items, links: [...groups.values()] };
  }
}
