// Solitaire Workbench by Marlin Eller
(() => {
// concentration.js: Concentration, also called Memory or Pelmanism. All 52 cards face down in four rows of thirteen.
// Turn up two. Same rank and same colour is a pair: it is taken. Otherwise the next click turns them back down.
// New here: cards that turn back face down, and a game state that is nothing but which cards are face up.
// Written on the bottom of the library only.

const COLS = 13, ROWS = 4;
function spots(t)        { return t.spots; }
function taken(t)        { return place(t, 'taken'); }

// ---- Deal: one card face down on each of 52 spots ----
function newConcentration(seed) { const t = Table(seed), deck = shuffled(addPlace(t, 'deck')); t.spots = addKind(t, 'spot', COLS * ROWS); addPlace(t, 'taken'); t.turns = 0;
  singleDeck(t, deck); t.spots.forEach(p => deal(deck, p)); return t; }

// ---- Play ----
function showing(t)      { return spots(t).filter(p => !isEmpty(p) && topOf(p).up).map(topOf); }
function pair(a, b)      { return a.rank === b.rank && isRed(a) === isRed(b); }   // "same rank and colour": 26 pairs in a deck
function click(t, p, c)  { t.note = null; if (!c || p.kind !== 'spot' || c.up) return;
  const up = showing(t); if (up.length === 2) up.forEach(faceDown);                // the last two did not pair: they turn back
  faceUp(c); t.plays++; const now = showing(t); if (now.length < 2) return;
  t.turns++; if (pair(now[0], now[1])) { now.forEach(x => move([x], taken(t))); t.note = `A pair: ${label(now[0])} and ${label(now[1])}.`; } else t.note = 'No pair. Click another card to turn them back.'; }

// ---- Layout: four rows of thirteen; taken pairs fan along the bottom ----
function layout()        { const L = { taken: { x: 52, y: 420, dx: 12, dy: 0 } }; for (let i = 0; i < COLS * ROWS; i++) L['spot' + i] = { x: 46 + (i % COLS) * 58, y: 56 + Math.floor(i / COLS) * 82, dx: 0, dy: 0 }; return L; }

register({
  id: 'concentration', title: 'Concentration', eyebrow: 'Waypoint · cards that turn back',
  intro: 'All 52 cards lie face down. Turn up two. If they are the same rank and the same colour, they are a pair and are taken. If not, remember them: the next click turns them back down. Take all 26 pairs in as few turns as you can.',
  hint: 'A turn is two cards. A perfect memory still needs luck: about 40 turns is good.',
  viewBox: [776, 480], layout: layout(),
  newGame: newConcentration, click,
  message: t => size(taken(t)) === 52 ? `All 26 pairs in ${t.turns} turns.` : t.note || 'Click a card to turn it up, then another.',
  finished: t => size(taken(t)) === 52,
  emptyStats: () => ({ won: 0, best: null }), record: (t, s) => { s.won++; if (s.best === null || t.turns < s.best) s.best = t.turns; },
  counts: (t, s) => [[size(taken(t)) / 2, 'Pairs taken of 26'], [t.turns, 'Turns'], [s.won, 'Games finished'], [s.best === null ? '–' : s.best, 'Fewest turns']],
  test: { clicks: t => spots(t).filter(p => !isEmpty(p) && !topOf(p).up).map(p => [p, topOf(p)]) }
});
})();
