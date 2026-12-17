// Solitaire Workbench by Marlin Eller
// scorpion.js: Scorpion, from the rules in gameRules.txt (line 669):
// "One deck. 7 tableau piles. Three rows of 7 cards are dealt, the first 4 cards face down and the next 3 face up
// in each row; then four more rows of 7, all face up. The remaining 3 cards are a face-down reserve. Build four
// sequences down in suit, King to Ace, within the tableau. Build piles down in suit; any face-up card moves with
// all the cards covering it, regardless of sequence. A closed card that becomes the top turns face up. Empty
// tableaus take a King or a group headed by a King. Click the reserve to deal its 3 cards face up to the three
// leftmost piles. Wins are rare."
register(standardGame({
  id: 'scorpion', title: 'Scorpion', eyebrow: 'Game 45 · Spider’s goal, Yukon’s moves',
  script: script(`
    1 deck shuffled
    4 foundations                                ( where finished sequences go )
    7 piles  4 first  3 each deal                ( "three rows of 7 cards: the first 4 cards face down ..." )
    piles  3 last  3 each deal-up                ( "... and the next 3 face up in each row" )
    piles  28 around deal-up                     ( "then four more rows of 7 cards are dealt, all face up" )
  access:
    piles face-up
  rules:
    piles build down in-suit
    empty piles fill king
  after:
    exposed turn over
    full suits go up                             ( "build four sequences down in suit within the tableau, each running from King to Ace" )
  `),
  turn: 'piles 3 first deal-up', turnLabel: 'Deal the reserve',   // "deal the 3 remaining cards face up to the three leftmost piles"
  layout: (() => { const col = i => 40 + i * 76, L = { stock: { x: col(0), y: 60, dx: 0.6, dy: 0 } }; for (let i = 0; i < 4; i++) L['foundation' + i] = { x: col(3 + i), y: 60, dx: 0, dy: 0 }; for (let i = 0; i < 7; i++) L['pile' + i] = { x: col(i), y: 180, dx: 0, dy: 24, dyDown: 9, fit: 500 }; return L; })(),
  labels: () => '<text class="tag" x="40" y="112">RESERVE</text>',
  viewBox: [540, 760],
  idle: 'Move any face-up card, with everything on it, onto the card one higher of the same suit. A finished king-to-ace suit leaves the table.',
  intro: 'Forty-nine cards in seven piles, the left four with three closed cards each. Build down in suit; any face-up card can move with everything on it, in order or not. An empty pile takes a king and its cards. When stuck, deal the three reserve cards onto the three leftmost piles. A suit built king to ace leaves the table; four of them win.',
  hint: 'Wins are rare. The closed cards in the left piles are the problem; dig there first.'
}));
