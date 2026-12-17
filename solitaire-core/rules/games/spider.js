// Solitaire Workbench by Marlin Eller
(() => {
// spider.js: Spider, written on cards.js, from the rules in gameRules.txt:
// "Two decks (104 cards). 10 tableau piles; 54 cards are dealt to them (6 to the first four,
// 5 to the rest), top card face up. Build 8 sequences down in suit, king to ace, and move them
// to 8 foundations. Build tableau piles down regardless of suit. Groups of cards in sequence of
// the same suit may be moved as a unit. Empty tableaus take any card or group. Click the stock
// to deal one card onto each tableau pile; all gaps must be filled before the deal. No redeal."

// ---- Places ----
const PILES = 10, FOUNDATIONS = 8;                          // said twice: in the script and for the layout
const SCRIPT = script(`
  2 decks shuffled
  8 foundations
  10 piles  54 around deal  tops face-up   ( "6 cards to the first four piles and 5 to the rest" )
rules:
  piles build down any-suit            ( "build tableau piles down regardless of suit" )
  empty piles fill any                 ( "fill the space with any card or group of cards" )
after:
  exposed turn over
  full suits go up                     ( "8 sequences, king to ace, moved to 8 foundations" )
`);
function stock(t)          { return place(t, 'stock'); }

// ---- Deal: 54 cards, six to the first four piles and five to the rest; tops face up ----
function newSpider(seed, o) { const t = Table(seed); t.suits = o ? o.suits : 4; SCRIPT.setup(t); return t; }

// ---- ACCESS: a card and the cards on it, if they run down in one suit ----
function freeRuns(t)       { return t.piles.flatMap(suitRuns); }
function suitRuns(p)       { const a = p.cards, runs = []; for (let i = a.length - 1; i >= 0 && a[i].up; i--) { runs.push(a.slice(i)); if (i > 0 && !inSuitOn(a[i], a[i - 1])) break; } return runs; }
function inSuitOn(c, r)    { return r.up && oneLower(c, r) && sameSuit(c, r); }


// ---- One click plays the best pile: same suit, then any suit, then an empty pile ----
function rank(m)           { return isEmpty(m.to) ? 2 : sameSuit(m.run[0], topOf(m.to)) ? 0 : 1; }
const RULES = { runs: freeRuns, targets: t => oneEmptyOfEach(t.piles), accepts: SCRIPT.accepts, after: settle, rank, refuse: refuseWords };

function settle(t)         { SCRIPT.after(t, RULES); finishUp(t, RULES, isWon); }

// ---- The stock: one card onto every pile, once no pile is empty ----
function dealRow(t)        { if (!canDeal(t)) return; t.sel = null; t.note = null; say(t, 'piles deal-up'); settle(t); t.plays++; }
function canDeal(t)        { return !isEmpty(stock(t)) && !t.piles.some(isEmpty); }
function dealsLeft(t)      { return size(stock(t)) / PILES; }

// ---- Clicking ----
function click(t, p, c)    { if (!p || isWon(t)) return; p === stock(t) ? stockClick(t) : clickPair(t, RULES, p, c); }
function stockClick(t)     { canDeal(t) ? dealRow(t) : (t.note = isEmpty(stock(t)) ? 'The stock is empty.' : 'Fill every empty pile before dealing.'); }
function refuseWords(t, p, c) { return !c || !c.up ? 'Nothing can move there.' : suitRuns(p).some(r => r[0] === c) ? `Nothing will take the ${label(c)}${c === topOf(p) ? '' : ' and the cards on it'}.` : `The cards on the ${label(c)} are not all one suit.`; }

// ---- Finishing ----
function suitsDone(t)      { return t.foundations.filter(p => !isEmpty(p)).length; }
function isWon(t)          { return suitsDone(t) === FOUNDATIONS; }

// ---- Layout: stock and eight foundations across the top; ten piles below ----
const col = i => 32 + i * 56;
const LAYOUT = spiderLayout();
function spiderLayout() {
  const L = { stock: { x: col(0), y: 52, dx: 0.3, dy: 0 } };
  for (let i = 0; i < FOUNDATIONS; i++) L['foundation' + i] = { x: col(2 + i), y: 52, dx: 0, dy: 0 };
  for (let i = 0; i < PILES; i++) L['pile' + i] = { x: col(i), y: 150, dx: 0, dy: 20, dyDown: 7 };
  return L;
}
function marks(t)          { return t.sel ? pairingMarks({}, t.sel) : {}; }

// ---- Words ----
function message(t)        { return isWon(t) ? `Won in ${t.plays} plays.` : t.sel ? choiceWords(t.sel) : t.note || idleWords(t); }
function choiceWords(s)    { const run = s.moves[0].run; return anchorIsSource(s) ? `Choose where the ${label(run[0])}${run.length > 1 ? ' and the cards on it go' : ' goes'}.` : 'Choose a card for this pile.'; }
function idleWords(t)      { return t.piles.some(isEmpty) && !isEmpty(stock(t)) ? 'Fill every empty pile before dealing a row.' : !isEmpty(stock(t)) ? 'Click a card to move it with the same-suit cards on it. Click the stock to deal a row.' : legalMoves(t, RULES).length ? 'The stock is spent. Keep building.' : 'No moves left. Try a new deal.'; }

// ---- What the shell needs ----
register({
  id: 'spider', title: 'Spider', eyebrow: 'Game 6 · two decks, runs of one suit',
  intro: 'Two decks in ten piles. Build down regardless of suit, but only a run of one suit moves as a unit. A full suit from king to ace goes up by itself. Click a card to move it, with the same-suit cards on it, to its best pile; click a pile first to choose. Click the stock to deal one card onto every pile, once no pile is empty.',
  hint: 'Two decks, no redeal. Choose 1, 2 or 4 suits below; only the deck changes, and each keeps its own stats.',
  options: [suitsOption(4, 2, 1)],
  viewBox: [592, 820], layout: LAYOUT, newGame: newSpider, marks, click,
  buttons: [{ label: 'Deal a row', run: dealRow, enabled: canDeal, primary: true }],
  message, finished: isWon,
  emptyStats: () => ({ won: 0, best: null }),
  record: (t, s) => { s.won++; if (s.best === null || t.plays < s.best) s.best = t.plays; },
  counts: (t, s) => [[suitsDone(t), `Suits done of 8 \u00b7 ${t.suits}-suit game`], [dealsLeft(t), 'Rows left to deal'],
                     [s.won, 'Deals won'], [s.best === null ? '–' : s.best, 'Fewest plays to win']],
  test: { RULES, isWon, dealRow, canDeal, suitRuns }
});
})();
