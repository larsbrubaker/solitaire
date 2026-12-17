// Solitaire Workbench by Marlin Eller
(() => {
// lucie.js: La Belle Lucie, from the rules in gameRules.txt (line 558):
// "Seventeen fans of three cards each, with a single card counting as an eighteenth fan. Only the top card of
// each fan can be played. Aces are moved to the foundations and built up by suit. Cards are moved to other fans
// by suit in descending order. When a fan becomes empty it cannot be filled again, even with a king. Once all
// moves are exhausted, the whole tableau is reshuffled and redealt in fans of three, the remainder a separate
// fan. Only two reshuffles are allowed. Won when all cards are on the foundations."

const FANS = 18, RESHUFFLES = 2;                                    // said twice: in the script and for the layout
const SCRIPT = script(`
  1 deck shuffled
  4 foundations
  18 piles  3 at-a-time deal-up        ( "seventeen fans of three, with a single card as an eighteenth fan" )
rules:
  foundations build up in-suit
  empty foundations fill ace
  piles build down in-suit             ( "moved to other fans by suit in descending order" )
after:                                 ( no fill line for piles: "an empty fan cannot be filled again, even with a king" )
  aces go up                           ( "any aces are moved to the foundations" )
`);
const RESHUFFLE = 'piles gather shuffled  piles 3 at-a-time deal-up';   // "the entire tableau is reshuffled and redealt, again in fans of three"
function stock(t)          { return place(t, 'stock'); }

// ---- Deal and ACCESS: the top card of each fan ----
function newLucie(seed)    { const t = Table(seed); t.redeals = 0; SCRIPT.setup(t); return t; }
function tops(t)           { return t.piles.filter(p => !isEmpty(p)).map(p => [topOf(p)]); }
function rank(m)           { return m.to.kind === 'foundation' ? 0 : 1; }
const RULES = { runs: tops, targets: t => [...oneEmptyOfEach(t.foundations), ...t.piles], accepts: SCRIPT.accepts, rank, after: settle, refuse: refuseWords };
function settle(t)         { SCRIPT.after(t, RULES); }

// ---- Reshuffle: gather the fans, shuffle, deal them out in threes again. Two count; more are allowed. ----
function reshuffle(t)      { if (!canReshuffle(t)) return; t.sel = null; t.note = null; say(t, RESHUFFLE); settle(t); t.redeals++; t.plays++; }
function canReshuffle(t)   { return !isWon(t) && onTable(t) > 0; }
function withinRule(t)     { return t.redeals <= RESHUFFLES; }

// ---- Clicking ----
function click(t, p, c)    { if (p && !isWon(t)) clickPair(t, RULES, p, c); }
function refuseWords(t, p, c) { return !c ? (p.kind === 'pile' ? 'An empty fan stays empty, even for a king.' : 'Nothing can move there.') : c !== topOf(c.place) ? 'Only the top card of a fan can be played.' : `Nothing will take the ${label(c)}: it needs the card one higher in its suit, or its foundation to be at the card below.`; }

// ---- Finishing ----
function foundationCount(t) { return t.foundations.reduce((n, p) => n + size(p), 0); }
function onTable(t)        { return t.piles.reduce((n, p) => n + size(p), 0); }
function isWon(t)          { return foundationCount(t) === 52; }
function upMove(t)         { return legalMoves(t, RULES).find(m => m.to.kind === 'foundation'); }
function oneUp(t)          { const m = upMove(t); if (m) playMove(t, RULES, m); }

// ---- Layout, landscape: foundations across the top right; eighteen fans in three rows of six ----
const FAN_Y = i => 186 + Math.floor(i / 6) * 96;   // three rows of six; along a row the fans flow, each pushing the next
const LAYOUT = lucieLayout();
function lucieLayout()     { const L = { stock: { x: 44, y: 60, dx: 0.2, dy: 0 } }; for (let i = 0; i < 4; i++) L['foundation' + i] = { x: 470 + i * 80, y: 60, dx: 0, dy: 0 }; for (let i = 0; i < FANS; i++) L['pile' + i] = { x: 44, y: FAN_Y(i), dx: 21, dy: 0, flow: 'row' + Math.floor(i / 6) }; return L; }
function labels(t)         { return t.redeals ? `<text class="tag" x="19" y="112" style="text-anchor: start">RESHUFFLED ${t.redeals}×</text>` : ''; }   // left-aligned under the stock, so a long count is not cut off
function marks(t)          { return t.sel ? pairingMarks({}, t.sel) : {}; }

// ---- Words ----
function message(t)        { return isWon(t) ? wonWords(t) : t.sel ? choiceWords(t.sel) : t.note || idleWords(t); }
function wonWords(t)       { return withinRule(t) ? `Won in ${t.plays} plays.` : `All up, but with ${t.redeals} reshuffles. The rule allows two, so this one does not count as a win.`; }
function choiceWords(s)    { return anchorIsSource(s) ? `Choose where the ${label(s.moves[0].run[0])} goes.` : 'Choose a card for this place.'; }
function idleWords(t)      { return legalMoves(t, RULES).length ? 'Play a fan’s top card onto the card one higher in its suit, or up to its foundation. Empty fans stay empty.' : `No moves. Reshuffle to gather the fans and deal them again in threes (${Math.max(0, RESHUFFLES - t.redeals)} left within the rule).`; }

// ---- What the shell needs ----
register({
  id: 'lucie', title: 'La Belle Lucie', eyebrow: 'Game 16 · a redeal that reshuffles',
  intro: 'Seventeen fans of three and one single card, all face up. Only the top card of a fan plays: up to its foundation (aces start them), or onto the card one higher in the same suit. An empty fan can never be filled. When you are stuck, reshuffle: the fans are gathered, shuffled and dealt again in threes. Two reshuffles are allowed.',
  hint: 'A king buried in a fan blocks everything under it of its suit; the reshuffles are mostly for freeing them.',
  viewBox: [830, 440], layout: LAYOUT, newGame: newLucie, opening: settle, labels, marks, click,
  buttons: [
    { label: 'Reshuffle', run: reshuffle, enabled: canReshuffle, primary: true },
    { label: 'All to foundations', run: oneUp, enabled: t => !!upMove(t), repeat: true }
  ],
  message, finished: isWon,
  emptyStats: () => ({ won: 0, over: 0, best: null }),
  record: (t, s) => { if (!withinRule(t)) return void s.over++; s.won++; if (s.best === null || t.plays < s.best) s.best = t.plays; },
  counts: (t, s) => [[foundationCount(t), 'Cards on foundations'], [t.redeals, `Reshuffles · the rule allows ${RESHUFFLES}`],
                     wonCount(s), [s.best === null ? '–' : s.best, 'Fewest plays to win']],
  test: { RULES, isWon, reshuffle, canReshuffle, settle }
});
})();
