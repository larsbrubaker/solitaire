// Solitaire Workbench by Marlin Eller
// sthelena.js: St. Helena, from the rules in gameRules.txt (line 759):
// "Two decks. 12 tableau piles of 8 cards and 8 foundations. An Ace and King of each suit are removed to form the
// foundations. Build the aces up in suit to kings and the kings down in suit to aces. Build piles up or down
// regardless of suit; only top cards are available for the foundations. In the first deal, top-row cards play to
// the Ace foundations only, bottom-row cards to the King foundations only, side piles anywhere; on redeals these
// restrictions no longer apply. Only a Queen on a King (and vice versa); only a 2 on an Ace (and vice versa). Empty
// piles cannot be filled. Click the stock to rearrange the piles. Two redeals; piles are gathered up in reverse
// order of dealing."
//
// A reading: the redeal deals the gathered cards round the twelve piles again, one at a time, until all are out.
// A reading: the first-deal restriction is about the foundations only ("played to the Ace foundations only"); building
// between piles is free ("you may build tableau piles up or down"). It goes by the pile a card is played from, so a
// top-row card moved onto a side pile may then go to either foundation: the side piles are the way round it.
// Piles fan 18px apart so every index reads; a pile built long squeezes and opens the lens.
register(standardGame({
  id: 'sthelena', title: 'St. Helena', eyebrow: 'Game 49 · rows that matter only in the first deal',
  script: script(`
    2 decks shuffled
    8 foundations
    stock aces one-each   foundations 4 first  start   ( "an Ace and King of each suit are removed from the deck" )
    stock kings one-each  foundations 4 last   start
    12 piles  4 across  96 around deal-up        ( "12 tableau piles with 8 cards per pile": a top row, a bottom row, and the sides )
  access:
    piles top
  rules:
    foundations from-ace build up in-suit unless-bottom-row   ( "cards from the bottom row ... can be played to the King foundations only" )
    foundations from-king build down in-suit unless-top-row   ( "cards from the top row ... can be played to the Ace foundations only" )
    foundations one-at-a-time
    piles build up-or-down                       ( "up or down regardless of suit"; no wrap: "only a Queen may be built on a King" )
    piles macros                                 ( a build moves as the single moves that would carry it )
  `),
  turn: 'piles reversed flip  piles around deal-up', redeal: 'piles reversed flip  piles around deal-up', redeals: 2, turnLabel: 'Redeal',
  layout: (() => { const L = { stock: { x: 44, y: 60, dx: 0, dy: 0 } }; for (let i = 0; i < 4; i++) { L['pile' + i] = { x: 210 + i * 90, y: 50, dx: 0, dy: 18, fit: 130 }; L['pile' + (4 + i)] = { x: 210 + i * 90, y: 520, dx: 0, dy: 18, fit: 130 }; L['foundation' + i] = { x: 210 + i * 90, y: 275, dx: 0, dy: 0 }; L['foundation' + (4 + i)] = { x: 210 + i * 90, y: 385, dx: 0, dy: 0 }; } L.pile8 = { x: 44, y: 250, dx: 0, dy: 18, fit: 260 }; L.pile9 = { x: 114, y: 250, dx: 0, dy: 18, fit: 260 }; L.pile10 = { x: 556, y: 250, dx: 0, dy: 18, fit: 260 }; L.pile11 = { x: 626, y: 250, dx: 0, dy: 18, fit: 260 }; return L; })(),
  labels: t => `<text class="tag" x="44" y="112">REDEAL</text><text class="tag" x="345" y="232">ACES UP</text><text class="tag" x="345" y="442">KINGS DOWN</text>` + (t.redeals ? '' : '<text class="tag" x="345" y="324">FIRST DEAL: TOP ROW TO ACES ONLY</text><text class="tag" x="345" y="340">BOTTOM ROW TO KINGS ONLY</text>'),
  viewBox: [680, 700],
  idle: t => (t.redeals ? '' : 'First deal: top-row cards go only to the ace foundations, bottom-row cards only to the king foundations. ') + 'Build piles up or down regardless of suit; queen on king and two on ace, never round the corner.',
  intro: 'Two decks. The aces and kings start eight foundations in the middle: aces build up in suit, kings down. Twelve piles of eight surround them, a row above, a row below and two at each side. Build piles up or down regardless of suit, without going round the corner. In the first deal only, the top row may play only to the aces and the bottom row only to the kings. Two redeals gather the piles and deal them round again.',
  hint: 'The first-deal restriction is the twist: after the first redeal any card goes anywhere.'
}));
