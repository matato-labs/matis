import test from 'node:test';
import { layout, route } from '../../../src/matis/cli/graph_html/layout.js';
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

test('shared dependencies stay on their first rank, with stable roots for cycles and isolated nodes', () => {
  const items = ['a', 'b', 'c', 'd', 'e', 'isolated'].map((label, id) => ({ id, label }));
  const links = [[0, 1], [1, 2], [0, 2], [3, 4], [4, 3]].map(([from, to]) => ({ from, to }));
  const { positions } = layout({ items: items.reverse(), links });
  assert.deepEqual([...positions], [
    [0, { x: 32, y: 32 }], [1, { x: 32, y: 150 }], [2, { x: 304, y: 150 }],
    [3, { x: 304, y: 32 }], [4, { x: 576, y: 150 }], [5, { x: 576, y: 32 }],
  ]);
});

test('arrows use shared gap midpoints and enter from the top or left, never through an intervening card', () => {
  const items = ['a', 'b', 'c', 'd', 'e', 'f'].map((label, id) => ({ id, label }));
  const links = [[0, 3], [0, 4], [4, 5]].map(([from, to]) => ({ from, to }));
  const grid = layout({ items, links });
  const path = (from, to) => route(grid.positions.get(from), grid.positions.get(to), grid);
  assert.equal(path(0, 4), 'M142 110V130H414V150');
  assert.equal(path(0, 5), 'M142 110V130H-8V248H142V268');
  assert.equal(path(5, 0), 'M142 346V386H-8V71H32');
  assert.equal(path(0, 1), 'M252 71H304');
  assert.equal(path(0, 2), 'M252 71H278V130H550V71H576');
  assert.equal(path(2, 1), 'M686 110V130H278V71H304');
});

test('show nested try/catch counts when the analyzer supplies them', () => {
  assert.deepEqual(measurementRows({ nestedTryCatches: 2 }), [['Nested try/catch', 2]]);
  assert.deepEqual(measurementRows({ nestedTryCatches: 0 }), [['Nested try/catch', 0]]);
  assert.deepEqual(measurementRows({}), []);
});
