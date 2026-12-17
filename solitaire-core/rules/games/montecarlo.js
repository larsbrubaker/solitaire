// Solitaire Workbench by Marlin Eller
// montecarlo.js: Monte Carlo, from the rules in gameRules.txt (line 569):
// "One deck. 25 cards are dealt into five rows of 5. Discard all the cards in pairs of the same rank; both cards
// of a pair must be adjacent in a row, a diagonal or a column. After discarding all possible pairs, click
// ReArrange: the remaining cards are moved from right to left and from bottom to top to fill the empty spaces,
// then cards are dealt from the stock to bring the number back to 25. Easy to win. No redeal."
register(standardGame({
  id: 'montecarlo', title: 'Monte Carlo', eyebrow: 'Game 40 · pairs that touch',
  script: script(`
    1 deck shuffled
    1 foundation                                 ( the discards )
    25 piles  5 across  deal-up                  ( "25 cards are dealt into five rows of 5 cards each" )
  access:
    piles top
  rules:
    piles build same-rank touching               ( "pairs of the same rank ... adjacent in a row, a diagonal, or a column" )
  `),
  play: (t, m) => { const other = topOf(m.to); move(m.run, t.foundations[0]); move([other], t.foundations[0]); },   // "discard all the cards in pairs"
  turn: 'piles close-up  piles empties deal-up', redeal: 'piles close-up', turnLabel: 'Rearrange', turnIf: t => t.piles.some(isEmpty),   // "the remaining cards are moved ... to fill the empty spaces. Then additional cards are dealt"
  layout: (() => { const L = { stock: { x: 470, y: 60, dx: 0.3, dy: 0 }, foundation0: { x: 470, y: 340, dx: 0.3, dy: 0 } }; for (let i = 0; i < 25; i++) L['pile' + i] = { x: 60 + (i % 5) * 76, y: 60 + Math.floor(i / 5) * 92, dx: 0, dy: 0 }; return L; })(),
  labels: () => '<text class="tag" x="470" y="112">STOCK</text><text class="tag" x="470" y="392">DISCARDS</text>',
  viewBox: [540, 500],
  idle: 'Click two cards of the same rank that touch: side by side, above and below, or corner to corner. When no pair is left, Rearrange.',
  intro: 'Twenty-five cards in a five-by-five square. Remove pairs of the same rank that touch, in a row, a column or a diagonal. When you are stuck, Rearrange: the cards close up in reading order and the stock refills the square. Clear the deck to win.',
  hint: 'It is easy to win. The choice of which pair to take first matters: closing up moves everything, and new neighbours appear.'
}));
