// Solitaire Workbench by Marlin Eller
(() => {
// moms.js: Mom's Solitaire, a mirrored Gaps / Montana, written on cards.js.
// Deal all 52 face up in 4 rows of 13, then take out the aces, leaving 4 gaps.
// A gap takes the card one rank lower, same suit, than the card on its left.
// A gap in the left column takes any king. Nothing fits behind a 2: its ace is out.
// Goal: every row one suit, K down to 2. When no gap can be filled, redeal:
// keep each row's correct start, gather the rest and the aces, deal them into
// the empty cells, take the aces out again. Her rule: three redeals.

// ---- Places: 52 cells, each a place holding at most one card ----
const ROWS = 4, COLS = 13, RULE_REDEALS = 3;
const SCRIPT = script(`
  1 deck shuffled  discard
  4 rows of 13 grid deal-up  aces discard
rules:
  gaps fill down in-suit from-left     ( "a correct in-suit sequence with the card at the left" )
  left gaps fill king                  ( a gap in the left column takes any king )
`);
const cellName = (r, c) => 'r' + r + 'c' + c;
function cell(t, r, c)    { return place(t, cellName(r, c)); }
function stock(t)         { return place(t, 'stock'); }
function aces(t)          { return place(t, 'discard'); }
function isCell(p)        { return !!p && p.col !== undefined; }

// ---- Deal ----
function newMoms(seed, o) { const t = Table(seed); t.suits = o ? o.suits : 4; SCRIPT.setup(t); t.redeals = 0; return t; }

// ---- ACCESS and ACCEPT ----
function isFree(c)        { return isCell(c.place) && !(king(c) && c.place.col === 0); }
const RULES = { runs: t => gridCards(t).filter(isFree).map(c => [c]), targets: gaps, accepts: SCRIPT.accepts, refuse: refuseWords };

// ---- Looking at the grid ----
function gaps(t)          { return t.grid.filter(isEmpty); }
function gridCards(t)     { return t.grid.filter(p => !isEmpty(p)).map(topOf); }
function liveGaps(t)      { return new Set(legalMoves(t, RULES).map(m => m.to)); }
function hasMove(t)       { return legalMoves(t, RULES).length > 0; }

// ---- Rows in order: K, then the same suit counting down ----
function runLength(t, r)  { let n = 0; while (n < COLS - 1 && inRun(t, r, n)) n++; return n; }
function inRun(t, r, n)   { const c = topOf(cell(t, r, n)); return !!c && c.rank === KING - n && (n === 0 || sameSuit(c, topOf(cell(t, r, 0)))); }
function isKept(p)        { return p.col < runLength(p.table, p.row); }
function placedCount(t)   { let n = 0; for (let r = 0; r < ROWS; r++) n += runLength(t, r); return n; }
function isDone(t)        { return placedCount(t) === 48; }
function withinRule(t)    { return t.redeals <= RULE_REDEALS; }
function isStuck(t)       { return !isDone(t) && !hasMove(t); }

// ---- Clicking: the library's pairing click does the work ----
function click(t, p, c)   { if (isCell(p) && !isDone(t)) clickPair(t, RULES, p, c); }
function refuseWords(t, p) { return isEmpty(p) ? gapNote(p) : `No gap will take the ${label(topOf(p))}.`; }
function gapNote(p)       { const l = onLeft(p); return p.col === 0 ? 'Every king is already in the left column.' : !l ? 'The cell to its left is empty, so nothing fits.' : l.rank === 2 ? 'Nothing goes after a 2.' : `The ${label(l)}'s next card is not free.`; }

// ---- Redeal: keep the correct starts, deal everything else again ----
function redeal(t)        { gather(t); say(t, 'gaps deal-up  grid aces discard'); t.redeals++; t.sel = null; t.note = null; }
function gather(t)        { t.grid.filter(p => !isEmpty(p) && !isKept(p)).forEach(p => move([topOf(p)], stock(t))); move(aces(t).cards.slice(), stock(t)); }

// ---- Layout: 4 rows of 13 ----
const LAYOUT = momsLayout();
function momsLayout()     { const L = {}; for (let r = 0; r < ROWS; r++) for (let c = 0; c < COLS; c++) L[cellName(r, c)] = { x: 34 + c * 56, y: 46 + r * 82, dx: 0, dy: 0 }; return L; }
function marks(t)         { const m = {}; t.grid.filter(isKept).forEach(p => m[p.name] = 'm-placed'); return t.sel ? pairingMarks(m, t.sel) : markLive(t, m); }
function markLive(t, m)   { liveGaps(t).forEach(p => m[p.name] = 'm-live'); return m; }

// ---- Words ----
function message(t)       { return isDone(t) ? doneWords(t) : t.sel ? choiceWords(t.sel) : t.note || (isStuck(t) ? stuckWords(t) : 'Click a gap or a card.'); }
function doneWords(t)     { return withinRule(t) ? `Won, with ${plural(t.redeals, 'redeal')}.` : `Done, with ${plural(t.redeals, 'redeal')}. Her rule allowed three, so this one does not count as a win.`; }
function stuckWords(t)    { return t.redeals < RULE_REDEALS ? 'No gap can be filled. Redeal.' : 'No gap can be filled. Her three redeals are used; you may keep going, but it will not count as a win.'; }
function choiceWords(s)   { return anchorIsSource(s) ? `Choose a gap for the ${label(s.moves[0].run[0])}.` : 'Choose a king for this gap.'; }
function plural(n, w)     { return n + ' ' + w + (n === 1 ? '' : 's'); }

// ---- What the shell needs ----
register({
  id: 'moms', title: 'Mom’s Solitaire', eyebrow: 'Game 2 · a grid of one-card places',
  intro: 'All 52 cards are dealt face up in four rows, then the aces come out, leaving four gaps. A gap takes the card one lower, same suit, than the card on its left; a gap in the left column takes any king. Click a gap or a card. Dashed gold marks gaps that can be filled; pale outlines mark cards already in their final place.',
  hint: 'Goal: each row one suit, king down to 2. Her rule allowed three redeals. You may keep redealing, but only a game finished within three counts as a win. With fewer suits several cards can fit a gap, so you choose which; random play needed about as many redeals either way. Each variant keeps its own stats.',
  options: [suitsOption(4, 2, 1)],
  viewBox: [736, 340], layout: LAYOUT, newGame: newMoms, marks, click,
  buttons: [{ label: 'Redeal', run: redeal, enabled: isStuck, primary: true }],
  message, finished: isDone,
  emptyStats: () => ({ played: 0, won: 0, total: 0, best: null }),
  record: (t, s) => { s.played++; if (withinRule(t)) s.won++; s.total += t.redeals; if (s.best === null || t.redeals < s.best) s.best = t.redeals; },
  counts: (t, s) => [[t.redeals, 'Redeals this game'], [s.won, `Won within 3, of ${s.played} finished`],
                     [s.best === null ? '–' : s.best, 'Best (fewest redeals)'],
                     [s.played ? (s.total / s.played).toFixed(1) : '–', 'Average redeals']],
  test: { RULES, isDone, isStuck, redeal }
});
})();
