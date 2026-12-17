// Solitaire Workbench by Marlin Eller
(() => {
// calculation.js: Calculation, from the rules in gameRules.txt (line 281):
// "One deck. 4 tableau piles and 4 foundations. Any Ace, Two, Three and Four are dealt to the foundation piles
// at the start. Build four thirteen-card sequences from base to King, regardless of suit: the first foundation
// goes up by ones, the second by twos, the third by threes, the fourth by fours. Move cards from the stock to
// the foundations and tableau piles; there are no restrictions on placing stock cards on the piles. Only the
// top card of each pile is available for the foundations. You cannot move cards from pile to pile. No redeal.
// The skill in this game is to decide which tableau pile to put each card in."

const PILES = 4;                                                    // said twice: in the script and for the layout
const SCRIPT = script(`
  1 deck shuffled
  4 foundations
  stock 1 2 3 4 ranks  foundations start       ( "any Ace, Two, Three and Four are dealt to the foundation piles" )
  4 piles
  stock top-up                                 ( the next stock card shows, ready to place )
rules:
  foundations build by-base any-suit           ( "the first pile goes up by ones, the second by twos ..." )
  piles take any from-stock                    ( "no restrictions on placing cards from the stock pile to the tableau piles" )
`);
function stock(t)          { return place(t, 'stock'); }

// ---- Deal and ACCESS: the stock's top card, and the top card of each pile ----
function newCalculation(seed) { const t = Table(seed); SCRIPT.setup(t); return t; }
function tops(t)           { return [stock(t), ...t.piles].filter(p => !isEmpty(p) && topOf(p).up).map(p => [topOf(p)]); }
function rank(m)           { return m.to.kind === 'foundation' ? 0 : 1; }   // a card that can go up goes up on one click
const RULES = { runs: tops, targets: t => [...t.foundations, ...t.piles], accepts: SCRIPT.accepts, rank, after: settle, refuse: refuseWords };
function settle(t)         { say(t, 'stock top-up'); finishUp(t, RULES, isWon); }

// ---- Clicking ----
function click(t, p, c)    { if (p && !isOver(t)) clickPair(t, RULES, p, c); }
function refuseWords(t, p, c) { return !c ? 'Nothing can move there.' : c.place.kind === 'pile' && c !== topOf(c.place) ? 'Only the top card of a pile can be played.' : c.place.kind === 'foundation' ? 'Cards on a foundation stay there.' : `The ${label(c)} is not next on any foundation.`; }

// ---- Finishing ----
function foundationCount(t) { return t.foundations.reduce((n, p) => n + size(p), 0); }
function isWon(t)          { return foundationCount(t) === 52; }
function isOver(t)         { return isWon(t) || !legalMoves(t, RULES).length; }
function nextRank(p)       { return size(p) === 13 ? null : 1 + (topOf(p).rank + p.cards[0].rank - 1) % 13; }

// ---- Layout, landscape: stock on the left; foundations across the top; the four piles as rows fanned to the right ----
const FX = 200, FS = 80;
const LAYOUT = calculationLayout();
function calculationLayout() { const L = { stock: { x: 60, y: 70, dx: 0.2, dy: 0 } }; for (let i = 0; i < 4; i++) L['foundation' + i] = { x: FX + i * FS, y: 70, dx: 0, dy: 0 }; for (let i = 0; i < PILES; i++) L['pile' + i] = { x: FX, y: 200 + i * 84, dx: 24, dy: 0 }; return L; }
function labels(t)         { return '<text class="tag" x="60" y="122">STOCK</text>' + t.foundations.map((p, i) => `<text class="tag" x="${FX + i * FS}" y="122">+${i + 1}${nextRank(p) ? ' · NEXT ' + rankName(nextRank(p)) : ' · DONE'}</text>`).join(''); }
function marks(t)          { return t.sel ? pairingMarks({}, t.sel) : {}; }

// ---- Words ----
function message(t)        { return isWon(t) ? `All four sequences built in ${t.plays} plays.` : t.sel ? choiceWords(t.sel) : t.note || idleWords(t); }
function choiceWords(s)    { return anchorIsSource(s) ? `Choose where the ${label(s.moves[0].run[0])} goes.` : 'Choose a card for this place.'; }
function idleWords(t)      { return isOver(t) ? `No moves left: ${foundationCount(t)} of 52 built.` : isEmpty(stock(t)) ? 'The stock is used up. Play the pile tops up while they fit.' : `Place the ${label(topOf(stock(t)))}: on a foundation if it is next there, or on any of the four piles. Pile tops can only go up.`; }

// ---- What the shell needs ----
register({
  id: 'calculation', title: 'Calculation', eyebrow: 'Game 15 · foundations that count',
  intro: 'An ace, a two, a three and a four start four foundations, which build regardless of suit: the first by ones (A 2 3 … K), the second by twos (2 4 6 … Q A 3 … K), the third by threes, the fourth by fours, each ending on a king. Each card from the stock goes either onto a foundation where it is next, or onto any of four piles. Pile tops can go to the foundations but never to another pile. No redeal.',
  hint: 'The skill is choosing which pile each card goes on. A common plan is to keep kings on one pile, and to stack each pile so it will come off in the order the foundations need.',
  viewBox: [760, 520], layout: LAYOUT, newGame: newCalculation, labels, marks, click,
  buttons: [],
  message, finished: isOver,
  emptyStats: () => ({ played: 0, won: 0, best: null }),
  record: (t, s) => { s.played++; if (isWon(t)) s.won++; if (s.best === null || foundationCount(t) > s.best) s.best = foundationCount(t); },
  counts: (t, s) => [[foundationCount(t), 'Cards built of 52'], [size(stock(t)), 'Cards in the stock'],
                     [`${s.won} of ${s.played}`, 'Deals won'], [s.best === null ? '–' : s.best, 'Most built']],
  test: { RULES, isWon, isOver, nextRank }
});
})();
