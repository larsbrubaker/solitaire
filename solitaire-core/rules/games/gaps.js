// Solitaire Workbench by Marlin Eller
(() => {
// gaps.js: Gaps, from the rules in gameRules.txt (line 423): Mom's Solitaire the other way round.
// "One deck. All cards are dealt face up in 4 rows of thirteen. Aces are discarded, creating four gaps. Rearrange
// the rows into suit sequences running from 2's to Kings. Each gap can be filled with a card that makes a correct
// in-suit sequence with the card at its left. The gap at the extreme left of a row can be filled with a Two. The
// gap to the right of a King cannot be filled. On a redeal, all cards not in a proper suit sequence beginning
// with a Two are gathered and randomly dealt back, leaving gaps just between the ends of the suit sequences and
// the new cards dealt. Two redeals."
// Shares Mom's code shape; differs in direction (up from 2, not down from K), the left-column card, and where
// a redeal leaves its gaps.

// ---- Places: 52 cells, each a place holding at most one card ----
const ROWS = 4, COLS = 13, RULE_REDEALS = 2;
const SCRIPT = script(`
  1 deck shuffled  discard
  4 rows of 13 grid deal-up  aces discard
rules:
  gaps fill up in-suit from-left       ( "a correct in-suit sequence with the card at the left of the gap" )
  left gaps fill two                   ( "the gap at the extreme left of the row can be filled with a Two" )
`);
const cellName = (r, c) => 'r' + r + 'c' + c;
function cell(t, r, c)    { return place(t, cellName(r, c)); }
function stock(t)         { return place(t, 'stock'); }
function aces(t)          { return place(t, 'discard'); }
function isCell(p)        { return !!p && p.col !== undefined; }

// ---- Deal ----
function newGaps(seed, o) { const t = Table(seed); t.suits = o ? o.suits : 4; SCRIPT.setup(t); t.redeals = 0; return t; }

// ---- ACCESS and ACCEPT ----
function isFree(c)        { return isCell(c.place) && !(c.rank === 2 && c.place.col === 0); }
const RULES = { runs: t => gridCards(t).filter(isFree).map(c => [c]), targets: gaps, accepts: SCRIPT.accepts, refuse: refuseWords };

// ---- Looking at the grid ----
function gaps(t)          { return t.grid.filter(isEmpty); }
function gridCards(t)     { return t.grid.filter(p => !isEmpty(p)).map(topOf); }
function liveGaps(t)      { return new Set(legalMoves(t, RULES).map(m => m.to)); }
function hasMove(t)       { return legalMoves(t, RULES).length > 0; }

// ---- Rows in order: 2, then the same suit counting up ----
function runLength(t, r)  { let n = 0; while (n < COLS - 1 && inRun(t, r, n)) n++; return n; }
function inRun(t, r, n)   { const c = topOf(cell(t, r, n)); return !!c && c.rank === 2 + n && (n === 0 || sameSuit(c, topOf(cell(t, r, 0)))); }
function isKept(p)        { return p.col < runLength(p.table, p.row); }
function placedCount(t)   { let n = 0; for (let r = 0; r < ROWS; r++) n += runLength(t, r); return n; }
function isDone(t)        { return placedCount(t) === 48; }
function withinRule(t)    { return t.redeals <= RULE_REDEALS; }
function isStuck(t)       { return !isDone(t) && !hasMove(t); }

// ---- Clicking: the library's pairing click does the work ----
function click(t, p, c)   { if (isCell(p) && !isDone(t)) clickPair(t, RULES, p, c); }
function refuseWords(t, p) { return isEmpty(p) ? gapNote(p) : `No gap will take the ${label(topOf(p))}.`; }
function gapNote(p)       { const l = onLeft(p); return p.col === 0 ? 'Every two is already in the left column.' : !l ? 'The cell to its left is empty, so nothing fits.' : king(l) ? 'Nothing goes after a king.' : `The ${label(l)}'s next card is not free.`; }

// ---- Redeal: keep the correct starts, deal everything else again ----
function redeal(t)        { gather(t); t.grid.filter(p => isEmpty(p) && !gapAfterRun(p)).forEach(p => dealUp(stock(t), p)); t.redeals++; t.sel = null; t.note = null; }
function gather(t)        { t.grid.filter(p => !isEmpty(p) && !isKept(p)).forEach(p => move([topOf(p)], stock(t))); }   // the aces stay out
function gapAfterRun(p)   { return p.col === runLength(p.table, p.row); }   // "leaving gaps just between the ends of suit sequences and the new cards dealt"

// ---- Layout: 4 rows of 13 ----
const LAYOUT = gapsLayout();
function gapsLayout()     { const L = {}; for (let r = 0; r < ROWS; r++) for (let c = 0; c < COLS; c++) L[cellName(r, c)] = { x: 34 + c * 56, y: 46 + r * 82, dx: 0, dy: 0 }; return L; }
function marks(t)         { const m = {}; t.grid.filter(isKept).forEach(p => m[p.name] = 'm-placed'); return t.sel ? pairingMarks(m, t.sel) : markLive(t, m); }
function markLive(t, m)   { liveGaps(t).forEach(p => m[p.name] = 'm-live'); return m; }

// ---- Words ----
function message(t)       { return isDone(t) ? doneWords(t) : t.sel ? choiceWords(t.sel) : t.note || (isStuck(t) ? stuckWords(t) : 'Click a gap or a card.'); }
function doneWords(t)     { return withinRule(t) ? `Won, with ${plural(t.redeals, 'redeal')}.` : `Done, with ${plural(t.redeals, 'redeal')}. The rule allows two, so this one does not count as a win.`; }
function stuckWords(t)    { return t.redeals < RULE_REDEALS ? 'No gap can be filled. Redeal.' : 'No gap can be filled. Both redeals are used; you may keep going, but it will not count as a win.'; }
function choiceWords(s)   { return anchorIsSource(s) ? `Choose a gap for the ${label(s.moves[0].run[0])}.` : 'Choose a two for this gap.'; }
function plural(n, w)     { return n + ' ' + w + (n === 1 ? '' : 's'); }

// ---- What the shell needs ----
register({
  id: 'gaps', title: 'Gaps', eyebrow: 'Game 36 · Mom’s Solitaire the other way round',
  intro: 'All 52 cards face up in four rows of thirteen; the aces are taken out, leaving four gaps. A gap takes the card one higher, same suit, than the card on its left; a gap in the left column takes a two; nothing goes after a king. Click a gap or a card. When stuck, redeal: each row keeps its run from the two, and the rest are dealt again with one gap after each run.',
  hint: 'Your rules file’s Gaps, the original of Mom’s Solitaire: rows run 2 up to K. Two redeals.',
  options: [suitsOption(4, 2, 1)],
  viewBox: [736, 340], layout: LAYOUT, newGame: newGaps, marks, click,
  buttons: [{ label: 'Redeal', run: redeal, enabled: isStuck, primary: true }],
  message, finished: isDone,
  emptyStats: () => ({ played: 0, won: 0, total: 0, best: null }),
  record: (t, s) => { s.played++; if (withinRule(t)) s.won++; s.total += t.redeals; if (s.best === null || t.redeals < s.best) s.best = t.redeals; },
  counts: (t, s) => [[t.redeals, 'Redeals this game'], [s.won, `Won within 2, of ${s.played} finished`],
                     [s.best === null ? '–' : s.best, 'Best (fewest redeals)'],
                     [s.played ? (s.total / s.played).toFixed(1) : '–', 'Average redeals']],
  test: { RULES, isDone, isStuck, redeal }
});
})();
