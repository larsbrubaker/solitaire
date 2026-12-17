// Solitaire Workbench by Marlin Eller
// stacks.js: Stacks, from the rules in gameRules.txt (line 779):
// "52 cards dealt face down into 13 piles of 4; the top card of each turned face up. Aces are moved to the
// foundations as they become available. Build up in suit to kings. Top cards are available. Build piles down in
// suit, one card at a time. An emptied pile cannot be used again. When the moves are made, click the empty stock
// to restack: the remaining cards are gathered and dealt out 4 to a pile, without changing their order. Restacking
// continues until all cards are up or no moves are possible."
register(standardGame({
  id: 'stacks', title: 'Stacks', eyebrow: 'Game 50 · restack as often as it helps',
  script: script(`
    1 deck shuffled
    4 foundations
    13 piles  4 at-a-time deal  tops face-up     ( "dealt face down into 13 piles (stacks) with 4 cards in each pile" )
  access:
    piles top
  rules:
    foundations build up in-suit
    empty foundations fill ace
    piles build down in-suit                     ( no fill line: "if you move all cards from a tableau pile it cannot be resumed" )
    piles macros                                 ( a build moves as the single moves that would carry it )
  after:
    exposed turn over
    aces go up
  `),
  turn: 'piles flip  piles 4 at-a-time deal  tops face-up', redeal: 'piles flip  piles 4 at-a-time deal  tops face-up', turnLabel: 'Restack',   // "gathering and restacking doesn't change the order of the cards"
  layout: (() => { const L = { stock: { x: 44, y: 60, dx: 0, dy: 0 } }; for (let i = 0; i < 4; i++) L['foundation' + i] = { x: 300 + i * 70, y: 60, dx: 0, dy: 0 }; for (let i = 0; i < 13; i++) L['pile' + i] = { x: 44 + (i % 7) * 76 + (i >= 7 ? 38 : 0), y: 190 + Math.floor(i / 7) * 160, dx: 0, dy: 20 }; return L; })(),
  labels: () => '<text class="tag" x="44" y="112">RESTACK</text>',
  viewBox: [600, 520],
  idle: 'Play pile tops up, or onto the card one higher in the same suit. When stuck, restack: the piles are gathered and dealt four to a pile again.',
  intro: 'Thirteen face-down stacks of four, each with its top card turned. Aces go up by themselves; foundations build up in suit. Build stacks down in suit, one card at a time; an emptied stack stays empty. When stuck, restack: everything left is gathered, in order, and dealt out four to a stack. Restack as often as it helps.',
  hint: 'Restacking does not shuffle, so each restack shifts cards by your moves alone.'
}));
