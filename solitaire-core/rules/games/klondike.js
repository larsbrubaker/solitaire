// Solitaire Workbench by Marlin Eller
(() => {
// klondike.js: Klondike, written on cards.js, from the rules in gameRules.txt:
// "One deck. 7 tableau piles, one to seven cards from left to right. The top card is face up.
// 4 foundations. Aces are moved to the foundations as they become available.
// Build the foundations up in suit to kings. Build tableau piles down in alternating color.
// One card or a group in proper sequence can move from pile to pile. A closed card that
// becomes the top card turns over. Empty tableaus may be filled with a king or a group
// headed by a king. 3 cards at a time are turned over from the stock. Two redeals."

// ---- Places ----
const TURN = 3, REDEALS = 2, PILES = 7, FOUNDATIONS = 4;   // the counts are said twice: in the script and for the layout
const SCRIPT = script(`
  1 deck shuffled  waste
  4 foundations
  7 piles staircase deal  tops face-up
rules:
  foundations build up in-suit         ( "build the foundations up in suit to kings" )
  empty foundations fill ace
  foundations one-at-a-time
  piles build down alternating         ( "build tableau piles down in alternating color" )
  empty piles fill king                ( "empty tableaus may be filled with a king" )
after:
  exposed turn over                    ( "if a closed card becomes the top card, it turns over" )
  aces go up                           ( "aces are moved to the foundations as they become available" )
  unneeded go up
`);
function stock(t)          { return place(t, 'stock'); }
function waste(t)          { return place(t, 'waste'); }
function isFoundation(p)   { return p.kind === 'foundation'; }

// ---- Deal: a staircase of 1 to 7, top cards face up. Aces go up after the player has seen them. ----
function newKlondike(seed, o) { const t = Table(seed); t.suits = o ? o.suits : 4; t.redeals = 0; SCRIPT.setup(t); return t; }

// ---- ACCESS: the waste top, and any face-up pile card with the cards on it ----
function freeRuns(t)       { return [...wasteRun(t), ...t.piles.flatMap(faceUpRuns)]; }
function wasteRun(t)       { return isEmpty(waste(t)) ? [] : [[topOf(waste(t))]]; }

// ---- ACCEPT and what happens by itself come from the script ----
const RULES = { runs: freeRuns, targets: t => oneEmptyOfEach([...t.foundations, ...t.piles]), accepts: SCRIPT.accepts, builds: SCRIPT.builds, after: settle, refuse: refuseWords };
function settle(t)         { SCRIPT.after(t, RULES); finishUp(t, RULES, isWon); }

// ---- The stock: turn three, or flip the waste. Redeals are not limited; wins are. ----
function turnStock(t)      { if (!canTurn(t)) return; t.sel = null; t.note = null; isEmpty(stock(t)) ? flipWaste(t) : turnThree(t); settle(t); t.plays++; }
function turnThree(t)      { for (let i = 0; i < TURN && !isEmpty(stock(t)); i++) dealUp(stock(t), waste(t)); }
function flipWaste(t)      { say(t, 'waste flip'); t.redeals++; }
function canTurn(t)        { return !isEmpty(stock(t)) || !isEmpty(waste(t)); }
function withinRule(t)     { return t.redeals <= REDEALS; }

// ---- Clicking ----
function click(t, p, c)    { if (p && !isWon(t)) p === stock(t) ? turnStock(t) : clickPair(t, RULES, p, c); }
function refuseWords(t, p, c) { return c && c.up ? `Nothing will take the ${label(c)}.` : 'Nothing can move there.'; }

// ---- Finishing ----
function foundationCount(t) { return t.foundations.reduce((n, p) => n + size(p), 0); }
function isWon(t)          { return foundationCount(t) === 52; }
function upMove(t)         { return legalMoves(t, RULES).find(m => isFoundation(m.to)); }
function oneUp(t)          { const m = upMove(t); if (m) playMove(t, RULES, m); }

// ---- Layout: stock, waste, foundations across the top; seven piles below ----
const col = i => 40 + i * 80;
const LAYOUT = klondikeLayout();
function klondikeLayout() {
  const L = { stock: { x: col(0), y: 52, dx: 0, dy: 0 }, waste: { x: col(1), y: 52, dx: 18, dy: 0, fanLast: TURN } };
  for (let i = 0; i < FOUNDATIONS; i++) L['foundation' + i] = { x: col(3 + i), y: 52, dx: 0, dy: 0 };
  for (let i = 0; i < PILES; i++) L['pile' + i] = { x: col(i), y: 160, dx: 0, dy: 24, dyDown: 9 };
  return L;
}
function marks(t)          { return t.sel ? pairingMarks({}, t.sel) : {}; }

// ---- Words ----
function message(t)        { return isWon(t) ? wonWords(t) : t.sel ? choiceWords(t.sel) : t.note || idleWords(t); }
function wonWords(t)       { return withinRule(t) ? `Won in ${t.plays} plays.` : `All out, but with ${t.redeals} redeals. The rule allows two, so this one does not count as a win.`; }
function choiceWords(s)    { const run = s.moves[0].run; return anchorIsSource(s) ? `Choose where the ${label(run[0])}${run.length > 1 ? ' and the cards on it go' : ' goes'}.` : 'Choose a card for this pile.'; }
function idleWords(t)      { return t.redeals === REDEALS && isEmpty(stock(t)) ? 'Both redeals are used. You may turn the waste over again, but a win will not count.' : canTurn(t) ? 'Click a card, then where it goes. Click the stock to turn three.' : 'No moves left. Try a new deal.'; }

// ---- What the shell needs ----
register({
  id: 'klondike', title: 'Klondike', eyebrow: 'Game 3 · piles, runs and a stock',
  intro: 'Seven piles, a stock turned three at a time, and four foundations built up in suit from the aces. Build piles down in alternating colors and move a card with everything on it. Click a card, then where it goes; if it has only one place to go, it goes. Click the stock to turn three, or to turn the waste back over.',
  hint: 'Turn three, two redeals, aces go up by themselves. You may redeal more, but only a deal won within two redeals counts. Two suits (spades and hearts) still alternate colors; one suit cannot, since every card would be black.',
  options: [suitsOption(4, 2)],
  viewBox: [560, 600], layout: LAYOUT, newGame: newKlondike, opening: settle, marks, click,
  buttons: [
    { label: 'Turn three', run: turnStock, enabled: canTurn, primary: true },
    { label: 'All to foundations', run: oneUp, enabled: t => !!upMove(t), repeat: true }
  ],
  message, finished: isWon,
  emptyStats: () => ({ won: 0, over: 0, best: null }),
  record: (t, s) => { if (!withinRule(t)) return void s.over++; s.won++; if (s.best === null || t.plays < s.best) s.best = t.plays; },
  counts: (t, s) => [[foundationCount(t), 'Cards on foundations'], [t.redeals, `Redeals · the rule allows ${REDEALS}`],
                     wonCount(s), [s.best === null ? '–' : s.best, 'Fewest plays to win']],
  test: { RULES, isWon, turnStock, canTurn, isFoundation, settle }
});
})();
