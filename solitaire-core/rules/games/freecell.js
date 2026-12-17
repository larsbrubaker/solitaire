// Solitaire Workbench by Marlin Eller
(() => {
// freecell.js: FreeCell, written on cards.js, from the rules in gameRules.txt:
// "All cards are dealt into 8 tableau piles. Four cells and four foundation piles are placed
// above the tableau. Aces are moved to the foundations as they become available. Build the
// foundations up in suit to kings. The top cards of tableau piles and cards from cells are
// available to play. Build tableau piles down by alternating color. Each cell may contain
// only one card. As a shortcut, a full or partial build may move if there are enough empty
// tableau piles and empty cells."

// ---- Places ----
const PILES = 8, CELLS = 4, FOUNDATIONS = 4;                // said twice: in the script and for the layout
const SCRIPT = script(`
  1 deck shuffled
  4 cells  4 foundations
  8 piles  52 around deal-up
rules:
  empty cells fill any                 ( "each cell may contain only one card" )
  cells one-at-a-time
  foundations build up in-suit         ( "build the foundations up in suit to kings" )
  empty foundations fill ace
  foundations one-at-a-time
  piles build down alternating         ( "build tableau piles down by alternating color" )
  empty piles fill any
after:
  aces go up                           ( "aces are moved to the foundations as they become available" )
  unneeded go up
`);
function stock(t)          { return place(t, 'stock'); }
function isKind(p, k)      { return p.kind === k; }

// ---- Deal: all 52 face up, round the 8 piles ----
function newFreeCell(seed, o) { const t = Table(seed); t.suits = o ? o.suits : 4; SCRIPT.setup(t); return t; }

// ---- ACCESS: cell cards, and the top build of each pile (every part of it) ----
function freeRuns(t)       { return [...t.cells.filter(p => !isEmpty(p)).map(p => [topOf(p)]), ...t.piles.flatMap(p => builtRuns(p, SCRIPT.builds))]; }

// ---- ACCEPT: the script's rules, plus the supermove's limit, which stays JS ----
function accepts(p, run)  { return SCRIPT.accepts(p, run) && (!isKind(p, 'pile') || run.length <= capacity(p)); }

// ---- The supermove: how long a build can move, using empty cells and empty piles ----
function capacity(to)     { return supermoveLimit(to, emptyCells(to.table)); }
function emptyCells(t)    { return t.cells.filter(isEmpty).length; }

// ---- One click plays the best target: foundation, then a pile, then a cell. Click the target first to choose. ----
function rank(m)          { return isKind(m.to, 'foundation') ? 0 : isKind(m.to, 'pile') ? (isEmpty(m.to) ? 2 : 1) : 3; }
const RULES = { runs: freeRuns, targets: t => oneEmptyOfEach([...t.foundations, ...t.piles, ...t.cells]), accepts, builds: SCRIPT.builds, after: settle, rank, refuse: refuseWords };
function settle(t)        { SCRIPT.after(t, RULES); finishUp(t, RULES, isWon); }

// ---- Clicking and finishing ----
function click(t, p, c)   { if (p && !isWon(t)) clickPair(t, RULES, p, c); }
function refuseWords(t, p, c) { return c ? `Nothing will take the ${label(c)}${c === topOf(p) ? '' : ' and the cards on it'}.` : 'Nothing can move there.'; }
function foundationCount(t) { return t.foundations.reduce((n, p) => n + size(p), 0); }
function isWon(t)         { return foundationCount(t) === 52; }
function upMove(t)        { return legalMoves(t, RULES).find(m => isKind(m.to, 'foundation')); }
function oneUp(t)         { const m = upMove(t); if (m) playMove(t, RULES, m); }

// ---- Layout: cells left and foundations right across the top; eight piles below ----
const col = i => 36 + i * 64;
const LAYOUT = freecellLayout();
function freecellLayout() {
  const L = {};
  for (let i = 0; i < CELLS; i++) L['cell' + i] = { x: col(i), y: 52, dx: 0, dy: 0 };
  for (let i = 0; i < FOUNDATIONS; i++) L['foundation' + i] = { x: col(4 + i), y: 52, dx: 0, dy: 0 };
  for (let i = 0; i < PILES; i++) L['pile' + i] = { x: col(i), y: 150, dx: 0, dy: 25 };
  return L;
}
function marks(t)         { return t.sel ? pairingMarks({}, t.sel) : {}; }

// ---- Words ----
function message(t)       { return isWon(t) ? `Won in ${t.plays} plays.` : t.sel ? choiceWords(t.sel) : t.note || `Click a card to play it to its best place, or click a place first and then the card. A build of up to ${capacity(t.piles.find(p => !isEmpty(p)) || t.piles[0])} cards can move.`; }
function choiceWords(s)   { const run = s.moves[0].run; return anchorIsSource(s) ? `Choose where the ${label(run[0])}${run.length > 1 ? ' and the cards on it go' : ' goes'}.` : 'Choose a card for this place.'; }

// ---- What the shell needs ----
register({
  id: 'freecell', title: 'FreeCell', eyebrow: 'Game 4 · everything open',
  intro: 'All 52 cards face up in eight piles, four free cells and four foundations. Build piles down in alternating colors and foundations up in suit. A card clicked goes to its best place: a foundation, then a pile, then a free cell. To choose the place yourself, click the place first. A build moves as a whole if there are enough empty cells and piles to have moved it one card at a time.',
  hint: 'Deal ids here are this workbench’s own, not the Microsoft FreeCell numbers. Two suits (spades and hearts) still alternate colors; one suit cannot.',
  options: [suitsOption(4, 2)],
  viewBox: [520, 640], layout: LAYOUT, newGame: newFreeCell, opening: settle, marks, click,
  buttons: [{ label: 'All to foundations', run: oneUp, enabled: t => !!upMove(t), repeat: true, primary: true }],
  message, finished: isWon,
  emptyStats: () => ({ won: 0, best: null }),
  record: (t, s) => { s.won++; if (s.best === null || t.plays < s.best) s.best = t.plays; },
  counts: (t, s) => [[foundationCount(t), 'Cards on foundations'], [emptyCells(t), 'Free cells open'],
                     [s.won, 'Deals won'], [s.best === null ? '–' : s.best, 'Fewest plays to win']],
  test: { RULES, isWon, settle, capacity }
});
})();
