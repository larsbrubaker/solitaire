// Solitaire Workbench by Marlin Eller
(() => {
// forty.js: Forty Thieves, from the rules in gameRules.txt (line 383):
// "Two decks. 10 tableau piles with 4 cards per pile and 8 foundations. Aces are moved to the foundations
// as they become available. Build the foundations up in suit to kings. The top cards of the piles and the
// waste are available. Build tableau piles down in suit. Only one card at a time can be moved from pile to
// pile. Empty tableaus take any card. Turn over cards from the stock to the waste. No redeal.
// As a shortcut, a full or partial build may move if there are enough empty tableau piles."

const PILES = 10, FOUNDATIONS = 8;                                  // said twice: in the script and for the layout
const SCRIPT = script(`
  2 decks shuffled  waste
  8 foundations
  10 piles  40 around deal-up          ( "10 tableau piles with 4 cards per pile" )
rules:
  foundations build up in-suit
  empty foundations fill ace
  foundations one-at-a-time
  piles build down in-suit             ( "build tableau piles down in suit" )
  empty piles fill any
after:
  aces go up                           ( "aces are moved to the foundations as they become available" )
  unneeded go up
`);
function stock(t)          { return place(t, 'stock'); }
function waste(t)          { return place(t, 'waste'); }

// ---- Deal and ACCESS: the waste top, and the top build of each pile ----
function newForty(seed)    { const t = Table(seed); SCRIPT.setup(t); return t; }
function freeRuns(t)       { return [...(isEmpty(waste(t)) ? [] : [[topOf(waste(t))]]), ...t.piles.flatMap(p => builtRuns(p, SCRIPT.builds))]; }
function accepts(p, run)   { return SCRIPT.accepts(p, run) && (p.kind !== 'pile' || run.length <= supermoveLimit(p, 0)); }   // no free cells: empty piles only
function rank(m)           { return m.to.kind === 'foundation' ? 0 : isEmpty(m.to) ? 2 : 1; }
const RULES = { runs: freeRuns, targets: t => oneEmptyOfEach([...t.foundations, ...t.piles]), accepts, builds: SCRIPT.builds, after: settle, rank, refuse: refuseWords };
function settle(t)         { SCRIPT.after(t, RULES); finishUp(t, RULES, isWon); }

// ---- The stock: one card to the waste; no redeal ----
function turnStock(t)      { if (!canTurn(t)) return; t.sel = null; t.note = null; say(t, 'waste deal-up'); settle(t); t.plays++; }
function canTurn(t)        { return !isEmpty(stock(t)); }

// ---- Clicking ----
function click(t, p, c)    { if (p && !isWon(t)) p === stock(t) ? turnStock(t) : clickPair(t, RULES, p, c); }
function refuseWords(t, p, c) { return !c ? 'Nothing can move there.' : builtRuns(c.place, SCRIPT.builds).some(r => r[0] === c) || c.place.kind === 'waste' ? `Nothing will take the ${label(c)}${c === topOf(p) ? '' : ' and the cards on it'}.` : `The cards on the ${label(c)} are not a build in suit.`; }

// ---- Finishing ----
function foundationCount(t) { return t.foundations.reduce((n, p) => n + size(p), 0); }
function isWon(t)          { return foundationCount(t) === 104; }
function upMove(t)         { return legalMoves(t, RULES).find(m => m.to.kind === 'foundation'); }
function oneUp(t)          { const m = upMove(t); if (m) playMove(t, RULES, m); }

// ---- Layout: stock, waste and eight foundations across the top; ten piles below ----
const col = i => 32 + i * 56;
const LAYOUT = fortyLayout();
function fortyLayout()     { const L = { stock: { x: col(0), y: 52, dx: 0.3, dy: 0 }, waste: { x: col(1), y: 52, dx: 0, dy: 0 } }; for (let i = 0; i < FOUNDATIONS; i++) L['foundation' + i] = { x: col(2 + i), y: 52, dx: 0, dy: 0 }; for (let i = 0; i < PILES; i++) L['pile' + i] = { x: col(i), y: 160, dx: 0, dy: 22 }; return L; }
function marks(t)          { return t.sel ? pairingMarks({}, t.sel) : {}; }

// ---- Words ----
function message(t)        { return isWon(t) ? `Won in ${t.plays} plays.` : t.sel ? choiceWords(t.sel) : t.note || idleWords(t); }
function choiceWords(s)    { const run = s.moves[0].run; return anchorIsSource(s) ? `Choose where the ${label(run[0])}${run.length > 1 ? ' and the cards on it go' : ' goes'}.` : 'Choose a card for this place.'; }
function idleWords(t)      { const n = supermoveLimit(t.piles.find(isEmpty) || t.piles[0], 0); return `Build down in suit. ${n === 1 ? 'Only one card at a time can move now' : `A build of up to ${n} cards can move now`}. Click the stock to turn a card; there is no redeal.`; }

// ---- What the shell needs ----
register({
  id: 'forty', title: 'Forty Thieves', eyebrow: 'Game 11 · two decks, down in suit',
  intro: 'Two decks: ten piles of four, all face up, and eight foundations built up in suit from the aces. Build piles down in the same suit. Cards move one at a time, but a build moves as a whole if there are enough empty piles to have moved it card by card. An empty pile takes any card. Turn the stock one card at a time; there is no redeal.',
  hint: 'Known as a hard game: empty piles are worth more than anything, and the waste is never turned back.',
  viewBox: [592, 760], layout: LAYOUT, newGame: newForty, opening: settle, marks, click,
  buttons: [
    { label: 'Turn a card', run: turnStock, enabled: canTurn, primary: true },
    { label: 'All to foundations', run: oneUp, enabled: t => !!upMove(t), repeat: true }
  ],
  message, finished: isWon,
  emptyStats: () => ({ won: 0, best: null }),
  record: (t, s) => { s.won++; if (s.best === null || t.plays < s.best) s.best = t.plays; },
  counts: (t, s) => [[foundationCount(t), 'Cards on foundations of 104'], [size(stock(t)), 'Cards in the stock'],
                     [s.won, 'Deals won'], [s.best === null ? '–' : s.best, 'Fewest plays to win']],
  test: { RULES, isWon, turnStock, canTurn, settle }
});
})();
