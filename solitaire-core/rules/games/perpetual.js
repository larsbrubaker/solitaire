// Solitaire Workbench by Marlin Eller
// perpetual.js: Perpetual Motion, from the rules in gameRules.txt (line 621):
// "One deck. One foundation and 4 tableau piles. Four cards are dealt, one on each pile. The top card of each pile
// is available. If two or more cards on different piles have the same rank, they are moved to the leftmost of the
// equal cards. If four cards in a row are of the same rank, they are immediately discarded to the foundation.
// Click the stock to deal the next four. When the stock is empty, click ReDeal to restack. Won if the whole deck
// is discarded."
//
// A reading: the restack gathers the piles from left to right, in order, without a shuffle, and may be done as
// often as you like.
register(standardGame({
  id: 'perpetual', title: 'Perpetual Motion', eyebrow: 'Game 43 · equal cards gather to the left',
  script: script(`
    1 deck shuffled
    1 foundation                                 ( where four of a rank are discarded )
    4 piles deal-up                              ( "four cards are dealt, one on each pile from the stock pile" )
  access:
    piles builds                                 ( equal cards on top of a pile move together )
  rules:
    piles build same-rank leftmost               ( "they are moved to the leftmost of the equal cards" )
  after:
    four alike go up                             ( "if four cards in a row are of the same rank, they are immediately discarded" )
  `),
  turn: 'piles deal-up', redeal: 'piles flip', turnLabel: 'Deal four',   // "click on the ReDeal button to restack cards"
  layout: (() => { const L = { stock: { x: 50, y: 60, dx: 0.3, dy: 0 }, foundation0: { x: 410, y: 60, dx: 0.3, dy: 0 } }; for (let i = 0; i < 4; i++) L['pile' + i] = { x: 130 + i * 80, y: 180, dx: 0, dy: 22, fit: 360 }; return L; })(),
  labels: () => '<text class="tag" x="50" y="112">STOCK</text><text class="tag" x="410" y="112">DISCARDS</text>',
  viewBox: [480, 640],
  idle: 'Move a top card (with any equal cards on it) to the leftmost pile showing the same rank. Four alike are discarded. When the stock is empty, click it to restack.',
  intro: 'Four piles, a card dealt onto each at a time. When top cards share a rank, move them to the leftmost of the equal cards; four of a rank together are discarded. Deal four more when you are stuck; when the stock runs out, restack the piles and go round again. Discard the whole deck to win.',
  hint: 'The name is honest: restacking never runs out, so the only question is whether the order ever comes good.'
}));
