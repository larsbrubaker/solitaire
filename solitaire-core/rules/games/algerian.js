// Solitaire Workbench by Marlin Eller
// algerian.js: Algerian, from the rules in gameRules.txt (line 102):
// "Two decks. 8 tableau piles with one card each, and 6 reserves with four cards each. An Ace and King of each
// suit are moved to the foundations as they become available. Build the aces up in suit to kings and the kings
// down in suit to aces. The top cards of the piles and reserves are available. Build tableau piles up or down in
// suit, one card at a time. Empty tableaus take any single card. Cards cannot move between reserves; empty
// reserves cannot be filled. Click the stock to deal two cards on each reserve. When only 8 cards are left in
// the stock they are dealt to the tableaus instead. No redeal."
//
// A reading: deals pass empty reserves by ("empty reserve piles cannot be filled"); that is also what lets the
// stock ever come down to eight.
//
// A reading (Marlin): each foundation has its place. They stand in pairs, one pair to a suit (spades, hearts, clubs,
// diamonds), the ace's pile on the left and the king's on the right, so a glance shows how far each suit has come
// from both ends and whether a card is still wanted high or low.
register(standardGame({
  id: 'algerian', title: 'Algerian', eyebrow: 'Game 24 · reserves fed by the stock',
  script: script(`
    2 decks shuffled
    8 foundations
    8 piles deal-up                              ( "8 tableau piles (with one card per pile)" )
    6 reserves  24 around deal-up                ( "6 reserves (with four cards per pile)" )
  access:
    piles top  reserves top
  rules:
    empty foundations fill ace start-once paired-by-suit first-of-pair     ( "an Ace and King of each suit are moved to the foundation piles" )
    empty foundations fill king start-once paired-by-suit second-of-pair   ( each suit's ace and king side by side: ♠ ♥ ♣ ♦ )
    foundations from-ace build up in-suit
    foundations from-king build down in-suit
    foundations one-at-a-time
    piles build up-or-down in-suit
    piles macros                                 ( a build moves as the single moves that would carry it )
    empty piles fill any
  after:
    starters go up                               ( "as they become available" )
  `),
  turn: t => size(place(t, 'stock')) <= 8 ? 'piles deal-up' : 'reserves occupied  2 each deal-up',   // "two cards on each reserve pile"; the last eight to the tableaus
  turnLabel: 'Deal',
  layout: (() => { const L = { stock: { x: 40, y: 60, dx: 0.3, dy: 0 } }; for (let i = 0; i < 8; i++) { L['foundation' + i] = { x: 140 + i * 60 + Math.floor(i / 2) * 16, y: 60, dx: 0, dy: 0 }; L['pile' + i] = { x: 150 + i * 64, y: 330, dx: 0, dy: 22 }; } for (let i = 0; i < 6; i++) L['reserve' + i] = { x: 214 + i * 64, y: 180, dx: 0, dy: 3 }; return L; })(),
  labels: () => ['♠', '♥', '♣', '♦'].map((s, k) => `<text class="tag" x="${140 + k * 136 + 30}" y="112">${s} UP · DOWN</text>`).join('') + '<text class="tag" x="374" y="270">RESERVES</text>',
  viewBox: [680, 620],
  idle: 'Build piles up or down in suit, one card at a time; reserve tops play to piles and foundations.',
  intro: 'Two decks. Eight piles of one and six reserves of four. One ace and one king of each suit start the foundations as they come free: aces build up in suit, kings down. Build piles up or down in suit, one card at a time; an empty pile takes any card. Reserve tops can be played but never built on, and an empty reserve stays empty. Each deal puts two cards on every reserve that still has cards; the last eight go to the piles.',
  hint: 'Piles going both ways make long chains possible; reserves that empty early stop taking deals, which changes how many deals there are.'
}));
