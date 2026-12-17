// Solitaire Workbench by Marlin Eller
(() => {
// hitormiss.js: Hit or Miss, also called Treize. Deal the deck one card at a time, counting ace, two, three ... king, ace again.
// A card that matches the count is a hit and is discarded. When the deck runs out, turn the rest over and deal again,
// counting on from where you were. Won when every card is a hit; lost when the remaining cards go through twice in a row
// without a hit. No decisions at all: like Clock, this game tests the plumbing, and is a loop over a deck.
// Written on the bottom of the library only.

function stock(t)  { return place(t, 'stock'); }
function waste(t)  { return place(t, 'waste'); }
function hits(t)   { return place(t, 'hits'); }

function newHitOrMiss(seed) { const t = Table(seed); singleDeck(t, shuffled(addPlace(t, 'stock'))); addPlace(t, 'waste'); addPlace(t, 'hits');
  Object.assign(t, { count: 1, passes: 1, dry: 0, hitThisPass: false, over: false, won: false, last: null }); return t; }

// ---- One step: say the count, turn a card ----
function step(t)      { if (t.over) return; dealUp(stock(t), waste(t)); const c = topOf(waste(t)), hit = c.rank === t.count;
  t.last = (hit ? 'Hit: the ' : 'Miss: the ') + label(c) + ' on “' + rankName(t.count) + '”.';
  if (hit) { move([c], hits(t)); t.hitThisPass = true; } t.count = t.count % 13 + 1; t.plays++;
  if (size(hits(t)) === 52) Object.assign(t, { over: true, won: true }); else if (isEmpty(stock(t))) endPass(t); }
function endPass(t)   { t.dry = t.hitThisPass ? 0 : t.dry + 1; t.hitThisPass = false;
  if (t.dry === 2) { t.over = true; return; }
  stock(t).shuffled = false; while (!isEmpty(waste(t))) { const c = topOf(waste(t)); move([c], stock(t)); faceDown(c); } t.passes++; }   // turned over, not shuffled: "recollected and redealt"

register({
  id: 'hitormiss', title: 'Hit or Miss', eyebrow: 'Waypoint · a loop over a deck',
  intro: 'Turn the cards one at a time, counting ace, two, three up to king, then ace again. A card that comes up on its own count is a hit and is thrown out. When the deck runs out, turn it over and go on counting. Won when every card is a hit; lost when the cards go through twice in a row without one.',
  hint: 'There are no decisions: tap the board to turn, or play to the end.',
  viewBox: [700, 380],
  layout: { stock: { x: 70, y: 110, dx: 0.3, dy: -0.3 }, waste: { x: 190, y: 110, dx: 0, dy: 0 }, hits: { x: 60, y: 290, dx: 11, dy: 0 } },
  labels: t => `<text class="tag" x="70" y="40">DECK</text><text class="tag" x="190" y="40">TURNED</text><text class="tag" x="60" y="240">HITS</text>` +
               `<text class="hour" x="420" y="100">${t.over ? (t.won ? 'Won' : 'Lost') : '“' + rankName(t.count) + '”'}</text><text class="tag" x="420" y="140">${t.over ? '' : 'NEXT COUNT'}</text>`,
  newGame: newHitOrMiss, click: t => step(t), space: step,
  buttons: [{ label: 'Turn next card', run: step, enabled: t => !t.over, primary: true }, { label: 'Play to the end', run: step, enabled: t => !t.over, repeat: true }],
  message: t => t.over ? (t.won ? `Won: all 52 hit, in ${t.passes} passes.` : `Lost: two passes in a row without a hit, ${52 - size(hits(t))} cards left.`) : t.last || 'Say “ace” and turn the first card.',
  finished: t => t.over,
  emptyStats: () => ({ played: 0, won: 0 }), record: (t, s) => { s.played++; if (t.won) s.won++; },
  counts: (t, s) => [[size(hits(t)), 'Hits of 52'], [t.passes, 'Pass'], [s.played, 'Deals finished'], [s.won, 'Deals won']],
  test: { step }
});
})();
