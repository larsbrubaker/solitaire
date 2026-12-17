// Solitaire Workbench by Marlin Eller
// agnes.js: Agnes, from the rules in gameRules.txt (line 86):
// "One deck. 28 cards are dealt to 7 tableau piles, one to seven from left to right. The 29th card is placed
// above: the starter card of the foundations; the three other cards of that rank go next to it as they become
// available. Build the foundations up in color (black on black, red on red) to kings. Top cards of the piles
// are available. Build piles down by the same color; one card or a group in proper sequence can be moved.
// Empty tableaus take any card or group. Click the stock to deal one card on each pile. No redeal."
register(standardGame({
  id: 'agnes', title: 'Agnes', eyebrow: 'Game 21 · up and down in color',
  script: script(`
    1 deck shuffled
    7 piles staircase deal-up                    ( "28 cards ... one to seven from left to right" )
    4 foundations  first deal-up  base           ( "the 29th card ... will be a starter card of the foundation" )
  access:
    piles builds                                 ( "one card or group of cards in the proper sequence can be moved" )
  rules:
    foundations build up in-color wrapping       ( "up in color: black on black, red on red" )
    empty foundations fill base
    foundations one-at-a-time
    piles build down in-color                    ( "build tableau piles down by the same color" )
    empty piles fill any
  after:
    starters go up                               ( "placed next to it during play as they become available" )
  `),
  turn: 'piles deal-up', turnLabel: 'Deal a row',  // "click on the stock pile to deal one card on each tableau pile"; no redeal
  layout: (() => { const col = i => 40 + i * 76, L = { stock: { x: col(0), y: 52, dx: 0.4, dy: 0 } }; for (let i = 0; i < 4; i++) L['foundation' + i] = { x: col(3 + i), y: 52, dx: 0, dy: 0 }; for (let i = 0; i < 7; i++) L['pile' + i] = { x: col(i), y: 166, dx: 0, dy: 24 }; return L; })(),
  labels: t => `<text class="tag" x="40" y="104">STOCK</text><text class="tag" x="382" y="104">STARTING AT ${rankName(t.base)}, UP IN COLOR</text>`,
  viewBox: [560, 590],
  idle: t => `Foundations start at ${rankName(t.base)} and go up in color, wrapping from king to ace. Build piles down in the same color.`,
  intro: 'Seven piles of one to seven cards, all face up. The next card sets the foundations’ starting rank, as in Canfield; the other three of that rank join it as they come free. Foundations build up in color, black on black and red on red, wrapping from king to ace. Piles build down in the same color, and a build moves whole. An empty pile takes anything. The stock deals one card onto every pile; no redeal.',
  hint: 'Color, not suit, is the twist: a red six may go on either red seven.'
}));
