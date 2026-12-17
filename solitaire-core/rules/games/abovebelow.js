// Solitaire Workbench by Marlin Eller
// abovebelow.js: Above and Below, from the rules in gameRules.txt (line 1):
// "Two decks, each shuffled separately. 4 tableau piles and eight foundations. The first card dealt from the
// stock pile ('indicator') defines the starter cards of the foundations. The seven other cards of the same rank
// are piled on top of the first indicator during play as they become available. Four cards one rank lower than
// the indicator (one of each suit) start the left four foundations, four one rank higher the right four.
// Build the left four down in suit and the right four up in suit, wrapping, until each holds 12 cards; then each
// is finished with an indicator of the same suit. Turn cards from the stock to the waste. The top cards of the
// piles and the waste are available. Waste cards may go on the piles without restriction; pile tops only go to
// the foundations. When the stock is empty, click it to pick up the tableau piles. One redeal."
//
// A reading, not a translation, settled with Marlin: the text piles all eight indicators on the first AND
// finishes all eight foundations with one, but there are only eight. An indicator that turns up must go to the
// indicator pile; the pile's top card may later finish a foundation, so the pile may go blank for a while; the
// game is won when all 104 cards are on the foundations. "Each deck is shuffled separately" is taken at its word:
// the first 52 cards are one whole deck, the second 52 the other. The text is silent on the redeal; it gathers
// the piles and the waste and shuffles them together.
register(standardGame({
  id: 'abovebelow', title: 'Above and Below', eyebrow: 'Game 22 · an indicator sets the ranks',
  script: script(`
    2 decks shuffled separately  waste           ( "two decks (104 cards). Each deck is shuffled separately" )
    indicator deal-up base                       ( "the first card dealt from the stock pile ('indicator')" )
    8 foundations  4 across                      ( "the left four foundations" and "the right four" )
    4 piles
  access:
    waste top  piles top  indicator top
  rules:
    empty foundations first-row fill below-base start-once    ( "four cards one rank lower ... are moved to the left four foundations" )
    empty foundations second-row fill above-base start-once   ( "four cards one rank higher ... are moved to the right four foundations" )
    foundations from-below build down in-suit wrapping 12 high
    foundations from-above build up in-suit wrapping 12 high
    foundations build finish-with-indicator      ( "then each foundation is finished with an indicator of the same suit" )
    foundations one-at-a-time
    indicator build base                         ( "the seven other cards of the same rank are piled on top of the first" )
    piles take any from-waste                    ( "no restrictions on placing cards from the waste pile onto the tableau piles" )
  after:
    indicators pile up                           ( "the seven other cards of the same rank are piled on top of the first indicator during play as they become available" )
  `),
  turn: 'waste deal-up', redeal: 'piles gather  waste gather  shuffled', redeals: 1,   // "click on it to pick up the tableau piles"; shuffled together (Marlin's reading)
  layout: (() => { const L = { stock: { x: 40, y: 60, dx: 0.3, dy: 0 }, waste: { x: 110, y: 60, dx: 0, dy: 0 }, indicator: { x: 390, y: 200, dx: 0, dy: 3 } }; for (let i = 0; i < 8; i++) L['foundation' + i] = { x: 220 + (i % 4) * 66 + (i >= 4 ? 300 : 0), y: 60, dx: 0, dy: 0 }; for (let i = 0; i < 4; i++) L['pile' + i] = { x: 220 + i * 66 + (i >= 2 ? 300 : 0) - (i >= 2 ? 132 : 0) + (i >= 2 ? 0 : 0), y: 200, dx: 0, dy: 22 }; return L; })(),
  labels: t => `<text class="tag" x="319" y="112">FROM ${rankName(rankStep(t.base, -1))} DOWN</text><text class="tag" x="619" y="112">FROM ${rankName(rankStep(t.base, 1))} UP</text><text class="tag" x="390" y="160">INDICATOR ${rankName(t.base)}</text><text class="tag" x="40" y="112">STOCK</text><text class="tag" x="110" y="112">WASTE</text>`,
  viewBox: [800, 560],
  idle: t => `Left foundations start at ${rankName(rankStep(t.base, -1))} and go down in suit; right ones start at ${rankName(rankStep(t.base, 1))} and go up; each takes twelve, then an indicator (${rankName(t.base)}) of its suit. Waste cards may go on any pile; pile tops only go up.`,
  intro: 'Two decks. The first card turned is the indicator: its rank sets everything. Cards one rank below it start four foundations that build down in suit; cards one rank above start four that build up; both wrap. Each foundation takes twelve cards and is then finished with an indicator of its own suit. Turn the stock to the waste; waste cards may go onto any of four piles, whose tops can only go up. One redeal picks up the piles.',
  hint: 'The skill is choosing which pile each card goes on; avoid burying lower cards under higher ones. The indicator pile is where spare indicators wait.'
}));
