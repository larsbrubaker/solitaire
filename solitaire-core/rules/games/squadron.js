// Solitaire Workbench by Marlin Eller
// squadron.js: Squadron, from the rules in gameRules.txt (line 715):
// "52 cards (1 deck). 10 tableau piles with 4 cards per pile; the next three cards go to three reserve piles.
// Eight foundations above. Aces are moved to the foundations as they become available. Build up in suit to kings.
// Top cards of the piles and the reserve cards are available. Build piles down in suit, one card at a time. An
// empty reserve takes any card; each holds one. Turn cards from the stock to the waste; they may go to the piles,
// the reserves or the foundations. No redeal."
//
// A reading: one deck cannot fill eight foundations, so it is read as two decks (104 cards), as the eight
// foundations require. The text says nothing of empty piles; read as staying empty.
register(standardGame({
  id: 'squadron', title: 'Squadron', eyebrow: 'Game 46 · Forty Thieves with three cells',
  script: script(`
    2 decks shuffled  waste                      ( the text says one deck, but eight foundations need two )
    8 foundations
    10 piles  40 around deal-up                  ( "10 tableau piles with 4 cards per pile" )
    3 cells deal-up                              ( "the next three cards are dealt to three reserve piles" )
  access:
    waste top  cells top  piles top              ( "only one card at a time can be moved" )
  rules:
    foundations build up in-suit
    empty foundations fill ace
    foundations one-at-a-time
    empty cells fill any                         ( "when any reserve piles are empty you can fill the space with any card" )
    cells one-at-a-time                          ( "each reserve pile may contain only one card" )
    piles build down in-suit
    piles macros                                 ( a build moves as the single moves that would carry it )
  after:
    aces go up
  `),
  turn: 'waste deal-up',
  layout: (() => { const col = i => 40 + i * 64, L = { stock: { x: col(0), y: 60, dx: 0.3, dy: 0 }, waste: { x: col(1), y: 60, dx: 0, dy: 0 } }; for (let i = 0; i < 8; i++) L['foundation' + i] = { x: col(2) + 20 + i * 56, y: 60, dx: 0, dy: 0 }; for (let i = 0; i < 3; i++) L['cell' + i] = { x: col(10) + 20, y: 180 + i * 90, dx: 0, dy: 0 }; for (let i = 0; i < 10; i++) L['pile' + i] = { x: col(i), y: 180, dx: 0, dy: 22, fit: 440 }; return L; })(),
  labels: () => '<text class="tag" x="700" y="150">RESERVES</text>',
  viewBox: [740, 700],
  idle: 'Build piles down in suit, one card at a time. Each reserve holds one card.',
  intro: 'Two decks: ten piles of four, all face up, three one-card reserves, and eight foundations built up in suit from the aces. Build piles down in suit, one card at a time. A reserve holds any one card. Turn the stock one at a time; its cards may go to the piles, the reserves or up. No redeal.',
  hint: 'One deck, but its eight foundations need two; read here as two decks.'
}));
