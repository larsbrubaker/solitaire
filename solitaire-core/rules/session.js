// Each collection owns its tables. Switching games preserves the deal and undo stack.
const tables = new Map();
let active, history = {};
function startTable(d, seed, opts) {
  const t = d.newGame(seed, opts);
  t.opts = opts;
  if (d.opening) d.opening(t);
  active = {d, t, undo: [], recorded: false};
  tables.set(d.id, active);
  history[d.id] = opts;
}
function actOnTable(run) {
  const {t, undo} = active, before = t.moves, snap = snapshot(t);
  run(t);
  if (before !== t.moves) undo.push(snap);
  t.journal.length = 0;
}
function boardView() {
  const {d, t, undo} = active;
  const layout = liveLayout(t,d.layout,d.viewBox), marks = d.marks(t);
  const cards = [], rings = [];
  for (const [name, at] of Object.entries(layout)) {
    const p = place(t,name), xy = positions(p,at), angle = at.turned ? 90 : 0;
    if (!at.noSlot) cards.push([at.x,at.y,angle,0,0]);
    p.cards.forEach((c,i) => {
      const [x,y,tilt] = xy[i], next = xy[i+1];
      if (next && x === next[0] && y === next[1] && !at.scatter) return;
      cards.push([x,y,tilt || angle,c.up ? c.rank : -1,'SHDC'.indexOf(c.suit)]);
    });
    const [x,y] = lastXY(xy,at);
    for (const m of [].concat(marks[name] || [])) {
      const [a,b] = (!angle && xy[p.cards.indexOf(m.card)]) || [x,y];
      rings.push([a,b,x,y,angle,m.cls || m]);
    }
  }
  const labels = d.scoreLabels ? d.scoreLabels(t) : Array.from((d.labels ? d.labels(t) : '').matchAll(/<text[^>]* x="([^"]+)" y="([^"]+)"[^>]*>([^<]*)<\/text>/g),
    m => [+m[1],+m[2],m[3],m[0].includes('anchor: start')]);
  const options = (d.options || []).map(o => o.label + ' ' + o.choices.find(c => c[1] === t.opts[o.id])[0]);
  const key = [d.id, ...Object.values(t.opts)].join('/');
  const stats = history[key + '/stats'] ||= d.emptyStats();
  const done = !!d.finished(t);
  if (done && !active.recorded) {
    d.record(t,stats);
    active.recorded = true;
  }
  return {title:d.title, rules:[d.intro,d.hint].join(' '), seed:dealId(t.seed), options, cards, rings, labels,
    size:d.viewBox, undo:undo.length, done, message:d.message(t) || '',
    counts:d.counts(t,stats).map(([n,l]) => n+' '+l).join('   '),
    buttons:d.buttons.map(b => [b.label,!!b.enabled(t)])};
}
function dispatch(payload) {
  const [op,arg,y] = JSON.parse(payload);
  if (op === 'list') {
    history = arg || {};
    return JSON.stringify(Object.values(GAMES).map(d => [d.id,d.title]));
  }
  if (op === 'open') {
    const d = GAMES[arg];
    if (tables.has(arg)) active = tables.get(arg);
    else startTable(d,y,Object.fromEntries((d.options || []).map(o =>
      [o.id,o.choices.some(c => c[1] === history[arg]?.[o.id]) ? history[arg][o.id] : o.value])));
  } else {
    const {d,t,undo} = active;
    switch (op) {
      case 'code': {
        const seed = seedOf(arg);
        if (seed !== null) startTable(d,seed,{...t.opts});
        break;
      }
      case 'new': startTable(d,arg ?? t.seed,{...t.opts}); break;
      case 'option': {
        const o = d.options[arg], i = o.choices.findIndex(c => c[1] === t.opts[o.id]);
        startTable(d,t.seed,{...t.opts,[o.id]:o.choices[(i+1)%o.choices.length][1]});
        break;
      }
      case 'click': {
        const hit = hitTest(t,liveLayout(t,d.layout,d.viewBox),arg,y);
        actOnTable(g => d.click(g,hit.place,hit.card));
        break;
      }
      case 'undo': if (undo.length) restore(t,undo.pop()); break;
      case 'space': if (d.space) actOnTable(d.space); break;
      case 'button': {
        const b = d.buttons[arg];
        for (let i=0; i<256 && b.enabled(t); i++) {
          actOnTable(b.run);
          if (!b.repeat || d.finished(t)) break;
        }
        break;
      }
      case 'save': return JSON.stringify(history);
    }
  }
  return JSON.stringify(boardView());
}
