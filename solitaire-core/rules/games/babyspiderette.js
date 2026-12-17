// Solitaire Workbench by Marlin Eller
// babyspiderette.js: Baby Spiderette, from the rules in gameRules.txt (line 209):
// "One deck. 7 tableau piles, one to seven cards from left to right; the top card of each face up. Build 4
// sequences down in suit within the tableau, King to Ace; each completed sequence is discarded automatically.
// Top cards are available. Build piles down regardless of suit, ending at the Ace; no King on an Ace. One card at
// a time, or groups in sequence regardless of suit as a unit. An empty tableau takes any card. Click the stock to
// deal one card onto each pile; all gaps must be filled before the deal. No redeal."
register(standardGame({
  id: 'babyspiderette', title: 'Baby Spiderette', eyebrow: 'Game 30 · Spider in one deck',
  script: script(`
    1 deck shuffled
    4 foundations                                ( where completed sequences are discarded )
    7 piles staircase deal  tops face-up
  access:
    piles builds                                 ( "groups of cards in sequence regardless of suit may be moved as a unit" )
  rules:
    piles build down                             ( "down regardless of suit, ending at the Ace" )
    empty piles fill any
  after:
    exposed turn over
    full suits go up                             ( "each completed sequence is discarded from the tableau automatically" )
  `),
  turn: 'piles deal-up', turnLabel: 'Deal a row', turnIf: t => t.piles.every(p => !isEmpty(p)),   // "all gaps (empty spaces) in the tableau have to be filled before the deal"
  layout: (() => { const L = { stock: { x: 40, y: 60, dx: 0.3, dy: 0 } }; for (let i = 0; i < 4; i++) L['foundation' + i] = { x: 300 + i * 66, y: 60, dx: 0, dy: 0 }; for (let i = 0; i < 7; i++) L['pile' + i] = { x: 40 + i * 76, y: 180, dx: 0, dy: 22, dyDown: 9 }; return L; })(),
  viewBox: [560, 640],
  idle: t => t.piles.some(isEmpty) ? 'Fill every empty pile before dealing.' : 'Build down regardless of suit; a run in sequence moves whole. A king-to-ace run in one suit is discarded by itself.',
  intro: 'One deck, Klondike’s seven piles with only the top cards face up. Build down regardless of suit, and move any run in sequence as a unit; an empty pile takes anything. A run from king to ace in one suit is discarded at once. The stock deals one card onto every pile, but only when no pile is empty. No redeal.',
  hint: 'An easier Spiderette: runs move whatever their suits. Build in suit when you can anyway; only same-suit runs are ever discarded.'
}));
