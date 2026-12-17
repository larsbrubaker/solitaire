// Solitaire Workbench by Marlin Eller
(() => {
// tripeaks.js: Tri Peaks, from the rules in gameRules.txt (line 793):
// "One deck. Four rows of cards are laid out to form three overlapping peaks. One card is dealt face-up from
// the stock to the waste. Build all cards on the waste pile up or down regardless of suit, wrapping from King
// to Ace and from Ace to King. Only uncovered cards in the tri peaks are available for play on the waste pile.
// Click the stock to deal a card onto the waste. No redeal.
// Scoring: $1 for the first card played, $2 for the second in a row, and so on; $5 off for each card dealt
// from the stock, which also breaks the sequence. $15 for each of the first two peaks cleared, $30 for the third."

const PEAKS = 3;                                                    // said twice: in the script and for the layout
const SCRIPT = script(`
  1 deck shuffled  waste
  3 peaks deal                         ( "four rows of cards ... three overlapping peaks" )
  peaks  10 last face-up               ( the bottom row starts face up; the rest turn as they are uncovered )
  waste deal-up                        ( "one card is dealt face-up from the stock to the waste" )
rules:
  waste build up-or-down any-suit wrapping
after:
  uncovered turn over
`);
function stock(t)          { return place(t, 'stock'); }
function waste(t)          { return place(t, 'waste'); }

// ---- Deal and ACCESS: every uncovered card in the peaks ----
function newTriPeaks(seed) { const t = Table(seed); t.score = 0; t.streak = 0; SCRIPT.setup(t); return t; }
function uncovered(t)      { return t.peaks.filter(p => !isEmpty(p) && !isCovered(p)).map(p => [topOf(p)]); }
const RULES = { runs: uncovered, targets: t => [waste(t)], accepts: SCRIPT.accepts, play, after: settle, refuse: refuseWords };
function settle(t)         { SCRIPT.after(t, RULES); finishUp(t, RULES, isWon); }

// ---- Scoring, as the rules file gives it ----
function play(t, m)        { const peaksBefore = clearedPeaks(t); move(m.run, m.to); t.streak++; t.score += t.streak + peakBonus(peaksBefore, clearedPeaks(t)); }
function clearedPeaks(t)   { return t.peaks.filter(p => p.row === 0 && isEmpty(p)).length; }
function peakBonus(a, b)   { return a === b ? 0 : b < PEAKS ? 15 : 30; }

// ---- The stock: one card onto the waste, at a price ----
function turnStock(t)      { if (!canTurn(t)) return; t.sel = null; t.note = null; say(t, 'waste deal-up'); t.score -= 5; t.streak = 0; t.plays++; }
function canTurn(t)        { return !isEmpty(stock(t)); }

// ---- Clicking ----
function click(t, p, c)    { if (!p || isOver(t)) return; p === stock(t) ? turnStock(t) : clickPair(t, RULES, p, c); }
function refuseWords(t, p, c) { return !c ? 'Nothing can move there.' : !c.up || isCovered(c.place) ? `The ${c.up ? label(c) : 'card'} is covered.` : c.place.kind === 'waste' ? 'Click an uncovered card in the peaks, or the stock.' : `The ${label(c)} is not one above or below the ${label(topOf(waste(t)))}.`; }

// ---- Finishing: clear the peaks ----
function left(t)           { return t.peaks.reduce((n, p) => n + size(p), 0); }
function isWon(t)          { return left(t) === 0; }
function isOver(t)         { return isWon(t) || (!canTurn(t) && !legalMoves(t, RULES).length); }

// ---- Layout: three peaks of four rows, each card resting on two below; stock and waste underneath ----
const STEP = 52, X0 = 46;
const across = (r, i) => r === 3 ? i : r === 2 ? i + 0.5 : r === 1 ? 3 * Math.floor(i / 2) + i % 2 + 1 : 3 * i + 1.5;   // in card widths, from the left
const LAYOUT = triPeaksLayout();
function triPeaksLayout()  { const L = {}; [PEAKS, 2 * PEAKS, 3 * PEAKS, 3 * PEAKS + 1].forEach((n, r) => { for (let i = 0; i < n; i++) L['k' + r + '_' + i] = { x: X0 + across(r, i) * STEP, y: 48 + r * 36, dx: 0, dy: 0 }; }); L.stock = { x: X0 + 3 * STEP, y: 290, dx: 0.4, dy: 0 }; L.waste = { x: X0 + 5 * STEP, y: 290, dx: 16, dy: 0, fanLast: 3 }; return L; }
function labels()          { return `<text class="tag" x="${X0 + 3 * STEP}" y="340">STOCK</text><text class="tag" x="${X0 + 5 * STEP + 16}" y="340">WASTE</text>`; }
function marks(t)          { return t.sel ? pairingMarks({}, t.sel) : {}; }

// ---- Words ----
function money(n)          { return (n < 0 ? '−$' : '$') + Math.abs(n); }
function message(t)        { return isWon(t) ? `All three peaks cleared: ${money(t.score)}.` : t.sel ? 'Choose a card for the waste.' : t.note || idleWords(t); }
function idleWords(t)      { return legalMoves(t, RULES).length ? `Click an uncovered card one above or below the waste card; kings and aces wrap.${t.streak > 1 ? ` A run of ${t.streak} so far.` : ''}` : canTurn(t) ? 'Nothing fits. Click the stock to deal a card ($5, and the run starts over).' : `No moves left. ${left(t)} cards remain in the peaks.`; }

// ---- What the shell needs ----
register({
  id: 'tripeaks', title: 'Tri Peaks', eyebrow: 'Game 12 · Golf on Pyramid’s geometry',
  intro: 'Three peaks of 28 cards, each card resting on two in the row below; only the bottom row starts face up, and a card turns up when nothing covers it. Play any uncovered card onto the waste if it is one above or one below, regardless of suit; kings and aces wrap. Click the stock to deal a new waste card. Clear the peaks to win.',
  hint: 'A run of plays earns $1, $2, $3 … each; every stock card costs $5 and ends the run. $15 for each of the first two peaks, $30 for the last.',
  viewBox: [600, 360], layout: LAYOUT, newGame: newTriPeaks, labels, marks, click,
  buttons: [{ label: 'Deal a card', run: turnStock, enabled: canTurn, primary: true }],
  message, finished: isOver,
  emptyStats: () => ({ played: 0, won: 0, best: null }),
  record: (t, s) => { s.played++; if (isWon(t)) s.won++; if (s.best === null || t.score > s.best) s.best = t.score; },
  counts: (t, s) => [[money(t.score), 'Score'], [left(t), 'Cards left in the peaks'],
                     [`${s.won} of ${s.played}`, 'Deals cleared'], [s.best === null ? '–' : money(s.best), 'Best score']],
  test: { RULES, isWon, isOver, turnStock, canTurn }
});
})();
