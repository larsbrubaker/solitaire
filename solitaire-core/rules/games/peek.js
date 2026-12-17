// Solitaire Workbench by Marlin Eller
// peek.js: Peek, from the rules in gameRules.txt (line 601):
// Osmosis with every card face up: "4 tableau piles with 4 cards in each pile. All cards are face up." The rest of
// its text is Osmosis's word for word.
// The piles are fanned: "all cards are face up" is the whole difference from Osmosis, so every card must show.
register(standardGame({
  id: 'peek', title: 'Peek', eyebrow: 'Game 42 · Osmosis, face up',
  script: script(`
    1 deck shuffled  waste
    4 piles  16 around deal-up                   ( "4 tableau piles with 4 cards in each pile. All cards are face up" )
    4 foundations  first deal-up  base
  access:
    waste top  piles top
  rules:
    empty foundations fill base
    foundations build in-suit rank-built-above
    foundations one-at-a-time
  after:
    starters go up
  `),
  turn: 'waste 3 cards deal-up', redeal: 'waste flip', turnLabel: 'Turn three',
  layout: (() => { const L = { stock: { x: 50, y: 60, dx: 0.2, dy: 0 }, waste: { x: 130, y: 60, dx: 16, dy: 0, fanLast: 3 } }; for (let i = 0; i < 4; i++) { L['pile' + i] = { x: 36, y: 180 + i * 90, dx: 21, dy: 0 }; L['foundation' + i] = { x: 160, y: 180 + i * 90, dx: 22, dy: 0 }; } return L; })(),
  labels: () => '<text class="tag" x="50" y="112">STOCK</text>',
  viewBox: [560, 520],
  idle: t => `Foundations start at ${rankName(t.base)}. The top foundation takes any card of its suit; each lower one takes a card only if that rank is already on the foundation above.`,
  intro: 'Osmosis with nothing hidden: the four piles of four are dealt face up, so you can see what is coming. Everything else is the same: each foundation takes its suit in any order, a lower one only ranks the one above already has; the stock turns three at a time, as often as you like.',
  hint: 'Use the visible cards to plan which ranks to release first.'
}));
