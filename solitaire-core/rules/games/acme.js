// Solitaire Workbench by Marlin Eller
// acme.js: Acme, from the rules in gameRules.txt (line 52):
// "One deck. 4 tableau piles with 1 card per pile and 4 foundations. Aces are moved to the foundations at the
// start of the game. A reserve pile with 13 cards. Build the Aces up in suit to Kings. Build tableaus down in
// suit, one card at a time. Only the top card of each tableau pile and the reserve is available for play on the
// foundations. An empty tableau is filled automatically from the reserve if possible, then by any available
// card. Turn cards from the stock to the waste. One redeal."
register(standardGame({
  id: 'acme', title: 'Acme', eyebrow: 'Game 23 · Canfield’s reserve, aces out',
  script: script(`
    1 deck shuffled  waste
    4 foundations
    stock aces one-each  foundations start       ( "aces are moved to the foundations at the start of the game" )
    reserve  13 cards deal  top-up               ( "a reserve pile with 13 cards in it" )
    4 piles deal-up                              ( "4 tableau piles with 1 card per pile" )
  access:
    waste top  reserve top  piles top            ( "one card at a time can be moved" )
  rules:
    foundations build up in-suit
    piles build down in-suit
    piles macros                                 ( a build moves as the single moves that would carry it )
    empty piles fill any                         ( "then by any available card", once the reserve is empty )
  after:
    exposed turn over
    empty piles fill from reserve                ( "automatically filled with a card from the reserve pile if possible" )
  `),
  turn: 'waste deal-up', redeal: 'waste flip', redeals: 1,
  layout: (() => { const col = i => 40 + i * 80, L = { stock: { x: col(0), y: 52, dx: 0.3, dy: 0 }, waste: { x: col(1), y: 52, dx: 0, dy: 0 }, reserve: { x: col(0), y: 176, dx: 0, dy: 0.5 } }; for (let i = 0; i < 4; i++) { L['foundation' + i] = { x: col(3 + i), y: 52, dx: 0, dy: 0 }; L['pile' + i] = { x: col(3 + i), y: 176, dx: 0, dy: 24 }; } return L; })(),   // Canfield's layout
  labels: () => '<text class="tag" x="40" y="228">RESERVE</text>',
  viewBox: [560, 560],
  idle: 'Build piles down in suit, one card at a time. An empty pile fills from the reserve.',
  intro: 'The aces start the foundations. A reserve of thirteen, its top card open, and four piles of one. Build piles down in suit, one card at a time; tops of the piles, the reserve and the waste may go up. An empty pile is filled at once from the reserve, and by any card once the reserve is gone. Turn the stock one at a time; one redeal.',
  hint: 'Canfield with the aces out at the start and single-card moves: the reserve is still the thing to empty.'
}));
