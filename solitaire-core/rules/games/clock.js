// Solitaire Workbench by Marlin Eller
(() => {
// clock.js: Clock solitaire, written on cards.js.
// "All cards are dealt face down into 13 piles of four cards each. 12 piles are arranged
// like a clock dial with the 13th pile placed in the middle of the circle."
// Turn the top card of the middle pile, move it under the pile of its rank, turn that
// pile's top card, and so on. Won if the last card turned up is the fourth king.

// ---- Places: each hour has a face-down pile and a face-up pile ----
const HOURS = 13;                                     // hour 13 is the kings' pile
const SCRIPT = script(`
  1 deck shuffled
  13 piles  52 around deal       ( 12 piles round a clock dial, the 13th in the middle )
`);
const downOf = h => 'pile' + (h - 1), doneOf = h => 'done' + h;   // hour h's face-down pile is pile h-1
function hand(t)    { return place(t, 'hand'); }
function down(t, h) { return place(t, downOf(h)); }
function done(t, h) { return place(t, doneOf(h)); }

// ---- Deal ----
function newClock(seed)   { const t = Table(seed); SCRIPT.setup(t); addDone(t); return t; }
function addDone(t)       { for (let h = 1; h <= HOURS; h++) addPlace(t, doneOf(h)); addPlace(t, 'hand'); }   // the face-up piles and the hand stay JS

// ---- Play: every move is forced ----
function step(t)          { if (!t.over) isEmpty(hand(t)) ? turnFrom(t, KING) : playHand(t); }
function playHand(t)      { const c = topOf(hand(t)); move([c], done(t, c.rank)); turnFrom(t, c.rank); }
function turnFrom(t, h)   { isEmpty(down(t, h)) ? finish(t) : turnUp(t, topOf(down(t, h))); }
function turnUp(t, c)     { move([c], hand(t)); faceUp(c); }
function finish(t)        { t.over = true; t.won = countUp(t) === 52; }
function nextSource(t)    { return isEmpty(hand(t)) ? KING : topOf(hand(t)).rank; }
function countUp(t)       { return t.cards.filter(c => c.up).length; }
function kingsUp(t)       { return t.cards.filter(c => c.up && king(c)).length; }

// ---- Layout: a clock face in a 600 x 600 board ----
const LAYOUT = clockLayout();
function clockLayout()    { const L = { hand: { x: 52, y: 52, dx: 0, dy: 0 } }; for (let h = 1; h <= HOURS; h++) addHourLayout(L, h); return L; }
function addHourLayout(L, h) { L[downOf(h)] = downAt(h); L[doneOf(h)] = doneAt(h); }
function downAt(h)        { return h === KING ? { x: 262, y: 300, dx: 1.5, dy: -1.5 } : ring(h, 226, 1.5, -1.5); }
function doneAt(h)        { return h === KING ? { x: 338, y: 295, dx: 0, dy: 5 } : ring(h, 136, 0, 5); }
function ring(h, r, dx, dy) { const a = (h * 30 - 90) * Math.PI / 180; return { x: 300 + r * Math.cos(a), y: 300 + r * Math.sin(a), dx, dy }; }
function labels()         { return hourLabels() + `<text class="hour" x="300" y="246">K</text><text class="tag" x="52" y="104">TURNED</text>`; }
function hourLabels()     { let s = ''; for (let h = 1; h <= 12; h++) { const p = ring(h, 281, 0, 0); s += `<text class="hour" x="${p.x}" y="${p.y}">${rankName(h)}</text>`; } return s; }

// ---- Words ----
function message(t)       { return !t.over ? nextMessage(t) : t.won ? 'Won. Every card is face up.' : `Lost. The fourth king turned with ${52 - countUp(t)} cards still down.`; }
function nextMessage(t)   { return isEmpty(hand(t)) ? 'Deal ' + dealId(t.seed) + '. Turn the first card from the kings’ pile.' : 'Turned the ' + label(topOf(hand(t))) + '. It goes to ' + hourName(topOf(hand(t)).rank) + '.'; }
function hourName(r)      { return r === KING ? 'the centre' : rankName(r) + ' o’clock'; }

// ---- What the shell needs ----
register({
  id: 'clock', title: 'Clock', eyebrow: 'Game 1 · every move forced',
  intro: 'Tap the board to turn the next card. The gold outline marks the pile the next card comes from.',
  hint: 'Clock is won about 1 deal in 13. It is lost exactly when the fourth king turns before the other piles are empty.',
  viewBox: [600, 600], layout: LAYOUT, newGame: newClock, labels,
  marks: t => t.over ? {} : { [downOf(nextSource(t))]: 'm-next' },
  click: t => step(t), space: step,
  buttons: [
    { label: 'Turn next card', run: step, enabled: t => !t.over, primary: true },
    { label: 'Play to the end', run: step, enabled: t => !t.over, repeat: true }
  ],
  message, finished: t => t.over,
  emptyStats: () => ({ played: 0, won: 0 }),
  record: (t, s) => { s.played++; if (t.won) s.won++; },
  counts: (t, s) => [[countUp(t), 'Cards up of 52'], [kingsUp(t), 'Kings out of 4'], [s.played, 'Deals finished'], [s.won, 'Deals won']],
  test: { step }
});
})();
