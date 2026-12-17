// Solitaire Workbench by Marlin Eller
// babette.js: Babette, from the rules in gameRules.txt (line 191):
// "Two decks. 8 reserve columns; one card is dealt to each at the start. Aces (one of each suit) go to the left
// four foundations and Kings (one of each suit) to the right four during play. Build the Aces up in suit to Kings
// and the Kings down in suit to Aces. Reserve cards that have their lower edge free (a gap below a card) are
// available to play on foundations. Cards cannot move between reserves. Click the stock to deal one card onto
// each reserve column. Gaps in the reserve are never filled. The top card of one foundation may move to another
// of the same suit when it continues the sequence, except the Ace or King at the bottom. One redeal: all reserve
// columns are gathered up in reverse order."
register(standardGame({
  id: 'babette', title: 'Babette', eyebrow: 'Game 29 · free when the space below is empty',
  script: script(`
    2 decks shuffled
    8 foundations  4 across                      ( "the left four foundations" and "the right four" )
    13 8 hanging                                 ( "8 reserve columns", room for all 104 cards )
    reserves next-row deal-up                    ( "one card is dealt to each reserve column at the start" )
  access:
    reserves free                                ( "reserve cards that have their lower edge free ... are available" )
    foundations top-not-bottom                   ( "any or all cards may be transferred ... except the Ace or King at the bottom" )
  rules:
    empty foundations first-row fill ace start-once     ( "Aces (one of each suit) are moved to the left four foundations" )
    empty foundations second-row fill king start-once   ( "Kings (one of each suit) are moved to the right four foundations" )
    foundations from-ace build up in-suit
    foundations from-king build down in-suit
    foundations one-at-a-time
  after:
    starters go up
  `),
  turn: 'reserves next-row deal-up', redeal: 'reserves flip  restart-rows', redeals: 1, turnLabel: 'Deal a row',   // "gaps created in the reserve are never filled"; "all reserve columns are gathered up"
  layout: (() => { const L = { stock: { x: 640, y: 60, dx: 0.3, dy: 0 } }; for (let i = 0; i < 8; i++) L['foundation' + i] = { x: 50 + i * 66 + (i >= 4 ? 16 : 0), y: 60, dx: 0, dy: 0 }; for (let r = 0; r < 13; r++) for (let c = 0; c < 8; c++) L['h' + r + '_' + c] = { x: 50 + c * 66 + (c >= 4 ? 16 : 0), y: 180 + r * 28, dx: 0, dy: 0, noSlot: true }; return L; })(),
  labels: () => '<text class="tag" x="149" y="112">ACES UP</text><text class="tag" x="429" y="112">KINGS DOWN</text><text class="tag" x="640" y="112">STOCK</text>',
  viewBox: [700, 560],
  idle: 'A card is free when the space below it is empty: the bottom card of a column, or a card above a gap. Free cards go up; a foundation’s top card may also move to the other foundation of its suit.',
  intro: 'Two decks. Each deal puts one card at the foot of each of eight columns. A card is free when nothing lies directly below it: the bottom card, or one above a gap, since gaps are never filled. One ace and one king of each suit start the foundations: aces build up in suit, kings down. When the two foundations of a suit meet, cards can pass from one to the other. One redeal gathers the columns.',
  hint: 'Moving cards between a suit’s two foundations is the trick: it lets a card that fits neither now wait for the other end.'
}));
