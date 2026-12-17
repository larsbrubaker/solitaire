// Solitaire Workbench by Marlin Eller
(() => {
// golf.js: Golf, from the rules in gameRules.txt:
// "One deck. 7 tableau piles and one foundation. 35 cards are dealt to the 7 piles; the 36th is moved
// to the foundation. Build all cards on the foundation up or down regardless of suit, wrapping from
// King to Ace and from Ace to King. Move the exposed cards from the piles to the foundation; you cannot
// move cards from one pile to another. Click the stock to deal a card to the foundation. No redeal."

const PILES = 7;                                                    // said twice: in the script and for the layout
const SCRIPT = script(`
  1 deck shuffled
  1 foundation
  7 piles  35 around deal-up
  foundation deal-up                   ( "the 36th card is moved to the foundation" )
rules:
  foundations build up-or-down any-suit wrapping
`);
function stock(t)          { return place(t, 'stock'); }
function foundation(t)     { return t.foundations[0]; }

// ---- Deal and ACCESS: the exposed card of each pile, and nothing moves between piles ----
function newGolf(seed)     { const t = Table(seed); SCRIPT.setup(t); return t; }
function exposed(t)        { return t.piles.filter(p => !isEmpty(p)).map(p => [topOf(p)]); }
const RULES = { runs: exposed, targets: t => t.foundations, accepts: SCRIPT.accepts, refuse: refuseWords };

// ---- The stock: one card onto the foundation ----
function turnStock(t)      { if (!canTurn(t)) return; t.sel = null; t.note = null; say(t, 'foundation deal-up'); t.plays++; }
function canTurn(t)        { return !isEmpty(stock(t)); }

// ---- Clicking ----
function click(t, p, c)    { if (!p || isOver(t)) return; p === stock(t) ? turnStock(t) : clickPair(t, RULES, p, c); }
function refuseWords(t, p, c) { return !c ? 'Nothing can move there.' : c !== topOf(c.place) ? 'Only the exposed card of a pile can be played.' : c.place.kind === 'foundation' ? 'Click a pile’s exposed card, or the stock.' : `The ${label(c)} is not one above or below the ${label(topOf(foundation(t)))}.`; }

// ---- Finishing: clear the table; the score is the cards left on it ----
function left(t)           { return t.piles.reduce((n, p) => n + size(p), 0); }
function isWon(t)          { return left(t) === 0; }
function isOver(t)         { return isWon(t) || (!canTurn(t) && !legalMoves(t, RULES).length); }

// ---- Layout: seven fanned piles; stock and foundation below ----
const col = i => 40 + i * 70;
const LAYOUT = golfLayout();
function golfLayout()      { const L = { stock: { x: col(2), y: 300, dx: 0.4, dy: 0 }, foundation0: { x: col(4), y: 300, dx: 16, dy: 0, fanLast: 3 } }; for (let i = 0; i < PILES; i++) L['pile' + i] = { x: col(i), y: 52, dx: 0, dy: 26 }; return L; }
function labels()          { return `<text class="tag" x="${col(2)}" y="350">STOCK</text><text class="tag" x="${col(4) + 16}" y="350">FOUNDATION</text>`; }
function marks(t)          { return t.sel ? pairingMarks({}, t.sel) : {}; }

// ---- Words ----
function message(t)        { return isWon(t) ? `Cleared, with ${size(stock(t))} cards left in the stock.` : t.sel ? 'Choose a card for the foundation.' : t.note || idleWords(t); }
function idleWords(t)      { const n = legalMoves(t, RULES).length; return n ? 'Click an exposed card one above or below the foundation card. Kings and aces wrap.' : canTurn(t) ? 'Nothing fits. Click the stock to turn a card onto the foundation.' : `No moves left. ${left(t)} cards remain on the table.`; }

// ---- What the shell needs ----
register({
  id: 'golf', title: 'Golf', eyebrow: 'Game 7 · up or down, wrapping',
  intro: 'Seven piles of five, all face up, and one foundation. Play the exposed card of any pile onto the foundation if it is one above or one below the foundation card, regardless of suit; a king goes on an ace and an ace on a king. Cards never move between piles. When nothing fits, click the stock to turn a card onto the foundation. Clear the table to win.',
  hint: 'Like golf, the score is what is left: the fewest cards remaining on the table is best. Plan runs that go up and then down again.',
  viewBox: [520, 370], layout: LAYOUT, newGame: newGolf, labels, marks, click,
  buttons: [{ label: 'Turn a card', run: turnStock, enabled: canTurn, primary: true }],
  message, finished: isOver,
  emptyStats: () => ({ played: 0, won: 0, best: null }),
  record: (t, s) => { s.played++; if (isWon(t)) s.won++; const score = isWon(t) ? -size(stock(t)) : left(t); if (s.best === null || score < s.best) s.best = score; },
  counts: (t, s) => [[left(t), 'Cards left on the table'], [size(stock(t)), 'Cards in the stock'],
                     [`${s.won} of ${s.played}`, 'Deals cleared'], [s.best === null ? '–' : s.best < 0 ? `cleared, ${-s.best} spare` : s.best, 'Best']],
  test: { RULES, isWon, isOver, turnStock, canTurn }
});
})();
