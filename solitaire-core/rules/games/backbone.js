// Solitaire Workbench by Marlin Eller
// backbone.js: Backbone, from the rules in gameRules.txt (line 225):
// "Two decks. 22 cards ('backbone') are dealt into 2 reserve piles. The 23rd card is dealt overlapping both at
// their lower end (if this card is a King it is replaced by another card). 8 tableau piles with one card each,
// to the left and right of the backbone. Aces are moved to the foundations as they become available. Build the
// foundations up in suit to kings. The top card of each pile, uncovered backbone cards and the waste are
// available. Build piles down in suit, one card at a time. An empty pile takes any available card. One redeal."
register(standardGame({
  id: 'backbone', title: 'Backbone', eyebrow: 'Game 31 · one card holding down two',
  script: script(`
    2 decks shuffled  waste
    8 foundations
    2 reserves  22 around deal-up                ( "22 cards ('backbone') are dealt into 2 reserve piles" )
    tip deal-up  not-a-king                      ( "the 23rd card is dealt overlapping both reserve piles at their lower end" )
    reserves under-tip
    8 piles deal-up
  access:
    waste top  piles top  reserves uncovered     ( "the top card of each tableau pile, uncovered cards of Backbone and waste" )
  rules:
    foundations build up in-suit
    empty foundations fill ace
    foundations one-at-a-time
    piles build down in-suit
    piles macros                                 ( a build moves as the single moves that would carry it )
    empty piles fill any
  after:
    aces go up
  `),
  turn: 'waste deal-up', redeal: 'waste flip', redeals: 1,
  layout: (() => { const L = { stock: { x: 40, y: 60, dx: 0.2, dy: 0 }, waste: { x: 120, y: 60, dx: 0, dy: 0 }, reserve0: { x: 345, y: 180, dx: 0, dy: 20 }, reserve1: { x: 405, y: 180, dx: 0, dy: 20 }, tip: { x: 375, y: 410, dx: 0, dy: 0 } }; for (let i = 0; i < 8; i++) { L['foundation' + i] = { x: 220 + i * 62, y: 60, dx: 0, dy: 0 }; L['pile' + i] = { x: i < 4 ? 50 + i * 66 : 500 + (i - 4) * 66, y: 180, dx: 0, dy: 22 }; } return L; })(),
  labels: () => '<text class="tag" x="375" y="460">BACKBONE</text>',
  viewBox: [760, 640],
  idle: 'The card across the foot of the backbone holds both columns down; free it first. Build piles down in suit, one card at a time.',
  intro: 'Two decks. The backbone: two columns of eleven with one card laid across their feet, which must go before either column’s cards are free. Four piles of one on each side. Aces go up by themselves; foundations build up in suit. Build piles down in suit, one card at a time; an empty pile takes any free card. Turn the stock one at a time; one redeal.',
  hint: 'The crossing card is never a king, so it can always go somewhere eventually.'
}));
