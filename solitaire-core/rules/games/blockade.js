// Solitaire Workbench by Marlin Eller
// blockade.js: Blockade, from the rules in gameRules.txt (line 265):
// "Two decks. 12 tableau piles with one card each and 8 foundations. Aces are moved to the foundations as they
// become available. Build up in suit to kings. Top cards are available for the foundations. Build piles down in
// suit, one card at a time. Spaces are filled automatically from the waste pile. Click the stock to deal one card
// on each pile. When the stock is empty, spaces may be filled with top cards of the tableau. No redeal."
//
// A reading: the game has no waste pile, so "filled automatically from the waste pile" is read as from the stock.
register(standardGame({
  id: 'blockade', title: 'Blockade', eyebrow: 'Game 32 · spaces fill themselves',
  script: script(`
    2 decks shuffled
    8 foundations
    12 piles deal-up                             ( "12 tableau piles with one card per pile" )
  access:
    piles top                                    ( "only one card at a time can be moved from pile to pile" )
  rules:
    foundations build up in-suit
    empty foundations fill ace
    piles build down in-suit
    piles macros                                 ( a build moves as the single moves that would carry it )
    empty piles fill any                         ( "when the stock pile is empty spaces may be filled with the top cards of tableaus" )
  after:
    aces go up
    empty piles fill from stock                  ( "spaces are filled automatically" )
  `),
  turn: 'piles deal-up', turnLabel: 'Deal a row',
  layout: (() => { const L = { stock: { x: 40, y: 60, dx: 0.3, dy: 0 } }; for (let i = 0; i < 8; i++) L['foundation' + i] = { x: 220 + i * 62, y: 60, dx: 0, dy: 0 }; for (let i = 0; i < 12; i++) L['pile' + i] = { x: 40 + i * 62, y: 180, dx: 0, dy: 22 }; return L; })(),
  viewBox: [760, 640],
  idle: 'Build piles down in suit, one card at a time. A space fills itself from the stock while the stock lasts.',
  intro: 'Two decks. Twelve piles of one card; aces go up by themselves and the eight foundations build up in suit. Build piles down in suit, one card at a time. An empty pile is filled at once from the stock; once the stock is gone, any top card may fill it. Each deal puts a card on every pile. No redeal.',
  hint: 'Spaces fill “from the waste pile”, but the game has none; read here as from the stock.'
}));
