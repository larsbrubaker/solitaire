// Solitaire Workbench by Marlin Eller
// half.js: Half and Half, from the rules in gameRules.txt (line 469):
// "Two decks. 4 reserve piles and 8 foundations. 13 cards are dealt to every reserve pile. Then any kings are
// extracted from the reserve piles and moved to the foundations; the remaining kings are moved to the
// foundations as they become available. Build the foundations down, regardless of suits, to Aces. The top cards
// of the reserves and the stock are available. Nothing moves onto or between the reserves. Turn cards from the
// stock. Two redeals."
register(standardGame({
  id: 'half', title: 'Half and Half', eyebrow: 'Game 34 · kings down, any suit',
  script: script(`
    2 decks shuffled  waste
    8 foundations
    4 reserves  52 around deal-up                ( "13 cards are dealt to every reserve pile" )
    reserves kings  foundations start            ( "then any kings are extracted from the reserved piles and moved to the foundations" )
  access:
    reserves top  waste top
  rules:
    foundations build down                       ( "down, regardless of suits, to Aces" )
    empty foundations fill king
  after:
    starters go up                               ( "the remaining kings are moved to the foundations as they become available" )
  `),
  turn: 'waste deal-up', redeal: 'waste flip', redeals: 2,
  layout: (() => { const L = { stock: { x: 40, y: 330, dx: 0.3, dy: 0 }, waste: { x: 110, y: 330, dx: 14, dy: 0, fanLast: 3 } }; for (let i = 0; i < 8; i++) L['foundation' + i] = { x: 50 + i * 66, y: 60, dx: 0, dy: 0 }; for (let i = 0; i < 4; i++) L['reserve' + i] = { x: 290 + i * 70, y: 330, dx: 0, dy: 3 }; return L; })(),
  labels: () => '<text class="tag" x="40" y="382">STOCK</text><text class="tag" x="125" y="382">WASTE</text><text class="tag" x="395" y="420">RESERVES</text>',
  viewBox: [580, 460],
  idle: 'Play reserve tops and the waste top onto the foundations: down by one, any suit.',
  intro: 'Two decks. Four reserves of thirteen; every king in them is taken out at the start to begin a foundation, and the rest go up as they appear. Foundations build down regardless of suit, king to ace. Only reserve tops and the waste top play, and only to the foundations. Turn the stock one card at a time; two redeals.',
  hint: 'Suit does not matter, so the question is only ever which foundation; keep their tops spread across ranks.'
}));
