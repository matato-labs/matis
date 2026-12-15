// Exercise the same JavaScript modules that the offline HTML embeds.
import { layout, route } from '../../src/matis/cli/graph_html/layout.js';
import { Projection, measurementRows } from '../../src/matis/cli/graph_html/projection.js';

const [operation, input] = process.argv.slice(2);
const data = JSON.parse(input);

function diagram({ labels, edges, arrows, reverse }) {
  const items = labels.map((label, id) => ({ id, label }));
  const links = edges.map(([from, to]) => ({ from, to }));
  const grid = layout({ items: reverse ? items.reverse() : items, links });
  const path = ([from, to]) => route(grid.positions.get(from), grid.positions.get(to), grid);
  return { positions: [...grid.positions], paths: arrows.map(path) };
}

function project({ nodes, edges, focus }) {
  const graph = new Projection({ nodes, edges });
  return { ...graph.project(focus), trail: graph.trail(2) };
}

const operations = { diagram, project, measurementRows };
console.log(JSON.stringify(operations[operation](data)));
