const viewport = $('#viewport');
const world = $('#world');
const cardWidth = 212, cardHeight = 88;
let zoom = 1, left = 0, topOffset = 0, dragging;
let bounds = { width: 1, height: 1 };

// Layer sources above dependencies. Break cycles in stable display order.
function rowsFor({ items, links }) {
  const pending = new Map(items.map(item => [item.id, 0]));
  const outgoing = new Map(items.map(item => [item.id, []]));
  for (const { from, to } of links) {
    pending.set(to, pending.get(to) + 1);
    outgoing.get(from).push(to);
  }
  const rows = [];
  const columns = Math.max(2, Math.ceil(Math.sqrt(items.length * .85)));
  let ready = items.filter(item => !pending.get(item.id)).map(item => item.id);
  while (pending.size) {
    if (!ready.length) ready.push(pending.keys().next().value);
    forEachRow(ready, columns, rows);
    ready = nextLayer(ready, pending, outgoing);
  }
  return rows;
}
function forEachRow(ids, columns, rows) {
  for (let i = 0; i < ids.length; i += columns) rows.push(ids.slice(i, i + columns));
}
function nextLayer(ready, pending, outgoing) {
  const next = [];
  for (const id of ready) {
    pending.delete(id);
    release(outgoing.get(id), pending, next);
  }
  return next;
}
function release(targets, pending, next) {
  for (const id of targets) {
    if (!pending.has(id)) continue;
    pending.set(id, pending.get(id) - 1);
    if (pending.get(id) === 0) next.push(id);
  }
}
function layout(view) {
  const rows = rowsFor(view);
  const width = rows.reduce((max, row) => Math.max(max, row.length), 1) * 274;
  bounds = { width: width + 60, height: Math.max(1, rows.length) * 160 };
  const positions = new Map();
  rows.forEach((row, i) => row.forEach((id, j) => positions.set(id, {
    x: (bounds.width - (row.length - 1) * 274) / 2 + j * 274,
    y: i * 160 + 80,
  })));
  return positions;
}
function route(a, b, index) {
  const gap = (index % 5 - 2) * 5;
  const x = (a.x + b.x) / 2;
  if (b.y === a.y && Math.abs(a.x - b.x) === 274) {
    const step = Math.sign(b.x - a.x) * cardWidth / 2;
    return { d: `M${a.x + step} ${a.y + gap}H${b.x - step}`, x, y: a.y + gap };
  }
  if (b.y === a.y + 160) {
    const y = a.y + 80 + gap;
    return { d: `M${a.x} ${a.y + 44}V${y}H${b.x}V${b.y - 44}`, x, y };
  }
  const side = a.x <= bounds.width / 2 ? 18 + gap : bounds.width - 18 + gap;
  const exit = a.y - 63 + gap;
  const enter = b.y + (a.y > b.y ? 65 : -65) + gap;
  const end = b.y + (a.y > b.y ? 44 : -44);
  return { d: `M${a.x} ${a.y - 44}V${exit}H${side}V${enter}H${b.x}V${end}`, x: (side + b.x) / 2, y: enter };
}
function svg(tag, attributes) {
  const element = document.createElementNS('http://www.w3.org/2000/svg', tag);
  for (const [name, value] of Object.entries(attributes)) element.setAttribute(name, value);
  return element;
}
function drawLinks(links, positions) {
  const layer = $('#links g');
  layer.replaceChildren();
  links.forEach((link, index) => {
    const { d, x, y } = route(positions.get(link.from), positions.get(link.to), index);
    const group = svg('g', {});
    group.append(svg('path', { d, 'marker-end': 'url(#tip)' }));
    if (link.count > 1) {
      const label = svg('text', { x, y: y + 4 });
      label.textContent = link.count;
      group.append(label);
    }
    layer.append(group);
    link.element = group;
  });
}
function transform() {
  world.style.transform = `translate(${left}px, ${topOffset}px) scale(${zoom})`;
  $('#scale').textContent = `${Math.round(zoom * 100)}%`;
}
function fit() {
  zoom = Math.min(1.25, viewport.clientWidth / bounds.width, Math.max(1, viewport.clientHeight - 62) / bounds.height);
  left = (viewport.clientWidth - bounds.width * zoom) / 2;
  topOffset = (viewport.clientHeight - 52 - bounds.height * zoom) / 2;
  transform();
}
function scaleBy(amount, x = viewport.clientWidth / 2, y = viewport.clientHeight / 2) {
  const next = Math.min(3, Math.max(.01, zoom * amount));
  left = x - (x - left) * next / zoom;
  topOffset = y - (y - topOffset) * next / zoom;
  zoom = next;
  transform();
}
function reveal(position) {
  const x = left + position.x * zoom, y = topOffset + position.y * zoom;
  if (zoom >= .65 && x > 110 && x < viewport.clientWidth - 110 && y > 45 && y < viewport.clientHeight - 95) return;
  zoom = Math.max(zoom, .95);
  left = viewport.clientWidth / 2 - position.x * zoom;
  topOffset = viewport.clientHeight / 2 - position.y * zoom - 24;
  transform();
}
$('#fit').onclick = fit;
$('#plus').onclick = () => scaleBy(1.25);
$('#minus').onclick = () => scaleBy(.8);
viewport.onwheel = event => {
  event.preventDefault();
  const box = viewport.getBoundingClientRect();
  scaleBy(event.deltaY < 0 ? 1.12 : 1 / 1.12, event.clientX - box.left, event.clientY - box.top);
};
viewport.onpointerdown = event => {
  if (event.target.closest('button')) return;
  viewport.setPointerCapture(event.pointerId);
  dragging = { x: event.clientX - left, y: event.clientY - topOffset };
};
viewport.onpointermove = event => {
  if (!dragging) return;
  left = event.clientX - dragging.x;
  topOffset = event.clientY - dragging.y;
  transform();
};
viewport.onlostpointercapture = () => { dragging = null; };
new ResizeObserver(fit).observe(viewport);
