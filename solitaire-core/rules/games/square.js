// Solitaire Workbench by Marlin Eller
// square.js: Square, from the rules in gameRules.txt (line 731):
// "Two decks. 12 tableau piles with one card each and 8 foundations. Twos are moved to the foundations as they
// become available. Build the foundations up in suit to aces. Top cards of the piles and the waste are available.
// Build piles down in suit; one card or a group in proper sequence can move. Spaces are filled automatically from
// the waste or stock. Turn cards from the stock to the waste. No redeal. The same game as Courtyard, using twos
// for foundations instead of aces."
//
// A reading (Marlin): the foundations run two to king and end on the ace, so in this game the ace is the highest
// card, as Courtyard shifted by one. Piles build down in that same order: a king goes on an ace. (Wrapping would also
// let an ace go on a two, but every two goes up at once, so none stays on a pile.)
register(standardGame({
  id: 'square', title: 'Square', eyebrow: 'Game 47 · twos up to aces',
  script: script(`
    2 decks shuffled  waste
    8 foundations
    12 piles deal-up                             ( "12 tableau piles with one card per pile" )
  access:
    waste top  piles builds                      ( "one card or group of cards in the proper sequence can be moved" )
  rules:
    empty foundations fill two
    foundations build up in-suit wrapping 13 high   ( "up in suit to aces": two to king, then the ace )
    foundations one-at-a-time
    piles build down in-suit wrapping            ( the ace is high here, above the king: A K Q ... 3 )
  after:
    starters go up                               ( "twos are moved to the foundations as they become available" )
    empty piles fill from waste                  ( "spaces are automatically filled from the waste ..." )
    empty piles fill from stock                  ( "... or stock piles" )
    unneeded go up                               ( a card no other card can still need goes up by itself, so a won game finishes itself )
  `),
  turn: 'waste deal-up',
  layout: (() => { const L = { stock: { x: 40, y: 60, dx: 0.3, dy: 0 }, waste: { x: 110, y: 60, dx: 0, dy: 0 } }; for (let i = 0; i < 8; i++) L['foundation' + i] = { x: 230 + i * 64, y: 60, dx: 0, dy: 0 }; for (let i = 0; i < 12; i++) L['pile' + i] = { x: 40 + i * 64, y: 180, dx: 0, dy: 22, fit: 440 }; return L; })(),
  viewBox: [780, 700],
  idle: 'Build piles down in suit, the ace above the king; builds move whole. Twos go up by themselves, and the foundations run two to king, then the ace.',
  intro: 'Two decks. Twelve piles of one card. Twos go up by themselves; foundations build up in suit from two to king and end with the ace. Build piles down in suit, with the ace above the king, moving builds whole. An empty pile fills itself at once from the waste, or from the stock. Turn the stock one at a time; no redeal.',
  hint: 'Courtyard with twos as foundations, which makes the ace the last card of each suit.'
}));
