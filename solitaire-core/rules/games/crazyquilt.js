// Solitaire Workbench by Marlin Eller
(() => {
// crazyquilt.js: Crazy Quilt, from the rules in gameRules.txt (line 321):
// "Two decks. An Ace and a King of each suit are removed from the deck to form the foundation piles. 64 cards
// are dealt face up in eight rows of eight, in alternating orientation. Build the Aces up in suit to Kings, and
// the Kings down in suit to Aces. Tableau cards that have at least one of their shorter edges free are available
// to play on foundations. Available tableau cards may also be played on the waste either up or down in suit.
// Empty tableau cannot be filled. There is no building within the tableau. Turn cards from the stock to the
// waste. There is one redeal."

const SIZE = 8, REDEALS = 1;                                        // said twice: in the script and for the layout
const SCRIPT = script(`
  2 decks shuffled  waste
  8 foundations
  stock aces one-each   foundations 4 first  start     ( "an Ace ... of each suit removed from the deck" )
  stock kings one-each  foundations 4 last   start     ( "... and a King of each suit, to form the foundation piles" )
  8 8 quilt deal-up                                    ( "eight rows of eight cards each, in alternating orientation" )
rules:
  foundations from-ace build up in-suit
  foundations from-king build down in-suit
  foundations one-at-a-time
  waste build up-or-down in-suit                       ( "available tableau cards may also be played on the waste" )
`);
function stock(t)          { return place(t, 'stock'); }
function waste(t)          { return place(t, 'waste'); }

// ---- Deal and ACCESS: quilt cards with a short end free, and the waste's top ----
function newQuilt(seed)    { const t = Table(seed); t.redeals = 0; SCRIPT.setup(t); return t; }
function freeCards(t)      { return [...t.quilt.filter(p => !isEmpty(p) && endFree(p)), ...(isEmpty(waste(t)) ? [] : [waste(t)])].map(p => [topOf(p)]); }
function rank(m)           { return m.to.kind === 'foundation' ? 0 : 1; }
const RULES = { runs: freeCards, targets: t => [...t.foundations, waste(t)], accepts: SCRIPT.accepts, rank, refuse: refuseWords };

// ---- The stock: one card to the waste, or flip the waste. One redeal counts; more are allowed. ----
function turnStock(t)      { if (!canTurn(t)) return; t.sel = null; t.note = null; isEmpty(stock(t)) ? flipWaste(t) : dealUp(stock(t), waste(t)); t.plays++; }
function flipWaste(t)      { say(t, 'waste flip'); t.redeals++; }
function canTurn(t)        { return !isEmpty(stock(t)) || !isEmpty(waste(t)); }
function withinRule(t)     { return t.redeals <= REDEALS; }

// ---- Clicking ----
function click(t, p, c)    { if (!p || isWon(t)) return; p === stock(t) ? turnStock(t) : clickPair(t, RULES, p, c); }
function refuseWords(t, p, c) { return !c ? 'Nothing can move there.' : p.kind === 'quilt' && !endFree(p) ? `The ${label(c)} is hemmed in: neither short end is free.` : `Nothing will take the ${label(c)}.`; }

// ---- Finishing ----
function foundationCount(t) { return t.foundations.reduce((n, p) => n + size(p), 0); }
function isWon(t)          { return foundationCount(t) === 104; }
function upMove(t)         { return legalMoves(t, RULES).find(m => m.to.kind === 'foundation'); }
function oneUp(t)          { const m = upMove(t); if (m) playMove(t, RULES, m); }

// ---- Layout, landscape: stock and waste on the left, the quilt in the middle, aces and kings in two columns on the right ----
const PITCH = 74, QX = 140, QY = 48, FX = 748;
const LAYOUT = quiltLayout();
function quiltLayout()     { const L = { stock: { x: 44, y: 120, dx: 0.3, dy: 0 }, waste: { x: 44, y: 250, dx: 0, dy: 0 } }; for (let i = 0; i < 8; i++) L['foundation' + i] = { x: FX + (i >= 4 ? 66 : 0), y: 110 + (i % 4) * 128, dx: 0, dy: 0 }; for (let r = 0; r < SIZE; r++) for (let c = 0; c < SIZE; c++) L['q' + r + '_' + c] = { x: QX + c * PITCH, y: QY + r * PITCH, dx: 0, dy: 0, turned: (r + c) % 2 === 1 }; return L; }
function labels()          { return `<text class="tag" x="${FX}" y="62">ACES</text><text class="tag" x="${FX + 66}" y="62">KINGS</text><text class="tag" x="44" y="170">STOCK</text><text class="tag" x="44" y="300">WASTE</text>`; }
function marks(t)          { return t.sel ? pairingMarks({}, t.sel) : {}; }

// ---- Words ----
function message(t)        { return isWon(t) ? wonWords(t) : t.sel ? choiceWords(t.sel) : t.note || idleWords(t); }
function wonWords(t)       { return withinRule(t) ? `Won in ${t.plays} plays.` : `All up, but with ${t.redeals} redeals. The rule allows one, so this one does not count as a win.`; }
function choiceWords(s)    { return anchorIsSource(s) ? `Choose where the ${label(s.moves[0].run[0])} goes.` : 'Choose a card for this place.'; }
function idleWords(t)      { return 'A quilt card can be played when one of its short ends is clear: the top or bottom of an upright card, the left or right of a sideways one. Play it to a foundation, or onto the waste one up or down in suit.'; }

// ---- What the shell needs ----
register({
  id: 'crazyquilt', title: 'Crazy Quilt', eyebrow: 'Game 13 · cards lying sideways',
  intro: 'Two decks. An ace and a king of each suit start the foundations: aces build up in suit, kings build down. The other 64 cards form a quilt of eight rows of eight, alternately upright and sideways. A quilt card is free when one of its short ends is clear. Free cards go to the foundations, or onto the waste one up or down in suit, which turns the waste into a holding pile. Gaps in the quilt stay empty. Turn the stock one card at a time; one redeal.',
  hint: 'The waste is a second building place: parking a card there can free the one beside it.',
  viewBox: [850, 620], layout: LAYOUT, newGame: newQuilt, labels, marks, click,
  buttons: [
    { label: 'Turn a card', run: turnStock, enabled: canTurn, primary: true },
    { label: 'All to foundations', run: oneUp, enabled: t => !!upMove(t), repeat: true }
  ],
  message, finished: isWon,
  emptyStats: () => ({ won: 0, over: 0, best: null }),
  record: (t, s) => { if (!withinRule(t)) return void s.over++; s.won++; if (s.best === null || t.plays < s.best) s.best = t.plays; },
  counts: (t, s) => [[foundationCount(t), 'Cards on foundations of 104'], [t.redeals, `Redeals · the rule allows ${REDEALS}`],
                     wonCount(s), [s.best === null ? '–' : s.best, 'Fewest plays to win']],
  test: { RULES, isWon, turnStock, canTurn }
});
})();
