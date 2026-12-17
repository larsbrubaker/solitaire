// Solitaire Workbench by Marlin Eller
// osmosis.js: Osmosis, from the rules in gameRules.txt (line 583):
// "One deck. 4 tableau piles of 4 cards, the top card face up. 4 foundations; the first card dealt from the stock
// is the starter of the first foundation, and the three other cards of that rank go to the foundations during
// play. Build the foundations in suit, regardless of order. Any card of the same suit may go on the first
// foundation; on each lower foundation, a card may be played only if a card of the same rank has been built on
// the foundation above. Pile tops are available for the foundations; nothing moves between piles. A closed card
// turns over when it becomes the top. Turn the stock three at a time, as often as you wish."
register(standardGame({
  id: 'osmosis', title: 'Osmosis', eyebrow: 'Game 41 · a rank must pass the foundation above',
  script: script(`
    1 deck shuffled  waste
    4 piles  16 around deal  tops face-up        ( "4 tableau piles with 4 cards in each pile. The top card is face up" )
    4 foundations  first deal-up  base           ( "the first card dealt from the stock pile is the starter card of the foundation" )
  access:
    waste top  piles top
  rules:
    empty foundations fill base                  ( "the three other cards of the same rank are moved to the foundations during play" )
    foundations build in-suit rank-built-above   ( "in suit regardless of order"; "only if a card of the same rank has been built on the foundation above" )
    foundations one-at-a-time
  after:
    exposed turn over
    starters go up
  `),
  turn: 'waste 3 cards deal-up', redeal: 'waste flip', turnLabel: 'Turn three',   // "you can turn over the stock pile as many times as you wish"
  layout: (() => { const L = { stock: { x: 50, y: 60, dx: 0.2, dy: 0 }, waste: { x: 130, y: 60, dx: 16, dy: 0, fanLast: 3 } }; for (let i = 0; i < 4; i++) { L['pile' + i] = { x: 50, y: 180 + i * 90, dx: 0, dy: 0, }; L['foundation' + i] = { x: 160, y: 180 + i * 90, dx: 22, dy: 0 }; } return L; })(),
  labels: () => '<text class="tag" x="50" y="112">STOCK</text>',
  viewBox: [560, 520],
  idle: t => `Foundations start at ${rankName(t.base)}. The top foundation takes any card of its suit; each lower one takes a card only if that rank is already on the foundation above.`,
  intro: 'Four piles of four with only the top card open, and four foundations beside them. The first stock card sets the starting rank; the other three of that rank start the other foundations. Each foundation takes its own suit in any order, but a lower foundation can take a rank only once the foundation above has it, so ranks seep down. Turn the stock three at a time, as often as you like.',
  hint: 'The top foundation is the gate: everything below waits for it.'
}));
