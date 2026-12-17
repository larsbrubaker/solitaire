// Solitaire Workbench by Marlin Eller
// intrigue.js: Intrigue, from the rules in gameRules.txt (line 520):
// "Two decks. 8 tableau piles and 16 foundations, above and below them. Build the first row up from Six to Jack
// regardless of suit, the second row down from Five to King regardless of suit. A Queen is placed on the first
// pile and every card is dealt on it until the next Queen, which goes on the second pile, and so on. A 6 goes up
// automatically to an empty foundation above, a 5 to one below. Only the top card of each pile is available for
// the foundations. The top card of any pile can be moved onto an uncovered Queen. No redeal."
//
// A reading: "an empty foundation pile above any filled tableau pile" is read as any empty upper foundation.
// Queens never go up, so the game is won with the other 96 cards on the foundations.
register(standardGame({
  id: 'intrigue', title: 'Intrigue', eyebrow: 'Game 39 · Faerie Queen’s deal, at queens',
  script: script(`
    2 decks shuffled
    16 foundations  8 across                     ( "16 foundation piles are placed above and below the tableau piles" )
    8 piles split-at-queens                      ( "all cards are dealt on the first tableau pile ... until the next Queen" )
  access:
    piles top
  rules:
    empty foundations first-row fill six
    empty foundations second-row fill five
    foundations first-row build up 6 high        ( "build up the first row ... from Six to Jack regardless of suit" )
    foundations second-row build down wrapping 6 high   ( "build down the second row ... from Five to King regardless of suit" )
    foundations one-at-a-time
    piles build any on-queen                     ( "the top card of any tableau pile can be moved onto an uncovered Queen" )
  after:
    starters go up                               ( "a 6 is moved automatically ... a 5 is moved automatically" )
  `),
  goal: 96,
  layout: (() => { const L = {}; for (let i = 0; i < 8; i++) { L['foundation' + i] = { x: 50 + i * 70, y: 60, dx: 0, dy: 0 }; L['foundation' + (i + 8)] = { x: 50 + i * 70, y: 700, dx: 0, dy: 0 }; L['pile' + i] = { x: 50 + i * 70, y: 180, dx: 0, dy: 16, fit: 400 }; } return L; })(),
  labels: () => '<text class="tag" x="295" y="112">6 UP TO J</text><text class="tag" x="295" y="652">5 DOWN TO K</text>',
  viewBox: [600, 760],
  idle: 'Sixes and fives go up by themselves. Play pile tops up the top row (6 to J) or down the bottom row (5 to K); any card may go onto an uncovered queen.',
  intro: 'Two decks dealt as in Faerie Queen, but split at queens: a queen starts each pile and cards go on it until the next. Sixteen foundations: the top row builds up from six to jack, the bottom row down from five through ace to king, all regardless of suit. Only pile tops play; an uncovered queen takes any card. Queens never go up.',
  hint: 'Each pile is mostly buried; queens are the only places to park a card.'
}));
