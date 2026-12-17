// Solitaire Workbench by Marlin Eller
// alternative.js: Alternative, from the rules in gameRules.txt (line 175):
// "52 cards. 4 foundations (Ace of Hearts, Ace of Diamonds, King of Spades, King of Clubs). 16 tableau piles of
// three. Build the aces up in suit to kings and the kings down in suit to aces. Only the top card of each pile is
// available. The piles are built up or down in sequence in suit, one card at a time. An emptied pile cannot be
// used again. When the moves are made, click the empty stock to restack: the remaining cards are gathered and
// dealt into piles of 3. One redeal."
//
// A reading: "restack" is read as gathering in order, without a shuffle (as the rules file says of Stacks).
register(standardGame({
  id: 'alternative', title: 'Alternative', eyebrow: 'Game 28 · four named foundations',
  script: script(`
    1 deck shuffled
    4 foundations
    stock A♥ A♦ K♠ K♣  foundations start           ( "Ace of Hearts, Ace of Diamonds, King of Spades, King of Clubs" )
    16 piles  3 at-a-time deal-up                ( "16 tableau piles (three cards in each)" )
  access:
    piles top                                    ( "only one card at a time may be moved" )
  rules:
    foundations from-ace build up in-suit
    foundations from-king build down in-suit
    foundations one-at-a-time
    piles build up-or-down in-suit               ( no fill line: "if you move all the cards from a pile it cannot be resumed" )
    piles macros                                 ( a build moves as the single moves that would carry it )
  `),
  turn: 'piles flip  piles 3 at-a-time deal-up', redeal: 'piles flip  piles 3 at-a-time deal-up', redeals: 1, turnLabel: 'Restack',   // "gathered together and dealt out into tableaus with 3 cards in each"
  layout: (() => { const L = { stock: { x: 40, y: 60, dx: 0, dy: 0 } }; for (let i = 0; i < 4; i++) L['foundation' + i] = { x: 40, y: 170 + i * 90, dx: 0, dy: 0 }; for (let i = 0; i < 16; i++) L['pile' + i] = { x: 140, y: 80 + Math.floor(i / 4) * 100, dx: 20, dy: 0, flow: 'row' + Math.floor(i / 4), gap: 24 }; return L; })(),   // rows of flowing fans
  labels: () => '<text class="tag" x="40" y="112">RESTACK</text>',
  viewBox: [720, 520],
  idle: 'Play pile tops up or down in suit onto each other or to the foundations: hearts and diamonds go up from the ace, spades and clubs down from the king. An empty pile stays empty.',
  intro: 'One deck. The ace of hearts, ace of diamonds, king of spades and king of clubs start the foundations: the red suits build up, the black suits down. Sixteen piles of three; only top cards move, one at a time, onto a card of the same suit one higher or lower. An emptied pile stays empty. When stuck, restack: the piles are gathered and dealt again in threes. One redeal.',
  hint: 'Building both ways on the piles lets a suit be turned around: a run going the wrong way can be reversed card by card.'
}));
