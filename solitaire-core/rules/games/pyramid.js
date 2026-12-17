// Solitaire Workbench by Marlin Eller
(() => {
// pyramid.js: Pyramid, written on cards.js, from the rules in gameRules.txt:
// "A pyramid of 28 cards in 7 overlapping rows. Pair up all the cards in pairs that total 13
// and remove them to the single discard pile. Only uncovered cards in the pyramid and the top
// cards of the stock and the waste pile are available for play. Kings are discarded as a single
// card. Aces are worth 1, jacks 11, queens 12, kings 13. Click the stock to turn over cards.
// You have two redeals."
// Every pyramid position is a cell: a one-card place. A card is free when no card covers it.

// ---- Places ----
const ROWS = 7, REDEALS = 2;
const SCRIPT = script(`
  1 deck shuffled  waste  discard
  7 rows pyramid deal-up               ( "a pyramid of 28 cards in 7 overlapping rows" )
  stock top-up                         ( the stock's top card is face up and playable )
`);
const posName = (r, c) => 'p' + r + '_' + c;
function stock(t)          { return place(t, 'stock'); }
function waste(t)          { return place(t, 'waste'); }
function discard(t)        { return place(t, 'discard'); }
function isCell(p)         { return p.kind === 'pyramid'; }

// ---- Deal: 28 face up in the pyramid; the stock shows its top card ----
function newPyramid(seed)  { const t = Table(seed); t.redeals = 0; SCRIPT.setup(t); return t; }

// ---- ACCESS: uncovered pyramid cards, and the tops of the stock and the waste ----
function isFree(c)         { return isCell(c.place) ? !isCovered(c.place) : c.place.kind !== 'discard' && c === topOf(c.place) && c.up; }
function freeCards(t)      { return [...t.pyramid, stock(t), waste(t)].filter(p => !isEmpty(p) && isFree(topOf(p))).map(topOf); }

// ---- ACCEPT: a free card takes a partner that totals 13; the discard takes a king alone ----
const totals13 = (c, r) => c.rank + r.rank === 13;
function accepts(p, run)   { return p.kind === 'discard' ? king(run[0]) : totals13(run[0], topOf(p)); }
function targets(t)        { return [discard(t), ...freeCards(t).map(c => c.place)]; }
function play(t, m)        { const mate = m.to.kind === 'discard' ? null : topOf(m.to); move(m.run, discard(t)); if (mate) move([mate], discard(t)); }
const RULES = { runs: t => freeCards(t).map(c => [c]), targets, accepts, play, after: t => showTop(stock(t)), refuse: refuseWords };

// ---- The stock: turn one card to the waste, or flip the waste. Redeals are not limited; wins are. ----
function turnStock(t)      { if (!canTurn(t)) return; t.sel = null; t.note = null; isEmpty(stock(t)) ? flipWaste(t) : deal(stock(t), waste(t)); showTop(stock(t)); t.plays++; }
function flipWaste(t)      { say(t, 'waste flip'); t.redeals++; }
function canTurn(t)        { return !isEmpty(stock(t)) || !isEmpty(waste(t)); }
function withinRule(t)     { return t.redeals <= REDEALS; }

// ---- Clicking: the stock always turns. To play its top card, click the partner first. ----
function click(t, p, c)    { if (!p || isWon(t)) return; p === stock(t) && !t.sel && !kingOnTop(p) ? turnStock(t) : clickPair(t, RULES, p, c); }
function kingOnTop(p)      { return !isEmpty(p) && king(topOf(p)); }   // a king has no partner, and discarding it never costs a choice
function refuseWords(t, p, c) { return !c ? 'Nothing can move there.' : !isFree(c) ? `The ${label(c)} is covered.` : `Nothing free pairs with the ${label(c)}.`; }

// ---- Finishing ----
function removed(t)        { return size(discard(t)); }
function isWon(t)          { return removed(t) === 52; }

// ---- Layout: the pyramid, rows overlapping; stock, waste and discard below ----
const LAYOUT = pyramidLayout();
function pyramidLayout() {
  const L = {};
  for (let r = 0; r < ROWS; r++) for (let c = 0; c <= r; c++) L[posName(r, c)] = { x: 280 + (c - r / 2) * 56, y: 48 + r * 30, dx: 0, dy: 0 };   // rows overlap so a covered card shows only its corner
  L.stock = { x: 150, y: 340, dx: 0, dy: 0 }; L.waste = { x: 230, y: 340, dx: 0, dy: 0 }; L.discard = { x: 410, y: 340, dx: 0, dy: 0 };
  return L;
}
function labels()          { return `<text class="tag" x="150" y="390">STOCK</text><text class="tag" x="230" y="390">WASTE</text><text class="tag" x="410" y="390">DISCARD</text>`; }
function marks(t)          { return t.sel ? pairingMarks({}, t.sel) : {}; }

// ---- Words ----
function message(t)        { return isWon(t) ? wonWords(t) : t.sel ? `Choose a partner for the ${label(t.sel.moves[0].run[0])}.` : t.note || (pyramidClear(t) ? clearWords(t) : idleWords(t)); }
function pyramidClear(t)   { return t.pyramid.every(isEmpty); }
function clearWords(t)     { return `The pyramid is clear. The rules ask for every card, so keep pairing the stock and the waste: ${52 - removed(t)} to go.`; }
function wonWords(t)       { return withinRule(t) ? `Won in ${t.plays} plays.` : `All paired, but with ${t.redeals} redeals. The rule allows two, so this one does not count as a win.`; }
function idleWords(t)      { return legalMoves(t, RULES).length ? 'Click a free card, then its partner; a king goes by itself.' : canTurn(t) ? 'No pairs showing. Click the stock to turn a card.' : 'No pairs left. Try a new deal.'; }

// ---- What the shell needs ----
register({
  id: 'pyramid', title: 'Pyramid', eyebrow: 'Game 5 · cards blocked by cards',
  intro: 'Twenty-eight cards in a pyramid, each row overlapping the one above. Remove pairs that total 13: ace and queen, 2 and jack, and so on; a king goes alone. Only uncovered cards and the tops of the stock and the waste can be played. Click a card, then its partner; if it has only one, the pair goes at once. Click the stock to turn a card; to play the stock\u2019s top card, click its partner first.',
  hint: 'Two redeals. You may redeal more, but only a deal won within two counts.',
  viewBox: [560, 402], layout: LAYOUT, newGame: newPyramid, labels, marks, click,
  buttons: [{ label: 'Turn a card', run: turnStock, enabled: canTurn, primary: true }],
  message, finished: isWon,
  emptyStats: () => ({ won: 0, over: 0, best: null }),
  record: (t, s) => { if (!withinRule(t)) return void s.over++; s.won++; if (s.best === null || t.plays < s.best) s.best = t.plays; },
  counts: (t, s) => [[removed(t), 'Cards removed of 52'], [t.redeals, `Redeals · the rule allows ${REDEALS}`],
                     wonCount(s), [s.best === null ? '–' : s.best, 'Fewest plays to win']],
  test: { RULES, isWon, turnStock, canTurn, isFree }
});
})();
