// Solitaire Workbench by Marlin Eller
// faeriequeen.js: Faerie Queen, from the rules in gameRules.txt (line 351):
// "Two decks. 8 tableau piles and 8 foundations. Aces are moved to the foundations as they become available.
// Build the foundations up, regardless of suits, to queens. A King is placed onto the first tableau pile, and all
// cards are dealt onto it until the next King, which goes on the second pile, and so on. Only the top card of
// each pile is available for the foundations. When the stock is empty, an uncovered King may be treated as a
// space: any single card from another pile can be moved onto it. Build piles down regardless of suit. No redeal."
//
// A reading: kings never go up, so the game is won when the 96 other cards are on the foundations.
register(standardGame({
  id: 'faeriequeen', title: 'Faerie Queen', eyebrow: 'Game 33 · kings that split the deal',
  script: script(`
    2 decks shuffled
    8 foundations
    8 piles split-at-kings                       ( "all cards are dealt on the first pile until the next King ... etc." )
  access:
    piles top
  rules:
    foundations build up to-queens               ( "up, regardless of suits, to queens" )
    empty foundations fill ace
    foundations one-at-a-time
    piles build down                             ( "you may build tableau piles down regardless of suit" )
    piles macros                                 ( a build moves as the single moves that would carry it )
    piles build any on-king                      ( "an uncovered King in the tableau pile may be treated as a space" )
  after:
    aces go up
  `),
  goal: 96,
  layout: (() => { const L = {}; for (let i = 0; i < 8; i++) { L['foundation' + i] = { x: 50 + i * 70, y: 60, dx: 0, dy: 0 }; L['pile' + i] = { x: 50 + i * 70, y: 180, dx: 0, dy: 18, fit: 560 }; } return L; })(),
  viewBox: [600, 800],
  idle: 'Build down regardless of suit; any single card may go on an uncovered king. Foundations build up regardless of suit, ace to queen.',
  intro: 'Two decks, dealt in an unusual way: a king starts the first pile and every card goes on it until the next king, which starts the second pile, and so on, so the piles come out all different lengths. Aces go up by themselves; foundations build up regardless of suit to the queen. Build piles down regardless of suit, one card at a time; an uncovered king takes any card. Kings never go up.',
  hint: 'A long pile is mostly buried; uncovering a king gives you a place to park anything.'
}));
