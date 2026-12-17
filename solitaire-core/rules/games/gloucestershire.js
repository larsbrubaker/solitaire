// Solitaire Workbench by Marlin Eller
// gloucestershire.js: Gloucestershire, from the rules in gameRules.txt (line 435):
// "Two decks. 8 tableau piles of three to ten cards from left to right, and 52 open cards, the reserve. Aces are
// moved to the foundations as they become available. Build the foundations up in suit until each pile contains
// 26 cards, wrapping from King to Ace. Top cards of the piles are available. Build piles down in alternating
// color, wrapping from Ace to King; one card or a group in proper sequence can move. Empty tableaus take any card
// or group. All cards in the reserve are available for play on the foundations or tableau piles."
register(standardGame({
  id: 'gloucestershire', title: 'Gloucestershire', eyebrow: 'Game 35 · 26-card foundations',
  script: script(`
    2 decks shuffled
    4 foundations                                ( four piles of 26: a suit's two decks, ace to king twice )
    8 piles staircase deal-up  piles 2 each deal-up   ( "increasing from three to ten from left to right" )
    52 reserves  52 around deal-up               ( "52 open cards - the reserve" )
  access:
    piles builds  reserves top                   ( "all cards in the reserve are available" )
  rules:
    empty foundations fill ace start-once
    foundations build up in-suit wrapping 26 high   ( "until each pile contains 26 cards wrapping from King to Ace" )
    foundations one-at-a-time
    piles build down alternating wrapping        ( "down in sequence and alternating color wrapping from Ace to King" )
    empty piles fill any
  after:
    aces go up
  `),
  layout: (() => { const L = {}; for (let i = 0; i < 4; i++) L['foundation' + i] = { x: 40 + i * 62, y: 60, dx: 0, dy: 0 }; for (let i = 0; i < 52; i++) L['reserve' + i] = { x: 300 + (i % 13) * 34, y: 50 + Math.floor(i / 13) * 34, dx: 0, dy: 0 }; for (let i = 0; i < 8; i++) L['pile' + i] = { x: 50 + i * 86, y: 250, dx: 0, dy: 22 }; return L; })(),
  labels: () => '<text class="tag" x="133" y="112">FOUNDATIONS · 26 EACH</text><text class="tag" x="504" y="200">RESERVE · EVERY CARD FREE</text>',
  viewBox: [760, 760],
  idle: 'Every reserve card is free. Build piles down in alternating colors, wrapping from ace to king; builds move whole.',
  intro: 'Two decks. Eight piles of three to ten cards, and a reserve of 52 open cards, every one of them free. Aces go up, one per suit; each foundation runs ace to king in suit twice, 26 cards. Build piles down in alternating colors, wrapping from ace to king; a build moves whole; an empty pile takes anything.',
  hint: 'With half the deck open in the reserve, this is mostly about order, not luck.'
}));
