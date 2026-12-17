// Solitaire Workbench by Marlin Eller
// castle.js: Beleaguered Castle, from the rules in gameRules.txt (line 253):
// "One deck. 8 tableau piles with 6 cards in each. Aces are removed from the deck to form the 4 foundation
// piles. Build the foundations up in suit to kings. The top cards of the piles are available. Build tableau
// piles down regardless of suit. You can move only one card at a time. Empty tableaus take any card."
register(standardGame({
  id: 'castle', title: 'Beleaguered Castle', eyebrow: 'Game 18 · down regardless of suit',
  script: script(`
    1 deck shuffled
    4 foundations
    stock aces one-each  foundations start       ( "aces are removed from the deck to form the 4 foundation piles" )
    8 piles  48 around deal-up                   ( "8 tableau piles with 6 cards in each pile" )
  access:
    piles top                                    ( "you can move only one card at a time" )
  rules:
    foundations build up in-suit
    piles build down                             ( "down regardless of suit" )
    piles macros                                 ( a build moves as the single moves that would carry it )
    empty piles fill any
  after:
    unneeded go up
  `),
  layout: (() => { const MID = 390, L = {}; for (let i = 0; i < 4; i++) { L['foundation' + i] = { x: MID, y: 60 + i * 86, dx: 0, dy: 0 }; L['pile' + i] = { x: 40, y: 60 + i * 86, dx: 22, dy: 0, fitX: MID - 40 - CARD_W - 12 }; L['pile' + (i + 4)] = { x: MID + 70, y: 60 + i * 86, dx: 22, dy: 0 }; } return L; })(),   // the castle: foundations down the middle, all rows fanned rightward so every index shows
  viewBox: [780, 360],
  idle: 'Move the uncovered card at the end of a row onto a card one higher of any suit, or up to its foundation. An empty row takes any card.',
  intro: 'The aces form the castle’s foundations down the middle; eight rows of six spread out to either side. Only the uncovered card at the end of a row moves, one at a time: onto a card one higher of any suit, or up to its foundation. An empty row takes any card. Everything is dealt; there is no stock.',
  hint: 'An empty row is worth a lot: it is the only place to park a card.'
}));
