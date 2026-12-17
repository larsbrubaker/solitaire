// Solitaire Workbench by Marlin Eller
(() => {
// pickup.js: 52 Pickup, the older sibling's joke. "Want to learn a new card game?" Toss the deck in the air: "OK, pick 'em all up."
// Written on the bottom of the library only: a seeded deck, places, the one mutator, drawing and clicking. No script words.
// The toss is a deal: every card is dealt face up from a shuffled deck to the floor, and lands where the random numbers say.
// The floor is loose, a heap rather than a pile: any card on it may be taken, not just the last one to land.

const ORDER = ['S', 'H', 'D', 'C'];                  // in order: spades, hearts, diamonds, clubs, each ace to king
function floor(t) { return place(t, 'floor'); }
function hand(t)  { return place(t, 'hand'); }

// ---- The toss ----
function newPickup(seed, o) { const t = Table(seed); t.inOrder = !!o && o.order === 'order';
  const deck = shuffled(addPlace(t, 'deck')); addPlace(t, 'floor').loose = true; addPlace(t, 'hand');
  singleDeck(t, deck); t.spots = new Map(); while (!isEmpty(deck)) toss(t, deck); return t; }
function toss(t, deck)    { dealUp(deck, floor(t)); t.spots.set(topOf(floor(t)), landing(t.rng)); }
function landing(rng)     { return [50 + rng.int(660), 55 + rng.int(330), rng.int(71) - 35]; }   // x, y and a tilt of up to 35 degrees either way

// ---- Picking up ----
function click(t, p, c)   { t.note = null; if (!c || p !== floor(t)) return; t.inOrder && !isNext(t, c) ? t.note = `Not that one: the next card is the ${label(next(t))}.` : move([c], hand(t)); }
function next(t)          { const k = size(hand(t)), r = k % 13 + 1, s = ORDER[Math.floor(k / 13)]; return floor(t).cards.find(c => c.rank === r && c.suit === s); }
function isNext(t, c)     { return c === next(t); }

// ---- Words ----
function message(t)       { return isEmpty(floor(t)) ? 'All 52 picked up. Now you know the game.' : t.note || (t.inOrder ? `Pick up the ${label(next(t))}.` : 'Pick them all up.'); }

register({
  id: 'pickup', title: '52 Pickup', eyebrow: 'Waypoint · a toss, then clicks',
  intro: '“Want to learn a new card game? It’s called 52 Pickup.” The deck goes up in the air and lands all over the table. Click cards to pick them up. In order, they must come up spades, hearts, diamonds, clubs, each from ace to king.',
  hint: 'Each deal id is one particular mess: type it again and the cards land in the same places.',
  options: [{ id: 'order', label: 'Pick up', choices: [['In any order', 'any'], ['In order: ♠ ♥ ♦ ♣, ace to king', 'order']], value: 'any' }],
  viewBox: [760, 560],
  layout: { floor: { x: 380, y: 220, dx: 0, dy: 0, scatter: true, noSlot: true }, hand: { x: 60, y: 490, dx: 11, dy: 0 } },
  labels: () => '<text class="tag" x="60" y="440">HAND</text>',
  newGame: newPickup, click, message,
  finished: t => isEmpty(floor(t)),
  emptyStats: () => ({ done: 0 }), record: (t, s) => { s.done++; },
  counts: (t, s) => [[size(floor(t)), 'Cards on the floor'], [size(hand(t)), 'Cards in your hand'], [s.done, 'Messes cleaned up']],
  test: { clicks: t => floor(t).cards.map(c => [floor(t), c]) }
});
})();
