import test from 'node:test';
import assert from 'node:assert/strict';
import { Projection, measurementRows } from '../../../src/matis/cli/graph_html/projection.js';

const graph = new Projection({
  nodes: [
    { name: 'src', level: 'module', parent: null },
    { name: 'orders', level: 'module', parent: 0 },
    { name: 'cart.py', level: 'file', parent: 1 },
    { name: 'total', level: 'callable', parent: 2 },
    { name: 'lib', level: 'module', parent: null },
    { name: 'price.py', level: 'file', parent: 4 },
    { name: 'price', level: 'callable', parent: 5 },
    { name: 'tax.py', level: 'file', parent: null },
    { name: 'readme.py', level: 'file', parent: 1 },
  ],
  edges: [[2, 5, 'IMPORTS', 1], [3, 6, 'CALLS', 2], [6, 7, 'CALLS', 1], [7, 3, 'CALLS', 1]],
});

test('compacted folders preserve the full trail and aggregate directed edges', () => {
  const root = graph.project(null);
  assert.deepEqual(root.items.find(item => item.id === 1), { id: 1, label: 'src/orders' });
  assert.deepEqual(graph.trail(2), [0, 1, 2]);
  assert.deepEqual(root.links[0], { from: 1, to: 4, count: 3, kinds: { IMPORTS: 1, CALLS: 2 } });
});

test('keep disconnected files but do not follow a boundary or show outside callers', () => {
  const folder = graph.project(1);
  assert.deepEqual(folder.items.map(item => item.id), [2, 8, 4]);
  assert.equal(folder.items[2].outside, true);
  assert.equal(folder.links.length, 1);
  const file = graph.project(2);
  assert.deepEqual(file.items, [{ id: 3, label: 'total' }, { id: 6, label: 'price', outside: true }]);
  assert.deepEqual(file.links, [{ from: 3, to: 6, count: 2, kinds: { CALLS: 2 } }]);
  assert.deepEqual(graph.project(8), { items: [], links: [] });
});

test('show nested try/catch counts when the analyzer supplies them', () => {
  assert.deepEqual(measurementRows({ nestedTryCatches: 2 }), [['Nested try/catch', 2]]);
  assert.deepEqual(measurementRows({ nestedTryCatches: 0 }), [['Nested try/catch', 0]]);
  assert.deepEqual(measurementRows({}), []);
});
