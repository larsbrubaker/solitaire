// Solitaire Workbench by Marlin Eller
// adela.js: Adela, from the rules in gameRules.txt (line 68):
// "Two decks. 9 tableau piles. 24 foundation piles above them. Move all Kings to the first row of foundations,
// all Queens to the third row; build the second row down from Jack to Ace following suit. Jacks are moved to the
// foundations as they become available. For each Jack moved you can take one King and one Queen from the
// tableau: the King is placed above the Jack and the Queen below. Build tableau piles up in suit; one card or a
// group in proper sequence can move. Spaces are filled automatically from the stock. Click the stock to deal one
// card onto each tableau pile. No redeal."
//
// A reading: the text does not say how many cards the piles start with; here one each, the stock filling the
// rest. "One King and one Queen for each Jack" is read as: of the Jack's suit, in the Jack's column.
register(standardGame({
  id: 'adela', title: 'Adela', eyebrow: 'Game 26 · kings and queens beside their jacks',
  script: script(`
    2 decks shuffled
    24 foundations  8 across                     ( "24 foundation piles are placed above the tableau piles": three rows of eight )
    9 piles deal-up
  access:
    piles builds                                 ( "one card or group of cards in the proper sequence can be moved" )
  rules:
    empty foundations second-row fill jack       ( "Jacks are moved to the foundations as they become available" )
    foundations second-row build down in-suit    ( "build down the second row ... from Jack to Ace following suit" )
    foundations one-at-a-time
    empty foundations first-row fill king beside-jack    ( "King is placed above the Jack" )
    empty foundations third-row fill queen beside-jack   ( "Queen is placed below the Jack" )
    piles build up in-suit                       ( "you can build tableau piles up in suit" )
  after:
    jacks go up
    empty piles fill from stock                  ( "spaces are filled automatically from the stock pile" )
  `),
  turn: 'piles deal-up', turnLabel: 'Deal a row',
  layout: (() => { const L = { stock: { x: 40, y: 330, dx: 0.2, dy: 0 } }; for (let i = 0; i < 24; i++) L['foundation' + i] = { x: 150 + (i % 8) * 66, y: 60 + Math.floor(i / 8) * 86, dx: 0, dy: 0 }; for (let i = 0; i < 9; i++) L['pile' + i] = { x: 118 + i * 66, y: 330, dx: 0, dy: 22 }; return L; })(),
  labels: () => '<text class="tag" x="40" y="382">STOCK</text><text class="tag" x="80" y="64">KINGS</text><text class="tag" x="80" y="150">J → A</text><text class="tag" x="80" y="236">QUEENS</text>',
  viewBox: [700, 640],
  idle: 'Jacks go up by themselves. A king of a jack’s suit goes above it, a queen below; jacks build down in suit to the ace. Build piles up in suit.',
  intro: 'Two decks. Twenty-four foundations in three rows of eight. Jacks go up to the middle row as they come free and build down in suit to the ace. For each jack, a king of its suit goes in the row above it and a queen below. Build the nine piles up in suit; a build moves whole. An empty pile is filled at once from the stock, and the stock deals a card onto every pile. No redeal.',
  hint: 'Strangest foundations: kings and queens never build, they only wait for their jack. Building piles up means a queen sits on a jack, so freeing queens and kings is half the work.'
}));
