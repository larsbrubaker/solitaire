// Solitaire Workbench by Marlin Eller
// russian.js: Russian Solitaire, from the rules in gameRules.txt (line 655):
// "One deck. 7 tableau piles, one to seven cards from left to right, the top card face up; then 4 more cards face
// up on each of the six piles on the right. 4 foundations; aces are moved to them as they become available. Build
// the foundations up in suit to kings. Build tableau piles down in suit. Any face-up card can be moved to further
// a build, with all the cards covering it, regardless of sequence. Empty tableaus take a King or a group headed by
// a King. Wins are rare."
register(standardGame({
  id: 'russian', title: 'Russian Solitaire', eyebrow: 'Game 44 · Yukon in suit',
  script: script(`
    1 deck shuffled
    4 foundations
    7 piles staircase deal  tops face-up
    piles  6 last  4 each deal-up                ( "then 4 additional cards are dealt, face up, onto each of the six piles on the right" )
  access:
    piles face-up                                ( "any face up card in the tableaus can be moved ... all the cards covering it are moved together" )
  rules:
    foundations build up in-suit
    empty foundations fill ace
    foundations one-at-a-time
    piles build down in-suit                     ( Yukon's one difference: "down in suit", not alternating colors )
    empty piles fill king
  after:
    exposed turn over
    aces go up
  `),
  layout: (() => { const col = i => 40 + i * 80, L = {}; for (let i = 0; i < 4; i++) L['foundation' + i] = { x: col(3 + i), y: 52, dx: 0, dy: 0 }; for (let i = 0; i < 7; i++) L['pile' + i] = { x: col(i), y: 160, dx: 0, dy: 24, dyDown: 9, fit: 520 }; return L; })(),
  viewBox: [560, 760],
  idle: 'Move any face-up card, with everything on it, onto the card one higher of the same suit.',
  intro: 'Yukon’s deal and moves, with building in suit instead of alternating colors: any face-up card moves with everything on it onto the next higher card of its suit. An empty pile takes a king and whatever is on it. No stock.',
  hint: 'Your rules file says wins are rare. In suit, each card has only one place to go, so plan which suit to free first.'
}));
