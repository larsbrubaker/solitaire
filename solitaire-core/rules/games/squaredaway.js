// Solitaire Workbench by Marlin Eller
// squaredaway.js: Squared Away, from the rules in gameRules.txt (line 747):
// "One deck. 13 tableau piles with 4 cards per pile and one foundation. Build up all cards on the foundation from
// Ace to King regardless of suits, wrapping from King to Ace. Only the top card of each pile is available for play
// on the foundation. You may build it up or down regardless of suit, one card at a time. Empty tableaus cannot be
// filled. No redeal."
//
// A reading: "from Ace to King" and "up or down" disagree; the rules section is taken as the rule: the foundation
// takes any first card, then one up or one down of any suit, wrapping.
register(standardGame({
  id: 'squaredaway', title: 'Squared Away', eyebrow: 'Game 48 · Golf with no stock',
  script: script(`
    1 deck shuffled
    1 foundation
    13 piles  52 around deal-up                  ( "13 tableau piles with 4 cards per pile" )
  access:
    piles top
  rules:
    empty foundations fill any
    foundations build up-or-down any-suit wrapping   ( "you may build it up or down regardless of suit"; "wrapping from King to Ace" )
  `),
  layout: (() => { const L = { foundation0: { x: 380, y: 60, dx: 0.3, dy: 0 } }; for (let i = 0; i < 13; i++) L['pile' + i] = { x: 50 + (i % 7) * 76 + (i >= 7 ? 38 : 0), y: 180 + Math.floor(i / 7) * 160, dx: 0, dy: 22 }; return L; })(),
  viewBox: [600, 500],
  idle: 'Play a pile’s top card onto the foundation if it is one above or one below, any suit; kings and aces wrap.',
  intro: 'Thirteen piles of four, face up, and one foundation. Start it with any top card, then play top cards one above or one below the foundation card, regardless of suit, wrapping between king and ace. No stock: everything is on the table, and an empty pile stays empty.',
  hint: 'Both “from Ace to King” and “up or down”; read here as up or down, like Golf without a stock.'
}));
