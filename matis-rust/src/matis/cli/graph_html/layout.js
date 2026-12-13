// Keep the dashboard grid: first breadth-first rank, then alphabetical columns.
export const cardWidth = 220, cardHeight = 78;
const columnGap = 52, rowGap = 40, margin = 32;

function ranksFor(items, links) {
  const outgoing = new Map(items.map(item => [item.id, []]));
  const incoming = new Set();
  for (const { from, to } of links) {
    if (!outgoing.has(from) || !outgoing.has(to)) continue;
    outgoing.get(from).push(to);
    incoming.add(to);
  }
  const ranks = new Map();
  const queue = [];
  function enqueue(id, rank) {
    if (ranks.has(id)) return;
    ranks.set(id, rank);
    queue.push(id);
  }
  for (const { id } of items) {
    if (!incoming.has(id)) enqueue(id, 0);
  }
  let cursor = 0;
  function visit() {
    while (cursor < queue.length) {
      const id = queue[cursor++];
      const rank = ranks.get(id) + 1;
      outgoing.get(id).forEach(target => enqueue(target, rank));
    }
  }
  visit();
  // Components without a root (cycles) start at their first sorted node.
  for (const { id } of items) {
    if (ranks.has(id)) continue;
    enqueue(id, 0);
    visit();
  }
  return ranks;
}

export function layout({ items, links }) {
  const sorted = [...items].sort((a, b) => a.label.localeCompare(b.label, 'en') || a.id - b.id);
  const ranks = ranksFor(sorted, links);
  const columns = [];
  const positions = new Map();
  let width = cardWidth;
  for (const { id } of sorted) {
    const rank = ranks.get(id);
    const column = columns[rank] ?? 0;
    columns[rank] = column + 1;
    const x = margin + column * (cardWidth + columnGap);
    const y = margin + rank * (cardHeight + rowGap);
    width = Math.max(width, x - margin + cardWidth);
    positions.set(id, { x, y });
  }
  const height = cardHeight + Math.max(0, columns.length - 1) * (cardHeight + rowGap);
  return { positions, width, height, margin };
}

// The grid has no missing ranks or columns. Every link in a gap uses its
// midpoint, irrespective of edge order. Allow 40px for the outer turns.
export function route(source, target, bounds) {
  const sx = source.x + cardWidth / 2, tx = target.x + cardWidth / 2;
  const bottom = source.y + cardHeight;
  const below = bottom + (bottom === bounds.margin + bounds.height ? 40 : rowGap / 2);
  const before = target.x - (target.x === bounds.margin ? 40 : columnGap / 2);
  const middle = target.y + cardHeight / 2;
  if (target.y > source.y) {
    const above = target.y - rowGap / 2;
    const turn = below === above ? '' : `H${before}V${above}`;
    return `M${sx} ${bottom}V${below}${turn}H${tx}V${target.y}`;
  }
  if (target.y === source.y && target.x > source.x) {
    const right = source.x + cardWidth;
    const after = right + columnGap / 2;
    const turn = after === before ? '' : `H${after}V${below}H${before}V${middle}`;
    return `M${right} ${middle}${turn}H${target.x}`;
  }
  return `M${sx} ${bottom}V${below}H${before}V${middle}H${target.x}`;
}
