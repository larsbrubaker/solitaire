// Solitaire Workbench by Marlin Eller
(() => {
// accordion.js: Accordion, from the rules in gameRules.txt (line 21):
// "One deck, no redeal. All cards are dealt face up in a row, left to right, one card to a pile. Any pile can
// be moved onto the pile to its left, or the pile third to its left, provided the top cards of the piles match
// in either suit or rank. When you move a pile in the middle of the row, all the other piles are shifted to
// fill an empty space. The object: to stack the cards back up into a single pile."

const PILES = 52, ACROSS = 13;                                      // the row is drawn folded, 13 to a line
const SCRIPT = script(`
  1 deck shuffled
  52 piles deal-up                     ( "all cards are dealt face up in a row, one card to a pile" )
rules:
  piles build matching tops one-or-three-left   ( "onto the pile to its left, or third to its left, if the top cards match in suit or rank" )
after:
  empty piles close up                 ( "all the other piles are shifted to fill an empty space" )
`);

// ---- Deal and ACCESS: each pile moves whole ----
function newAccordion(seed) { const t = Table(seed); SCRIPT.setup(t); return t; }
function wholePiles(t)     { return t.piles.filter(p => !isEmpty(p)).map(p => p.cards.slice()); }
const RULES = { runs: wholePiles, targets: t => t.piles.filter(p => !isEmpty(p)), accepts: SCRIPT.accepts, after: settle, grip: (m, c) => m.run.includes(c), refuse: refuseWords };
function settle(t)         { SCRIPT.after(t, RULES); }

// ---- Clicking: click a pile, then where it goes; with one place to go it goes at once ----
function click(t, p, c)    { if (p && !isOver(t)) clickPair(t, RULES, p, c); }
function refuseWords(t, p, c) { return !c ? 'Nothing can move there.' : `The ${label(topOf(p))} matches neither the pile to its left nor the third to its left.`; }

// ---- Finishing: one pile wins; otherwise the score is the piles left ----
function piles(t)          { return t.piles.filter(p => !isEmpty(p)).length; }
function isWon(t)          { return piles(t) === 1; }
function isOver(t)         { return isWon(t) || !legalMoves(t, RULES).length; }

// ---- Layout: the row folded into four lines of 13, read like a book; a pile thickens as it grows ----
const LAYOUT = accordionLayout();
function accordionLayout() { const L = {}; for (let i = 0; i < PILES; i++) L['pile' + i] = { x: 40 + (i % ACROSS) * 56, y: 52 + Math.floor(i / ACROSS) * 100, dx: 0.5, dy: -0.5 }; return L; }
function labels(t)         { return t.piles.map((p, i) => size(p) > 1 ? `<text class="tag" x="${40 + (i % ACROSS) * 56}" y="${104 + Math.floor(i / ACROSS) * 100}">${size(p)}</text>` : '').join(''); }
function marks(t)          { return t.sel ? pairingMarks({}, t.sel) : movable(t); }
function movable(t)        { const m = {}; legalMoves(t, RULES).forEach(mv => m[mv.run[0].place.name] = 'm-live'); return m; }   // a dashed outline on every pile that has somewhere to go

// ---- Words ----
function message(t)        { return isWon(t) ? 'One pile: all 52 cards stacked back up.' : t.sel ? 'Choose where it goes: one to the left, or three to the left.' : t.note || idleWords(t); }
function idleWords(t)      { return isOver(t) ? `No moves left: ${piles(t)} piles.` : 'Gold outlines show which piles can move. Click one to move it onto the pile to its left, or three to its left, when their top cards match in suit or rank. The row closes up behind it.'; }

// ---- What the shell needs ----
register({
  id: 'accordion', title: 'Accordion', eyebrow: 'Game 14 · a row that closes up',
  intro: 'All 52 cards in one row, one card to a pile, read left to right and folded here into four lines. A pile may move onto the pile just to its left, or three to its left, when their top cards match in suit or in rank. The row closes up behind it. Stack the whole deck into one pile to win.',
  hint: 'Pick four cards of one rank near the end of the row and keep them uncovered until the very end.',
  viewBox: [752, 412], layout: LAYOUT, newGame: newAccordion, labels, marks, click,
  buttons: [],
  message, finished: isOver,
  emptyStats: () => ({ played: 0, won: 0, best: null }),
  record: (t, s) => { s.played++; if (isWon(t)) s.won++; if (s.best === null || piles(t) < s.best) s.best = piles(t); },
  counts: (t, s) => [[piles(t), 'Piles left'], [t.plays, 'Moves made'],
                     [`${s.won} of ${s.played}`, 'Deals won'], [s.best === null ? '–' : s.best, 'Fewest piles']],
  test: { RULES, isWon, isOver }
});
})();
