const viewport = $('#viewport');
const world = $('#world');
let zoom = 1, left = 0, topOffset = 0, dragging;
let bounds;
world.style.setProperty('--card-width', `${cardWidth}px`);
world.style.setProperty('--card-height', `${cardHeight}px`);

function svg(tag, attributes) {
  const element = document.createElementNS('http://www.w3.org/2000/svg', tag);
  for (const [name, value] of Object.entries(attributes)) element.setAttribute(name, value);
  return element;
}
function drawLinks(links) {
  const layer = $('#links g');
  layer.replaceChildren();
  for (const link of links) {
    const d = route(bounds.positions.get(link.from), bounds.positions.get(link.to), bounds);
    const path = svg('path', { d });
    path.onclick = () => select(link.from);
    layer.append(path);
    link.element = path;
  }
}
function transform() {
  world.style.transform = `translate(${left}px, ${topOffset}px) scale(${zoom})`;
  const gap = 24 * zoom;
  viewport.style.setProperty('--dot', `${zoom}px`);
  viewport.style.backgroundSize = `${gap}px ${gap}px`;
  viewport.style.backgroundPosition = `${left - gap / 2}px ${topOffset - gap / 2}px`;
  $('#plus').disabled = zoom >= 1.6;
  $('#minus').disabled = zoom <= .03;
}
function fit() {
  const width = viewport.clientWidth, height = viewport.clientHeight;
  const padding = Math.min(72, width / 5, height / 5);
  zoom = Math.max(.03, Math.min(1.6, (width - 2 * padding) / bounds.width, (height - 2 * padding) / bounds.height));
  left = width / 2 - (bounds.width / 2 + bounds.margin) * zoom;
  topOffset = height / 2 - (bounds.height / 2 + bounds.margin) * zoom;
  transform();
}
function scaleBy(amount, x = viewport.clientWidth / 2, y = viewport.clientHeight / 2) {
  const next = Math.min(1.6, Math.max(.03, zoom * amount));
  left = x - (x - left) * next / zoom;
  topOffset = y - (y - topOffset) * next / zoom;
  zoom = next;
  transform();
}
function reveal(position, center = false) {
  const x = left + position.x * zoom, y = topOffset + position.y * zoom;
  const visible = x >= 0 && y >= 0 && x + cardWidth * zoom <= viewport.clientWidth && y + cardHeight * zoom <= viewport.clientHeight;
  if (!center && visible && zoom >= .65) return;
  zoom = center ? 1 : Math.max(zoom, 1);
  left = viewport.clientWidth / 2 - (position.x + cardWidth / 2) * zoom;
  topOffset = viewport.clientHeight / 2 - (position.y + cardHeight / 2) * zoom;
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
  if (event.target.closest('.node, #links path')) return;
  viewport.setPointerCapture(event.pointerId);
  dragging = { x: event.clientX - left, y: event.clientY - topOffset, moved: false };
};
viewport.onpointermove = event => {
  if (!dragging) return;
  dragging.moved = true;
  left = event.clientX - dragging.x;
  topOffset = event.clientY - dragging.y;
  transform();
};
viewport.onpointerup = () => {
  if (dragging && !dragging.moved && selected != null) select(null);
};
viewport.onlostpointercapture = () => { dragging = null; };
new ResizeObserver(fit).observe(viewport);
