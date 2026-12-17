// Solitaire Workbench by Marlin Eller
(() => {
// acesup.js: Aces Up, from the rules in gameRules.txt (line 36):
// "One deck. One foundation and 4 tableau piles. Four cards are dealt from the stock, one on each pile.
// The top card of each pile is available. If two or more top cards have the same suit, discard all but
// the highest-ranking to the foundation. Aces are the highest rank. Spaces may be filled by any top card
// from another pile. Click the stock to deal the next four cards on the piles. No redeal. Wins are rare.
// The object: discard all cards but the four aces, one ace on each pile."

const PILES = 4;                                                    // said twice: in the script and for the layout
const SCRIPT = script(`
  1 deck shuffled  discard
  4 piles deal-up                      ( "four cards are dealt from the stock, one on each pile" )
rules:
  discard take beaten aces-high        ( "discard all of that suit but the highest; aces are highest" )
  empty piles fill any                 ( "spaces may be filled by any top card from other tableau" )
`);
function stock(t)          { return place(t, 'stock'); }
function discard(t)        { return place(t, 'discard'); }

// ---- Deal and ACCESS: the top card of each pile ----
function newAcesUp(seed, o) { const t = Table(seed); t.suits = o ? o.suits : 4; SCRIPT.setup(t); return t; }
function tops(t)           { return t.piles.filter(p => !isEmpty(p)).map(p => [topOf(p)]); }
function rank(m)           { return m.to.kind === 'discard' ? 0 : 1; }   // one click discards if it can
const RULES = { runs: tops, targets: t => [discard(t), ...oneEmptyOfEach(t.piles)], accepts: SCRIPT.accepts, rank, refuse: refuseWords };

// ---- The stock: one card onto every pile ----
function dealRow(t)        { if (!canDeal(t)) return; t.sel = null; t.note = null; say(t, 'piles deal-up'); t.plays++; }
function canDeal(t)        { return !isEmpty(stock(t)); }

// ---- Clicking ----
function click(t, p, c)    { if (!p || isWon(t)) return; p === stock(t) ? dealRow(t) : clickPair(t, RULES, p, c); }
function refuseWords(t, p, c) { return !c ? 'Nothing can move there.' : c !== topOf(c.place) ? 'Only a top card can be played.' : ace(c) ? 'An ace is never discarded: it is the highest card.' : `No higher ${suitGlyph(c.suit)} is showing on another pile.`; }

// ---- Finishing: four aces left, one on each pile ----
function onTable(t)        { return t.piles.reduce((n, p) => n + size(p), 0); }
function isWon(t)          { return isEmpty(stock(t)) && onTable(t) === 4 && t.piles.every(p => size(p) === 1 && ace(topOf(p))); }

// ---- Layout: stock and discard across the top; four piles below ----
const col = i => 50 + i * 80;
const LAYOUT = acesUpLayout();
function acesUpLayout()    { const L = { stock: { x: col(0), y: 52, dx: 0.4, dy: 0 }, discard: { x: col(3), y: 52, dx: 0.2, dy: 0 } }; for (let i = 0; i < PILES; i++) L['pile' + i] = { x: col(i), y: 170, dx: 0, dy: 26 }; return L; }
function labels()          { return `<text class="tag" x="${col(0)}" y="102">STOCK</text><text class="tag" x="${col(3)}" y="102">DISCARD</text>`; }
function marks(t)          { return t.sel ? pairingMarks({}, t.sel) : {}; }

// ---- Words ----
function message(t)        { return isWon(t) ? 'Won: four aces, one on each pile.' : t.sel ? `Choose where the ${label(t.sel.moves[0].run[0])} goes.` : t.note || idleWords(t); }
function idleWords(t)      { return legalMoves(t, RULES).some(m => m.to.kind === 'discard') ? 'Click a top card to discard it: a higher card of its suit is showing.' : canDeal(t) ? 'Nothing to discard. Move a card into an empty pile, or click the stock to deal four.' : `The stock is empty. ${onTable(t)} cards are left on the table.`; }

// ---- What the shell needs ----
register({
  id: 'acesup', title: 'Aces Up', eyebrow: 'Game 10 · a card beaten by another pile',
  intro: 'Four piles, one card dealt to each from the stock. Discard a top card when a higher card of the same suit shows on top of another pile; aces are highest, so they are never discarded. Any top card may move into an empty pile. When nothing more can go, click the stock to deal four more. Win by ending with only the four aces, one on each pile.',
  hint: 'Wins are rare. An empty pile is precious: use it to dig out a buried card that will beat something.',
  viewBox: [360, 640], layout: LAYOUT, newGame: newAcesUp, labels, marks, click,
  buttons: [{ label: 'Deal four', run: dealRow, enabled: canDeal, primary: true }],
  message, finished: isWon,                                         // no suits option: with fewer suits a simple player wins 86% (2) or 98% (1)
  emptyStats: () => ({ won: 0, best: null }),
  record: (t, s) => { s.won++; if (s.best === null || t.plays < s.best) s.best = t.plays; },
  counts: (t, s) => [[size(discard(t)), 'Discarded of 48'], [size(stock(t)), 'Cards in the stock'],
                     [s.won, 'Deals won'], [s.best === null ? '–' : s.best, 'Fewest plays to win']],
  test: { RULES, isWon, dealRow, canDeal }
});
})();
