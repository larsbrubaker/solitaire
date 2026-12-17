// Solitaire Workbench by Marlin Eller
// hardcell.js: HardCell, from the rules in gameRules.txt (line 483):
// "52 cards, all dealt into 8 tableau piles; the top four cards in each pile face up. Four cells and four
// foundations. Aces are moved to the foundations as they become available. Build up in suit to Kings. Top cards
// of the piles and cards in the cells are available. Build piles down by alternating color; only one card at a
// time can be moved. Any top card may go to an empty cell; one card per cell. An empty tableau pile may be filled
// with a single card from a cell or the bottom card of another tableau. A variation of FreeCell."
//
// A reading: "the bottom card of another tableau" is read as its uncovered card, the one at the bottom of the
// fan as drawn, so an empty pile takes any single free card. Closed cards turn over when uncovered.
// A reading (Marlin): "only one card at a time" is FreeCell's own rule, and FreeCell players move a build as
// shorthand for single moves through the empty cells and piles. HardCell is "a variation of FreeCell", so its
// moves match FreeCell's: a build moves if single moves could move it (the supermove). Face-down cards never move.
register(standardGame({
  id: 'hardcell', title: 'HardCell', eyebrow: 'Game 37 · FreeCell, half hidden',
  script: script(`
    1 deck shuffled
    4 cells  4 foundations
    8 piles  52 around deal  4 tops face-up      ( "the top four cards in each tableau pile are dealt face up" )
  access:
    piles builds  cells top                      ( a build, as shorthand for single moves: see rules )
  rules:
    empty cells fill any
    cells one-at-a-time                          ( "each cell may contain only one card" )
    foundations build up in-suit
    empty foundations fill ace
    foundations one-at-a-time
    piles build down alternating
    piles supermove                              ( "only one card at a time can be moved": a build only as far as single moves could carry it )
    empty piles fill any
  after:
    exposed turn over
    aces go up
    unneeded go up                               ( as in FreeCell: a card no table card can still need goes up by itself, so a won game finishes itself )
  `),
  layout: (() => { const col = i => 46 + i * 72, L = {}; for (let i = 0; i < 4; i++) { L['cell' + i] = { x: col(i), y: 60, dx: 0, dy: 0 }; L['foundation' + i] = { x: col(4 + i), y: 60, dx: 0, dy: 0 }; } for (let i = 0; i < 8; i++) L['pile' + i] = { x: col(i), y: 180, dx: 0, dy: 24, dyDown: 9, fit: 460 }; return L; })(),
  viewBox: [620, 720],
  idle: 'Build down in alternating colors; a build moves as far as empty cells and piles allow. Each cell holds one card.',
  intro: 'FreeCell with half the cards hidden: only the top four cards of each pile start face up, and closed cards turn over as they are uncovered. Four cells hold a card each; aces go up by themselves and foundations build up in suit. Builds move as in FreeCell, as far as single moves through empty cells and piles could carry them. An empty pile takes any free card or build.',
  hint: 'Your rules file calls it a variation of FreeCell, so it moves like FreeCell. Uncovering the closed cards early matters most.'
}));
