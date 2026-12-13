const graph = JSON.parse($('#graph-data').textContent);
const projection = new Projection(graph);
const nodes = projection.nodes;
let view, positions, selected;
const search = $('input');
const details = $('#details');
document.title = `${graph.name} · Matis`;

function el(tag, text = '', className = '') {
  const element = document.createElement(tag);
  element.textContent = text;
  element.className = className;
  return element;
}
function button(text, action, label) {
  const result = el('button', text);
  result.onclick = action;
  if (label) result.setAttribute('aria-label', label);
  return result;
}
function icon(id) {
  const image = svg('svg', { 'aria-hidden': 'true' });
  image.append(svg('use', { href: '#' + id }));
  return image;
}
function locationOf(node) {
  return node.path + (node.line ? ':' + node.line : '');
}
function actionFor(item) {
  const node = nodes[item.id];
  if (node.level === 'callable') return item.outside ? 'Go to function' : null;
  return 'Explore ' + node.level;
}
function explore(id) {
  if (nodes[id].level === 'callable') navigate(nodes[id].parent, id);
  else navigate(id);
}
function card(item) {
  const { id, label, outside } = item;
  const node = nodes[id];
  const box = el('div', '', outside ? 'node outside' : 'node');
  const point = positions.get(id);
  box.style.left = `${point.x - cardWidth / 2}px`;
  box.style.top = `${point.y - cardHeight / 2}px`;
  box.title = locationOf(node);
  const pick = button('', () => select(id), `Inspect ${locationOf(node)} ${label}`);
  pick.append(icon(node.level), el('b', label));
  pick.onfocus = () => reveal(point);
  box.append(pick);
  const action = actionFor(item);
  const footer = el('div', '', 'footer');
  if (outside) footer.append(el('small', 'Outside scope'));
  if (action) {
    const go = button(outside ? 'Open' : action, () => explore(id), `${action} ${label}`);
    go.append(icon('arrow'));
    footer.append(go);
  } else footer.append(el('small', `${node.kind} · line ${node.line ?? 'unknown'}`));
  box.append(footer);
  item.element = box;
  return box;
}
function list() {
  const term = search.value.trim().toLowerCase();
  const items = $('#items');
  items.replaceChildren();
  for (const item of view.items) {
    const { id, label, outside } = item;
    const path = locationOf(nodes[id]);
    if (!`${label} ${path}`.toLowerCase().includes(term)) continue;
    const row = el('div', '', 'row');
    const pick = button('', () => select(id));
    const copy = el('span', label);
    const subtitle = path === label ? nodes[id].language ?? nodes[id].level : path;
    copy.append(el('small', (outside ? 'Outside scope · ' : '') + subtitle));
    pick.append(icon(nodes[id].level), copy);
    row.append(pick);
    if (actionFor(item)) {
      const go = button('', () => explore(id), `Open ${path}`);
      go.append(icon('arrow'));
      row.append(go);
    }
    items.append(row);
  }
  if (!items.childElementCount) items.append(el('p', term ? 'No matching items.' : 'No items in this scope.'));
}
const labels = {
  lineCount: 'Lines', parameterCount: 'Parameters', functionCount: 'Functions',
  measuredFunctionCount: 'Measured functions', weightedComplexitySum: 'Total weighted complexity',
  cyclomaticComplexity: 'Cyclomatic complexity', weightedComplexity: 'Weighted complexity',
  nestedDecisionPenalty: 'Nesting penalty', nestedLoops: 'Nested loops', maxDecisionDepth: 'Decision depth',
  fanIn: 'Fan-in', fanOut: 'Fan-out', transitiveChangeImpact: 'Change impact', instability: 'Instability',
};
function metrics(node) {
  const table = el('dl');
  for (const [key,label] of Object.entries(labels)) {
    if (!(key in node.metrics)) continue;
    const value = node.metrics[key];
    table.append(el('dt', label), el('dd', value == null ? 'N/A' : +value.toFixed(3)));
  }
  details.append(el('h3', 'Measurements'), table, el('small', 'Dependency metrics include tests and type-only dependencies.'));
}
function connection(link) {
  const outgoing = selected === link.from;
  const id = outgoing ? link.to : link.from;
  const row = button(`${outgoing ? 'Uses' : 'Used by'} ${nodes[id].name}`, () => select(id));
  row.className = 'connection';
  const kinds = Object.entries(link.kinds).map(([kind,n]) => `${n} ${kind.toLowerCase()}`).join(' · ');
  row.append(el('small', `${locationOf(nodes[id])} · ${kinds}`));
  return row;
}
function inspect(item, links) {
  const node = nodes[item.id];
  const back = button('All items', () => select(null));
  back.prepend(icon('arrow'));
  details.replaceChildren(back, el('h2', node.name), el('p', locationOf(node)));
  details.append(el('small', [item.outside && 'Outside scope', node.kind, node.language].filter(Boolean).join(' · ')));
  const action = actionFor(item);
  if (action) details.append(button(action, () => explore(item.id)));
  details.append(el('h3', `Connections · ${links.length}`));
  if (!links.length) details.append(el('p', 'No connections in this view. This does not imply the item is unused.'));
  for (const link of links) details.append(connection(link));
  metrics(node);
  back.focus({ preventScroll: true });
}
function select(id) {
  selected = id;
  const active = view.links.filter(link => link.from === id || link.to === id);
  const related = new Set(active.flatMap(link => [link.from, link.to]));
  for (const item of view.items) {
    item.element.classList.toggle('selected', item.id === id);
    item.element.classList.toggle('dim', id != null && item.id !== id && !related.has(item.id));
  }
  for (const link of view.links) {
    link.element.classList.toggle('dim', id != null && link.from !== id && link.to !== id);
  }
  $('#contents').hidden = id != null;
  details.hidden = id == null;
  $('aside').scrollTop = 0;
  if (id == null) return search.focus({ preventScroll: true });
  reveal(positions.get(id));
  inspect(view.items.find(item => item.id === id), active);
}
function navigate(id, focus = null) {
  selected = null;
  view = projection.project(id);
  positions = layout(view);
  const nav = $('nav');
  nav.replaceChildren(button(graph.name, () => navigate(null)));
  for (const part of projection.trail(id)) nav.append(el('span', '/'), button(nodes[part].name, () => navigate(part)));
  nav.lastChild.setAttribute('aria-current', 'page');
  nav.scrollLeft = nav.scrollWidth;
  const cards = $('#cards');
  cards.replaceChildren();
  for (const item of view.items) cards.append(card(item));
  drawLinks(view.links, positions);
  $('#empty').hidden = !!view.items.length;
  $('#empty').textContent = nodes[id]?.level === 'file' ? 'No functions indexed in this file.' : 'No visible files in this scope.';
  $('#count').textContent = view.items.length;
  $('#contents').hidden = false;
  details.hidden = true;
  $('aside').scrollTop = 0;
  search.value = '';
  list();
  fit();
  if (focus != null) select(focus);
}
search.oninput = list;
document.onkeydown = event => {
  if (event.key === 'Escape' && selected != null) select(null);
};
navigate(null);
