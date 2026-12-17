// Solitaire Workbench by Marlin Eller
// alternations.js: Alternations, from the rules in gameRules.txt (line 159):
// "Two decks. 7 piles with 7 cards in each; some cards in these piles are closed. Aces are moved to the
// foundations as they become available. Build the foundations up in suit to kings. All top cards are available.
// Build tableau piles down regardless of suit; a single card or a set of cards can move. An empty pile takes any
// card or set. A closed card that becomes the top card of a pile turns over."
//
// A reading: the text does not say which cards are closed; the name suggests every other one, so the cards
// alternate closed and open, the top one open. It says nothing of the 55 cards left over; read as a stock
// turned one card at a time to a waste, with no redeal. "A set of cards" is read as a build in sequence.
register(standardGame({
  id: 'alternations', title: 'Alternations', eyebrow: 'Game 27 · open and closed by turns',
  script: script(`
    2 decks shuffled  waste
    8 foundations
    7 piles  49 around deal-up  every-other-closed  tops face-up   ( "7 cards in each pile; some cards in these piles are closed" )
  access:
    waste top  piles builds
  rules:
    foundations build up in-suit
    empty foundations fill ace
    foundations one-at-a-time
    piles build down                             ( "build tableau piles down regardless of suit" )
    empty piles fill any
  after:
    exposed turn over                            ( "if any of closed cards becomes the top card of a pile, it turns over" )
    aces go up
  `),
  turn: 'waste deal-up',
  layout: (() => { const L = { stock: { x: 40, y: 60, dx: 0.3, dy: 0 }, waste: { x: 110, y: 60, dx: 0, dy: 0 } }; for (let i = 0; i < 8; i++) L['foundation' + i] = { x: 220 + i * 62, y: 60, dx: 0, dy: 0 }; for (let i = 0; i < 7; i++) L['pile' + i] = { x: 60 + i * 90, y: 180, dx: 0, dy: 24, dyDown: 10 }; return L; })(),
  viewBox: [720, 640],
  idle: 'Build piles down regardless of suit; a build in sequence moves whole.',
  intro: 'Two decks. Seven piles of seven, the cards alternately closed and open, the top one open. Aces go up by themselves and the eight foundations build up in suit. Build piles down regardless of suit; a build moves whole; an empty pile takes anything. A closed card turns over when it reaches the top. Turn the stock one card at a time; no redeal.',
  hint: 'Try to expose a closed card with each move.'
}));
