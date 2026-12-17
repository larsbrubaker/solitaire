// Solitaire Workbench by Marlin Eller
// fan.js: Fan, from the rules in gameRules.txt (line 367):
// "52 cards. 17 tableau piles of three, the last card alone as an 18th pile. Aces are moved to the foundations
// as they become available. Build the foundations up in suit to kings. Only the top card of each pile is
// available. Build piles down in sequence in suit. Empty tableaus may be filled with a king. No redeal."
register(standardGame({
  id: 'fan', title: 'Fan', eyebrow: 'Game 19 · La Belle Lucie without the reshuffle',
  script: script(`
    1 deck shuffled
    4 foundations
    18 piles  3 at-a-time deal-up                ( "17 tableau piles of three ... the last card alone" )
  access:
    piles top                                    ( "only the top card of each pile is available to play" )
  rules:
    foundations build up in-suit
    empty foundations fill ace
    piles build down in-suit
    piles macros                                 ( a build moves as the single moves that would carry it )
    empty piles fill king                        ( "you can fill the space with a King" )
  after:
    aces go up
  `),
  layout: (() => { const L = {}; for (let i = 0; i < 4; i++) L['foundation' + i] = { x: 470 + i * 80, y: 60, dx: 0, dy: 0 }; for (let i = 0; i < 18; i++) L['pile' + i] = { x: 44, y: 186 + Math.floor(i / 6) * 96, dx: 21, dy: 0, flow: 'row' + Math.floor(i / 6) }; return L; })(),   // La Belle Lucie's layout: rows of flowing fans
  viewBox: [830, 440],
  idle: 'Play a fan’s top card onto the card one higher in its suit, or up to its foundation. An empty fan takes a king.',
  intro: 'Seventeen fans of three and a single card, all face up. A fan’s top card goes onto the card one higher in its suit, or up to its foundation; aces go up by themselves. An empty fan takes a king. No stock and no redeal.',
  hint: 'The king rule is the difference from La Belle Lucie: an empty fan is a place to dig a king out to.'
}));
