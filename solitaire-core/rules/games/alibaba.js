// Solitaire Workbench by Marlin Eller
// alibaba.js: Ali Baba, from the rules in gameRules.txt (line 139):
// "One deck. 10 tableau piles with 4 cards per pile and 4 foundations. Aces are moved to the foundations at the
// start of the game. Build the foundations up in suit to kings. The top cards of the piles and the waste are
// available. Build tableau piles down in suit; one card or a group in proper sequence can be moved. Empty
// tableaus take any card or legal sequence. Turn cards from the stock to the waste. No redeal."
register(standardGame({
  id: 'alibaba', title: 'Ali Baba', eyebrow: 'Game 17 · Forty Thieves, one deck',
  script: script(`
    1 deck shuffled  waste
    4 foundations
    stock aces one-each  foundations start       ( "aces are moved to the foundations at the start of the game" )
    10 piles  40 around deal-up                  ( "10 tableau piles with 4 cards per pile" )
  access:
    waste top  piles builds                      ( "the top cards of tableau piles and the waste pile are available" )
  rules:
    foundations build up in-suit
    foundations one-at-a-time
    piles build down in-suit                     ( "one card or group of cards in the proper sequence can be moved" )
    empty piles fill any
  after:
    unneeded go up
  `),
  turn: 'waste deal-up',                         // "turning over cards from the stock pile to the waste pile"; no redeal
  layout: (() => { const col = i => 40 + i * 64, L = { stock: { x: col(0), y: 52, dx: 0.4, dy: 0 }, waste: { x: col(1), y: 52, dx: 0, dy: 0 } }; for (let i = 0; i < 4; i++) L['foundation' + i] = { x: col(6 + i), y: 52, dx: 0, dy: 0 }; for (let i = 0; i < 10; i++) L['pile' + i] = { x: col(i), y: 166, dx: 0, dy: 24 }; return L; })(),
  viewBox: [660, 560],
  idle: 'Build down in suit; a whole build moves at once.',
  intro: 'One deck: the aces start the foundations, and ten piles of four lie face up. Build piles down in suit; a card moves with any build in suit on it, however long. An empty pile takes any card or build. Turn the short stock one card at a time; there is no redeal.',
  hint: 'A variation of Forty Thieves: one deck, aces out at the start, and builds move whole. The stock is only eight cards.'
}));
