// Solitaire Workbench by Marlin Eller
// idleaces.js: Idle Aces, from the rules in gameRules.txt (line 498):
// "Two decks, 12 foundations. Twos and Kings of each suit are moved to the foundations at the start; four Aces
// move to the four remaining foundations during play. Build the twos up, regardless of suit, to Kings, and the
// Kings down, regardless of suit, to Aces. Turn cards from the stock one at a time onto a waste pile; its top card
// plays to the foundations. The top card of one foundation may move to another when it continues the sequence;
// Aces cannot leave the ace foundations. One redeal."
register(standardGame({
  id: 'idleaces', title: 'Idle Aces', eyebrow: 'Game 38 · twelve foundations, no tableau',
  script: script(`
    2 decks shuffled  waste
    12 foundations
    stock twos one-each   foundations 4 first  start   ( "Twos and Kings of each suit are moved to the foundations at the start" )
    stock kings one-each  foundations 4 last   start
  access:
    waste top  foundations top-not-bottom        ( "you can move the top card from one foundation pile to another"; never a base, so never an ace on its own )
  rules:
    foundations from-two build up                ( "build the twos up, regardless of suits, to Kings" )
    foundations from-king build down             ( "build the Kings down, regardless of suits, to Aces" )
    empty foundations fill ace                   ( "four Aces are moved to four remaining foundations" )
    foundations one-at-a-time
  `),
  turn: 'waste deal-up', redeal: 'waste flip', redeals: 1,
  layout: (() => { const L = { stock: { x: 50, y: 330, dx: 0.2, dy: 0 }, waste: { x: 130, y: 330, dx: 14, dy: 0, fanLast: 3 } }; for (let i = 0; i < 12; i++) L['foundation' + i] = { x: 50 + (i % 4) * 80 + (i >= 4 && i < 8 ? 0 : 0), y: 60 + Math.floor(i / 4) * 90, dx: 0, dy: 0 }; return L; })(),
  labels: () => '<text class="tag" x="400" y="64">TWOS UP</text><text class="tag" x="400" y="154">ACES</text><text class="tag" x="400" y="244">KINGS DOWN</text>',
  viewBox: [480, 400],
  idle: 'Play the waste card up a two-pile, down a king-pile, or as an ace. A foundation’s top card may move to another foundation where it fits.',
  intro: 'Two decks and no tableau: twelve foundations and the waste. A two and a king of each suit start eight of them; twos build up and kings build down, both regardless of suit, and four aces go to the remaining four. Cards may pass between foundations, top card only, wherever they continue a sequence. Turn the stock one card at a time; one redeal.',
  hint: 'Moving cards between foundations is the whole skill: a run on a two-pile can be fed back down onto a king-pile to make room.'
}));
