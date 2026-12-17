// Solitaire Workbench by Marlin Eller
// bakers.js: Baker's Dozen, from the rules in gameRules.txt (line 239):
// "One deck. 4 foundations and 13 tableau piles with 4 cards in each. All Kings are moved to the bottom of the
// piles during the deal. Aces are moved to the foundations as they become available. Build the foundations up
// in suit to kings. The top cards of the piles are available. Build piles down regardless of suit, one card
// at a time. Empty tableaus cannot be filled. The piles fan down and are visible."
register(standardGame({
  id: 'bakers', title: 'Baker’s Dozen', eyebrow: 'Game 20 · kings to the bottom',
  script: script(`
    1 deck shuffled
    4 foundations
    13 piles  52 around deal-up  kings-to-bottom ( "all Kings are moved to the bottom of the piles during the deal" )
  access:
    piles top                                    ( "you can move only one card at a time" )
  rules:
    foundations build up in-suit
    empty foundations fill ace
    piles build down                             ( "down regardless of suit"; no fill line: "empty tableaus cannot be filled" )
    piles macros                                 ( a build moves as the single moves that would carry it )
  after:
    aces go up
    unneeded go up
  `),
  layout: (() => { const col = i => 40 + i * 64, L = {}; for (let i = 0; i < 13; i++) L['pile' + i] = { x: col(i < 7 ? i : i - 7) + (i < 7 ? 0 : 32), y: i < 7 ? 52 : 290, dx: 0, dy: 24 }; for (let i = 0; i < 4; i++) L['foundation' + i] = { x: 520 + (i % 2) * 64, y: 52 + Math.floor(i / 2) * 238, dx: 0, dy: 0 }; return L; })(),
  viewBox: [640, 540],
  idle: 'Move a top card onto a card one higher of any suit, or up to its foundation. Kings were dealt to the bottom; an empty pile stays empty.',
  intro: 'Thirteen piles of four, all face up, with every king moved to the bottom of its pile in the deal. Move top cards one at a time onto a card one higher of any suit, or up to the foundations, which start with the aces and build up in suit. An empty pile is never filled.',
  hint: 'With the kings out of the way, most deals can be won; the work is choosing the order.'
}));
