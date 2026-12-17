// Solitaire Workbench by Marlin Eller
(() => {
// yukon.js: Yukon, from the rules in gameRules.txt (line 816):
// "One deck. 7 tableau piles, one to seven cards from left to right, the top card face up. Then 4 more
// cards are dealt face up to each of the six piles on the right. 4 foundations; aces are moved to them as
// they become available. Build the foundations up in suit to kings. Build tableau piles down in alternating
// color. Any face-up card can be moved to make a build, and all the cards covering it move with it,
// regardless of sequence. Empty tableaus may be filled with a king or a group headed by a king."

const PILES = 7, FOUNDATIONS = 4;                                   // said twice: in the script and for the layout
const SCRIPT = script(`
  1 deck shuffled
  4 foundations
  7 piles staircase deal  tops face-up
  piles  6 last  4 each deal-up        ( "4 additional cards dealt face up to each of the six piles on the right" )
rules:
  foundations build up in-suit
  empty foundations fill ace
  foundations one-at-a-time
  piles build down alternating
  empty piles fill king                ( "filled with a King or group of cards headed by a King" )
after:
  exposed turn over
  aces go up
  unneeded go up
`);

// ---- Deal and ACCESS: any face-up card, with every card on it, in sequence or not ----
function newYukon(seed, o) { const t = Table(seed); t.suits = o ? o.suits : 4; SCRIPT.setup(t); return t; }
const RULES = { runs: t => t.piles.flatMap(faceUpRuns), targets: t => oneEmptyOfEach([...t.foundations, ...t.piles]), accepts: SCRIPT.accepts, builds: SCRIPT.builds, after: settle, refuse: refuseWords };
function settle(t)         { SCRIPT.after(t, RULES); finishUp(t, RULES, isWon); }

// ---- Clicking ----
function click(t, p, c)    { if (p && !isWon(t)) clickPair(t, RULES, p, c); }
function refuseWords(t, p, c) { return c && c.up ? `Nothing will take the ${label(c)}${c === topOf(p) ? '' : ' and the cards on it'}.` : c ? 'That card is face down.' : 'Nothing can move there.'; }

// ---- Finishing ----
function foundationCount(t) { return t.foundations.reduce((n, p) => n + size(p), 0); }
function isWon(t)          { return foundationCount(t) === 52; }
function faceDownLeft(t)   { return t.cards.filter(c => !c.up).length; }
function upMove(t)         { return legalMoves(t, RULES).find(m => m.to.kind === 'foundation'); }
function oneUp(t)          { const m = upMove(t); if (m) playMove(t, RULES, m); }

// ---- Layout: foundations across the top; seven long piles below ----
const col = i => 40 + i * 80;
const LAYOUT = yukonLayout();
function yukonLayout()     { const L = {}; for (let i = 0; i < FOUNDATIONS; i++) L['foundation' + i] = { x: col(3 + i), y: 52, dx: 0, dy: 0 }; for (let i = 0; i < PILES; i++) L['pile' + i] = { x: col(i), y: 160, dx: 0, dy: 24, dyDown: 9 }; return L; }
function marks(t)          { return t.sel ? pairingMarks({}, t.sel) : {}; }

// ---- Words ----
function message(t)        { return isWon(t) ? `Won in ${t.plays} plays.` : t.sel ? choiceWords(t.sel) : t.note || idleWords(t); }
function choiceWords(s)    { const run = s.moves[0].run; return anchorIsSource(s) ? `Choose where the ${label(run[0])}${run.length > 1 ? ' and the cards on it go' : ' goes'}.` : 'Choose a card for this pile.'; }
function idleWords(t)      { return faceDownLeft(t) ? 'Click any face-up card to move it, with everything on it, onto a card one higher of the other color.' : 'Every card is face up: you are almost certain to win.'; }

// ---- What the shell needs ----
register({
  id: 'yukon', title: 'Yukon', eyebrow: 'Game 9 · any face-up card moves',
  intro: 'Klondike’s piles with no stock: all 52 cards are dealt, the six right-hand piles with four extra cards face up. Build piles down in alternating colors. Any face-up card can move with every card on it, whether or not those cards are in order. An empty pile takes a king, with whatever is on it.',
  hint: 'From your rules file: uncover the face-down cards as soon as you can, and do not empty a pile until you have a king to put there.',
  viewBox: [560, 780], layout: LAYOUT, newGame: newYukon, opening: settle, marks, click,
  buttons: [{ label: 'All to foundations', run: oneUp, enabled: t => !!upMove(t), repeat: true, primary: true }],
  message, finished: isWon,
  options: [suitsOption(4, 2)],
  emptyStats: () => ({ won: 0, best: null }),
  record: (t, s) => { s.won++; if (s.best === null || t.plays < s.best) s.best = t.plays; },
  counts: (t, s) => [[foundationCount(t), 'Cards on foundations'], [faceDownLeft(t), 'Cards still face down'],
                     [s.won, 'Deals won'], [s.best === null ? '–' : s.best, 'Fewest plays to win']],
  test: { RULES, isWon, settle }
});
})();
