// Solitaire Workbench by Marlin Eller
(() => {
// canfield.js: Canfield, from the rules in gameRules.txt (line 337):
// "13 cards are counted out; the top card is open. This is the reserve. The next four open cards are
// tableau piles. The next card is placed above: it is the starter card of the foundations, and the three
// cards of the same rank are placed next to it as soon as they become available. Build the foundations
// up in suit until each pile holds thirteen. Move cards between tableau piles, and from the reserve to a
// pile, in descending sequence of alternating colors, a single card or a set. An empty tableau is filled
// at once from the reserve. 3 cards at a time are turned from the stock, as many times as you wish."

const TURN = 3, PILES = 4, FOUNDATIONS = 4;                         // the counts are said twice: in the script and for the layout
const SCRIPTS = { starter: script(`
  1 deck shuffled  waste
  reserve  13 cards deal  top-up              ( "13 cards are counted out; the top card is open" )
  4 piles deal-up                             ( "the next four open cards are tableau piles" )
  4 foundations  first deal-up  base          ( "the next card is the starter card of the foundations" )
rules:
  foundations build up in-suit wrapping       ( "up in suit until each pile contains thirteen cards" )
  empty foundations fill base
  foundations one-at-a-time
  piles build down alternating                ( "descending sequence of alternating suit colors" )
  empty piles fill any                        ( only once the reserve is empty: until then it fills them )
after:
  exposed turn over
  starters go up                              ( "the three cards of the same rank ... as soon as they become available" )
  empty piles fill from reserve               ( "filled immediately with a card from the reserve pile" )
`),
// Oh Hell, as Marlin's mother played it alone: the same deal with no starter card; foundations always run ace to king.
  ace: script(`
  1 deck shuffled  waste
  reserve  13 cards deal  top-up
  4 piles deal-up
  4 foundations                               ( no starter card is dealt )
rules:
  foundations build up in-suit                ( ace to king, no wrapping )
  empty foundations fill ace
  foundations one-at-a-time
  piles build down alternating
  empty piles fill any
after:
  exposed turn over
  aces go up
  empty piles fill from reserve
`) };
function scriptOf(t)       { return SCRIPTS[t.start]; }
function startOption()     { return { id: 'start', label: 'Foundations', choices: [['Start at the dealt card (Canfield)', 'starter'], ['Start at aces (Oh Hell)', 'ace']], value: 'starter' }; }
function stock(t)          { return place(t, 'stock'); }
function waste(t)          { return place(t, 'waste'); }
function reserve(t)        { return place(t, 'reserve'); }
function isFoundation(p)   { return p.kind === 'foundation'; }

// ---- Deal: the script does it all; the starter card fixes the base rank ----
function newCanfield(seed, o) { const t = Table(seed); t.redeals = 0; t.start = o ? o.start : 'starter'; t.base = 1; scriptOf(t).setup(t); return t; }   // the starter card, if dealt, resets the base

// ---- ACCESS: the reserve's top, the waste's top, and any pile card with the cards on it ----
function freeRuns(t)       { return [...topRun(reserve(t)), ...topRun(waste(t)), ...t.piles.flatMap(p => p.cards.map(runFrom))]; }
function topRun(p)         { return isEmpty(p) || !topOf(p).up ? [] : [[topOf(p)]]; }
const RULES = { runs: freeRuns, targets: t => oneEmptyOfEach([...t.foundations, ...t.piles]), accepts: (p, run) => scriptOf(p.table).accepts(p, run), after: settle, refuse: refuseWords };
function settle(t)         { scriptOf(t).after(t, RULES); finishUp(t, RULES, isWon); }

// ---- The stock: turn three, or flip the waste, as often as you like ----
function turnStock(t)      { if (!canTurn(t)) return; t.sel = null; t.note = null; isEmpty(stock(t)) ? flipWaste(t) : turnThree(t); settle(t); t.plays++; }
function turnThree(t)      { for (let i = 0; i < TURN && !isEmpty(stock(t)); i++) dealUp(stock(t), waste(t)); }
function flipWaste(t)      { say(t, 'waste flip'); t.redeals++; }
function canTurn(t)        { return !isEmpty(stock(t)) || !isEmpty(waste(t)); }

// ---- Clicking ----
function click(t, p, c)    { if (p && !isWon(t)) p === stock(t) ? turnStock(t) : clickPair(t, RULES, p, c); }
function refuseWords(t, p, c) { return c && c.up ? `Nothing will take the ${label(c)}${c === topOf(p) ? '' : ' and the cards on it'}.` : 'Nothing can move there.'; }

// ---- Finishing: Canfield is scored by the cards on the foundations ----
function foundationCount(t) { return t.foundations.reduce((n, p) => n + size(p), 0); }
function isWon(t)          { return foundationCount(t) === 52; }
function upMove(t)         { return legalMoves(t, RULES).find(m => isFoundation(m.to)); }
function oneUp(t)          { const m = upMove(t); if (m) playMove(t, RULES, m); }

// ---- Layout: stock, waste and foundations across the top; reserve and four piles below ----
const col = i => 40 + i * 80;
const LAYOUT = canfieldLayout();
function canfieldLayout() {
  const L = { stock: { x: col(0), y: 52, dx: 0, dy: 0 }, waste: { x: col(1), y: 52, dx: 18, dy: 0, fanLast: TURN }, reserve: { x: col(0), y: 170, dx: 0, dy: 0.5 } };
  for (let i = 0; i < FOUNDATIONS; i++) L['foundation' + i] = { x: col(3 + i), y: 52, dx: 0, dy: 0 };
  for (let i = 0; i < PILES; i++) L['pile' + i] = { x: col(3 + i), y: 170, dx: 0, dy: 24 };
  return L;
}
function labels(t)         { return `<text class="tag" x="${col(0)}" y="222">RESERVE</text><text class="tag" x="${col(4.5)}" y="102">STARTING AT ${rankName(t.base)}</text>`; }
function marks(t)          { return t.sel ? pairingMarks({}, t.sel) : {}; }

// ---- Words ----
function message(t)        { return isWon(t) ? `Won in ${t.plays} plays.` : t.sel ? choiceWords(t.sel) : t.note || idleWords(t); }
function choiceWords(s)    { const run = s.moves[0].run; return anchorIsSource(s) ? `Choose where the ${label(run[0])}${run.length > 1 ? ' and the cards on it go' : ' goes'}.` : 'Choose a card for this place.'; }
function idleWords(t)      { return t.start === 'ace' ? 'Oh Hell: foundations go up in suit from the aces. Click a card, then where it goes; click the stock to turn three.' : `Foundations start at ${rankName(t.base)} and go up in suit, ${rankName(t.base)} … K, A … ${rankName(t.base === 1 ? 13 : t.base - 1)}. Click a card, then where it goes; click the stock to turn three.`; }

// ---- What the shell needs ----
register({
  id: 'canfield', title: 'Canfield', eyebrow: 'Game 8 · a base rank set by the deal',
  intro: 'A reserve of 13 with its top card open, four piles, and four foundations that start at the rank of the card dealt to the first one, then go up in suit, wrapping from king to ace. Build piles down in alternating colors, moving a card with the cards on it. An empty pile is filled at once from the reserve. Turn the stock three at a time, as often as you like.',
  hint: 'The reserve is the real enemy: getting it to empty is most of the game. Canfield is scored by the cards on the foundations. The Oh Hell option is Marlin’s mother’s game played alone: no starter card, foundations always ace to king.',
  viewBox: [560, 600], layout: LAYOUT, newGame: newCanfield, opening: settle, labels, marks, click,
  buttons: [
    { label: 'Turn three', run: turnStock, enabled: canTurn, primary: true },
    { label: 'All to foundations', run: oneUp, enabled: t => !!upMove(t), repeat: true }
  ],
  message, finished: isWon,
  options: [startOption()],
  emptyStats: () => ({ won: 0, best: null }),
  record: (t, s) => { s.won++; if (s.best === null || t.plays < s.best) s.best = t.plays; },
  counts: (t, s) => [[foundationCount(t), 'Cards on foundations'], [size(reserve(t)), 'Cards left in the reserve'],
                     [s.won, 'Deals won'], [s.best === null ? '–' : s.best, 'Fewest plays to win']],
  test: { RULES, isWon, turnStock, canTurn, settle }
});
})();
