// Solitaire Workbench by Marlin Eller
(() => {
// spoilt.js: Spoilt, from the rules in gameRules.txt (line 701):
// "One stripped deck (32 cards): the 2, 3, 4, 5 and 6 of each suit are removed. 28 cards are dealt face up in 4
// rows of seven (not overlapped); the rest form a stock. The columns are numbered 8 to 14; each corresponds to a
// rank from eight to Ace, and the leftmost column is reserved for sevens. Each row corresponds to one suit, in any
// order. The top card of the stock is turned up and moved to the place matching its rank and suit; it goes
// underneath that pile, whose top card is turned up and moved to its own place, and so on. A seven goes to the
// leftmost place of its row; then the next card is turned up from the stock. Continue until all sevens are placed.
// If the last seven turns up before the others are in order, any other down-cards already in their proper places
// may be turned. No redeal."
//
// A reading: the cards must be dealt face down, since the rules turn each one up; and each row's suit is fixed
// in advance (spades, hearts, diamonds, clubs), "in any order" meaning only that the order does not matter.
// Like Clock, every move is forced.

const ROWS = 4, COLS = 8;                                           // column 0 for the sevens, then 8 9 10 J Q K A
const SCRIPT = script(`
  1 deck stripped shuffled                     ( "one stripped deck (32 cards)" )
`);
const homeCol = r => r === 7 ? 0 : r === 1 ? 7 : r - 7;            // 8 is column 1 ... K column 6, the ace column 7
function cell(t, r, c)     { return place(t, 's' + r + '_' + c); }
function home(t, c)        { return cell(t, SUITS.indexOf(c.suit), homeCol(c.rank)); }
function hand(t)           { return place(t, 'hand'); }
function stock(t)          { return place(t, 'stock'); }

// ---- Deal: 28 face down into the seven rank columns; the sevens' column starts empty ----
function newSpoilt(seed)   { const t = Table(seed); SCRIPT.setup(t); addPlace(t, 'hand'); addPlace(t, 'aside');
                             for (let r = 0; r < ROWS; r++) for (let c = 0; c < COLS; c++) addPlace(t, 's' + r + '_' + c);
                             for (let r = 0; r < ROWS; r++) for (let c = 1; c < COLS; c++) deal(stock(t), cell(t, r, c)); return t; }

// ---- One step: turn a stock card, or put the card in hand home and take up the card it displaces ----
function step(t)           { if (t.over) return; isEmpty(hand(t)) ? (isEmpty(stock(t)) ? finish(t) : dealUp(stock(t), hand(t))) : goHome(t, topOf(hand(t))); t.plays++; }
function goHome(t, c)      { const h = home(t, c); if (isEmpty(h)) return move([c], h); const d = topOf(h); move([d], place(t, 'aside')); move([c], h); move([d], hand(t)); faceUp(d); }   // "moved underneath the pile and the top card of this pile is turned up"
function finish(t)         { t.over = true; t.cards.filter(c => !c.up && c.place.name.startsWith('s') && home(t, c) === c.place).forEach(faceUp); t.won = isWon(t); }   // "you can turn any other down-cards that are already in their proper places"
function isWon(t)          { return t.cards.filter(c => c.rank === 1 || c.rank >= 7).every(c => c.up && home(t, c) === c.place); }
function placed(t)         { return t.cards.filter(c => c.up && c.place.name.startsWith('s') && home(t, c) === c.place).length; }
function sevens(t)         { return t.cards.filter(c => c.rank === 7 && c.place === home(t, c)).length; }

// ---- Layout: four suit rows, the sevens' column then 8 to A; stock and the card in hand to the right ----
const LAYOUT = spoiltLayout();
function spoiltLayout()    { const L = { stock: { x: 690, y: 80, dx: 0.4, dy: 0 }, hand: { x: 690, y: 220, dx: 0, dy: 0 } }; for (let r = 0; r < ROWS; r++) for (let c = 0; c < COLS; c++) L['s' + r + '_' + c] = { x: 50 + c * 74 + (c ? 14 : 0), y: 70 + r * 92, dx: 0, dy: 0 }; return L; }
function labels()          { return ['7', '8', '9', '10', 'J', 'Q', 'K', 'A'].map((n, c) => `<text class="tag" x="${50 + c * 74 + (c ? 14 : 0)}" y="18">${n}</text>`).join('') + SUITS.map((s, r) => `<text class="tag" x="10" y="${76 + r * 92}">${suitGlyph(s)}</text>`).join('') + '<text class="tag" x="690" y="132">STOCK</text><text class="tag" x="690" y="272">IN HAND</text>'; }

// ---- Words ----
function message(t)        { return t.over ? (t.won ? 'Won: every card is in its place.' : `The last seven is home with ${32 - placed(t)} cards out of place.`) : isEmpty(hand(t)) ? 'Click to turn the next stock card.' : `Click to put the ${label(topOf(hand(t)))} in its place.`; }

register({
  id: 'spoilt', title: 'Spoilt', eyebrow: 'Game 51 · Clock on a stripped deck',
  intro: 'Thirty-two cards, seven to ace. Twenty-eight lie face down in four rows, one row per suit, one column per rank from eight to ace, with an empty column on the left for the sevens. Turn a stock card and put it in its place; the card there comes up and goes to its own place, and so on, until a seven ends the chain and the next stock card starts a new one. Win if everything is in place when the last seven lands.',
  hint: 'Like Clock, there are no choices: tap the board to step, or play to the end.',
  viewBox: [760, 440], layout: LAYOUT, newGame: newSpoilt, labels,
  marks: t => t.over || isEmpty(hand(t)) ? {} : { [home(t, topOf(hand(t))).name]: 'm-next' },
  click: t => step(t), space: step,
  buttons: [
    { label: 'Next card', run: step, enabled: t => !t.over, primary: true },
    { label: 'Play to the end', run: step, enabled: t => !t.over, repeat: true }
  ],
  message, finished: t => !!t.over,
  emptyStats: () => ({ played: 0, won: 0 }),
  record: (t, s) => { s.played++; if (t.won) s.won++; },
  counts: (t, s) => [[placed(t), 'Cards in place of 32'], [sevens(t), 'Sevens home of 4'], [s.played, 'Deals finished'], [s.won, 'Deals won']],
  test: { step, isWon }
});
})();
