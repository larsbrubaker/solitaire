// Solitaire Workbench by Marlin Eller
// alhambra.js: Alhambra, from the rules in gameRules.txt (line 124):
// "Two decks. 8 reserve piles with 4 cards per pile and 8 foundations. An Ace and a King of each suit are removed
// from the deck to form the foundations. Build the aces up in suit to kings and the kings down in suit to aces.
// Only the top card of each reserve is available, for the foundations and the waste. Build the waste pile up or
// down regardless of suit, wrapping. You cannot move cards on the reserves. Turn cards from the stock to the
// waste; its top card plays to the foundations. Two redeals."
register(standardGame({
  id: 'alhambra', title: 'Alhambra', eyebrow: 'Game 25 · Crazy Quilt’s foundations, Tri Peaks’ waste',
  script: script(`
    2 decks shuffled  waste
    8 foundations
    stock aces one-each   foundations 4 first  start   ( "an Ace and a King of each suit are removed from the deck" )
    stock kings one-each  foundations 4 last   start
    8 reserves  32 around deal-up                ( "8 reserve piles with 4 cards per pile" )
  access:
    reserves top  waste top
  rules:
    foundations from-ace build up in-suit
    foundations from-king build down in-suit
    foundations one-at-a-time
    waste build up-or-down any-suit wrapping     ( "build the waste pile up or down regardless of suit, wrapping" )
  `),
  turn: 'waste deal-up', redeal: 'waste flip', redeals: 2,
  layout: (() => { const L = { stock: { x: 300, y: 330, dx: 0.3, dy: 0 }, waste: { x: 380, y: 330, dx: 16, dy: 0, fanLast: 3 } }; for (let i = 0; i < 8; i++) { L['foundation' + i] = { x: 60 + i * 76 + (i >= 4 ? 16 : 0), y: 60, dx: 0, dy: 0 }; L['reserve' + i] = { x: 60 + i * 76 + (i >= 4 ? 16 : 0), y: 180, dx: 0, dy: 18 }; } return L; })(),
  labels: () => '<text class="tag" x="174" y="112">ACES UP</text><text class="tag" x="494" y="112">KINGS DOWN</text><text class="tag" x="300" y="382">STOCK</text><text class="tag" x="396" y="382">WASTE</text>',
  viewBox: [660, 400],
  idle: 'Play reserve tops to the foundations, or onto the waste one up or down of any suit; kings and aces wrap.',
  intro: 'Two decks. An ace and a king of each suit start eight foundations: aces build up in suit, kings down. Eight reserves of four; only their top cards play, to the foundations or onto the waste, which builds up or down regardless of suit, wrapping. Turn the stock one card at a time; two redeals.',
  hint: 'The waste works like Tri Peaks’ waste: long runs from the reserves onto it are what keep the game going.'
}));
