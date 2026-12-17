// Solitaire Workbench by Marlin Eller
// words.js: the first pass at the script layer, read straight into calls on cards.js.
// A game is described in four vocabularies, switched by the words setup:, access:, rules: and after:,
// the way FORTH switches vocabularies. A line is read left to right; ( comments ) are skipped, and nest.
// Anything clearer in JS stays in JS: the stock, scoring and words for the player.

// ---- Reading: lines of words, sorted into the three vocabularies ----
function script(text)       { const parts = { setup: [], access: [], rules: [], after: [] }; let part = 'setup'; lines(text).forEach(l => { if (l[0].endsWith(':')) part = l.shift().slice(0, -1); if (l.length) parts[part].push(l); }); return compiled(text, parts); }
function lines(text)        { return uncommented(text).split('\n').map(l => l.trim().split(/\s+/).filter(Boolean)).filter(l => l.length); }
function compiled(text, p)  { const rules = p.rules.map(ruleOf), afters = p.after.map(afterOf), builds = buildsOf(rules), access = p.access.flatMap(accessOf), kinds = [...new Set(rules.map(r => r.kind))], macroKinds = new Set(rules.filter(r => r.macro).map(r => r.kind)), single = acceptsOf(rules);
  const macro = (t, run, to) => macroSteps(t, single, kinds, run, to), accepts = macroKinds.size ? (p, run) => run.length > 1 && macroKinds.has(p.kind) ? single(p, [run[0]]) && !!macro(p.table, run, p) : single(p, run) : single;
  return { text, setup: t => { t.dealing = true; p.setup.forEach(l => setupLine(t, l)); delete t.dealing; }, accepts, builds, kinds,
    runs: t => [...access.flatMap(([w, f]) => placesNamed(t, w).flatMap(q => f(q, builds))), ...(macroKinds.size && builds ? placesOfKinds(t, [...macroKinds]).flatMap(q => builtRuns(q, builds).filter(r => r.length > 1)) : [])],
    play: macroKinds.size ? (t, m) => { const steps = m.run.length > 1 && macroKinds.has(m.to.kind) && macro(t, m.run, m.to); steps ? steps.forEach(([c, q]) => move([c], q)) : m.run.length > 1 && macroKinds.has(m.to.kind) ? fail('no single moves carry this build') : move(m.run, m.to); } : null,
    after: (t, R) => { while (afters.some(f => f(t, R))); } }; }
function uncommented(text)  { let depth = 0, out = ''; for (const ch of text) { if (ch === '(') depth++; if (!depth || ch === '\n') out += ch; else out += ' '; if (ch === ')' && depth) depth--; } return out; }   // ( comments ) nest, so they can quote rules text that has parentheses of its own
function say(t, text)       { lines(text).forEach(l => setupLine(t, l)); }   // run setup words in the middle of a game (Mom's redeal)

// ---- Setup vocabulary: numbers go on a stack; nouns choose the places a line is about; verbs act on them ----
const KINDS   = { piles: 'pile', pile: 'pile', foundations: 'foundation', foundation: 'foundation', cells: 'cell', cell: 'cell', reserves: 'reserve' };   // "reserve" alone is Canfield's single named reserve   // "1 foundation" reads better than "1 foundations"
const LISTS   = { pile: 'piles', foundation: 'foundations', cell: 'cells', reserve: 'reserves' };                                                  // where the table keeps them
const NOISE   = new Set(['of', 'rows']);                              // read for the human, ignored by the machine
const CARD_NAME = /^(A|K|Q|J|10|[2-9])[♠♥♦♣]$/;                       // a card named on its face: "A♥" (Alternative's foundations)
function namedCard(s, w)    { const r = { A: 1, J: 11, Q: 12, K: 13 }[w.slice(0, -1)] || +w.slice(0, -1), u = w.slice(-1), c = s.places.flatMap(p => p.cards).find(c => c.rank === r && suitGlyph(c.suit) === u && !(s.cards || []).includes(c)); s.cards = [...(s.cards || []), c || unknownWord(w)]; }
function setupLine(t, words) { const s = { t, stack: [], places: [], cards: null, pattern: null, tops: false }; words.forEach(w => setupWord(s, w)); }
function setupWord(s, w)    { /^\d+$/.test(w) ? s.stack.push(+w) : CARD_NAME.test(w) ? namedCard(s, w) : KINDS[w] ? kindWord(s, w) : NOISE.has(w) || (SETUP[w] || unknownWord(w))(s); }
function unknownWord(w)     { return () => fail('unknown word: ' + w); }
function kindWord(s, w)     { const kind = KINDS[w], list = LISTS[kind]; s.places = s.stack.length ? (s.t[list] = addKind(s.t, kind, s.stack.pop())) : s.t[list]; }   // "7 piles" makes them; "piles" names them
function named(s, name, kind) { const p = place(s.t, name) || addPlace(s.t, name); if (kind) p.kind = kind; s.places = [p]; return p; }
const SETUP = {
  deck:      s => decks(s.t, named(s, 'stock'), s.stack.pop() || 1, suitsOf(s.t)),   // n packs into the stock, in the game's suits
  decks:     s => SETUP.deck(s),
  shuffled:  s => s.places.forEach(p => p.shuffled = true),
  stock:     s => named(s, 'stock'),
  waste:     s => named(s, 'waste', 'waste'),
  discard:   s => s.cards ? discardCards(s) : named(s, 'discard', 'discard'),
  grid:      s => s.stack.length ? makeGrid(s, s.stack.splice(-2)) : (s.places = s.t.grid),
  gaps:      s => s.places = s.t.grid.filter(isEmpty),
  pyramid:   s => makePyramid(s, s.stack.pop()),
  quilt:     s => makeQuilt(s, s.stack.splice(-2)),                   // "8 8 quilt": a grid, cards lying alternately upright and sideways
  peaks:     s => s.stack.length ? makePeaks(s, s.stack.pop()) : (s.places = s.t.peaks),   // "3 peaks" makes them; "peaks" names them
  around:    s => s.pattern = { around: s.stack.length ? s.stack.pop() : Infinity },   // "52 around": round the places, one card at a time; "around" alone: until the stock is empty               // "52 around": round the places, one card at a time
  staircase: s => s.pattern = { staircase: true },                     // 1 to the first, 2 to the next, and so on
  deal:      s => dealInto(s, false),
  'deal-up': s => dealInto(s, true),
  tops:      s => s.tops = s.stack.length ? s.stack.pop() : 1,      // "tops face-up": the top card; "4 tops face-up": the top four (HardCell)
  'face-up': s => { s.places.forEach(p => (s.tops ? p.cards.slice(-s.tops) : p.cards).forEach(faceUp)); s.tops = false; },
  aces:      s => s.cards = s.places.flatMap(p => p.cards).filter(ace),
  kings:     s => s.cards = s.places.flatMap(p => p.cards).filter(king),
  ranks:     s => s.cards = s.stack.splice(0).map(r => anyOf(s.t, s.places.flatMap(p => p.cards).filter(c => c.rank === r))),   // "1 2 3 4 ranks": one card of each rank, any suit
  'one-each': s => s.cards = s.cards.filter((c, i, a) => a.findIndex(d => d.suit === c.suit) === i),   // one card of each suit
  start:     s => { s.cards.forEach((c, i) => { move([c], s.places[i]); faceUp(c); }); s.cards = null; },   // the chosen cards, one to each place named
  'top-up':  s => s.places.forEach(showTop),
  reserve:   s => named(s, 'reserve', 'reserve'),
  cards:     s => s.pattern = { around: s.stack.pop() },               // "13 cards" into one place
  first:     s => s.places = s.places.slice(0, s.stack.length ? s.stack.pop() : 1),   // "first", or "4 first", of the places named
  last:      s => s.places = s.places.slice(-s.stack.pop()),          // "6 last": the last six of the places named
  'every-other-closed': s => s.places.forEach(p => p.cards.forEach((c, i) => i % 2 ? faceUp(c) : faceDown(c))),   // Alternations: "some cards in these piles are closed": read as every other one
  hanging:   s => makeHanging(s, s.stack.splice(-2)),                   // "13 8 hanging": columns of cards, each held free by the space below it (Babette)
  'next-row': s => { const r = s.t.rowsDealt || 0; s.places = s.places.filter(p => p.row === r); s.t.rowsDealt = r + 1; },   // "deal one card onto each reserve column": the next row down
  'restart-rows': s => s.t.rowsDealt = 0,
  tip:       s => named(s, 'tip', 'reserve'),                           // Backbone: "the 23rd card is dealt overlapping both reserve piles"
  'under-tip': s => s.places.forEach(p => p.coveredBy = [place(s.t, 'tip')]),
  'not-a-king': s => s.places.forEach(p => { while (king(topOf(p))) { const k = topOf(p); move([k], place(s.t, 'stock')); faceDown(k); dealUp(place(s.t, 'stock'), p); } }),   // "if this card is a King it is replaced by another card"; it goes back face down, or the stock would draw it again
  'split-at-kings': s => splitAt(s, king),
  'split-at-queens': s => splitAt(s, queen),                             // Intrigue: the same deal, at queens
  twos:      s => s.cards = s.places.flatMap(p => p.cards).filter(c => c.rank === 2),   // Idle Aces: "Twos and Kings of each suit are moved to the foundations"
  stripped:  s => { const box = place(s.t, 'box') || addPlace(s.t, 'box'); place(s.t, 'stock').cards.filter(c => c.rank >= 2 && c.rank <= 6).forEach(c => move([c], box)); },   // Spoilt: "2, 3, 4, 5 and 6 of each suit is removed from the deck"
  separately: s => separateDecks(s),                                    // Above and Below: "each deck is shuffled separately", then one stacked on the other
  reversed:  s => s.places = s.places.slice().reverse(),                // St Helena: "gathered up in reverse order of dealing"
  empties:   s => s.places = s.places.filter(isEmpty),                  // Monte Carlo: deal only into the spaces
  'close-up': s => { while (emptyPilesCloseUp(s.t)); },                // Monte Carlo: "the remaining cards are moved from right to left and from bottom to top to fill the empty spaces"                               // Faerie Queen: a king starts each pile; cards go on it until the next king
  'kings-to-bottom': s => s.places.forEach(p => kingsUnder(s.t, p)),   // Baker's Dozen: "all kings are moved to the bottom of the piles during the deal"
  indicator: s => named(s, 'indicator', 'indicator'),               // Above and Below: "the first card dealt from the stock pile (indicator)"
  occupied:  s => s.places = s.places.filter(p => !isEmpty(p)),       // Algerian: "empty reserve piles cannot be filled", so deals pass them by
  across:    s => { const n = s.stack.pop(); s.places.forEach((p, i) => Object.assign(p, { row: Math.floor(i / n), col: i % n })); },   // "24 foundations 8 across": three rows of eight (Adela)
  'at-a-time': s => s.pattern = { chunk: s.stack.pop() },            // "3 at-a-time": three to a place, then the next, until the stock runs out (La Belle Lucie's fans)
  flip:      s => { SETUP.gather(s); s.places[0].shuffled = false; },   // "waste flip": turn the pile over onto the stock as a block, order kept
  gather:    s => { const st = place(s.t, 'stock'); s.places.forEach(p => { while (!isEmpty(p)) { const c = topOf(p); move([c], st); faceDown(c); } }); s.places = [st]; },   // pick the named places up into the stock, face down
  each:      s => s.pattern = { around: s.stack.pop() * s.places.length },   // "4 each": four rounds, one card to each place per round
  base:      s => s.t.base = topOf(s.places[0]).rank,                  // the card just dealt sets the foundations' starting rank
};
function makeHanging(s, [rows, cols]) { const g = []; for (let r = 0; r < rows; r++) for (let c = 0; c < cols; c++) g.push(cellAt(s.t, 'h' + r + '_' + c, 'reserve', r, c, null)); g.forEach(p => p.ends = [[place(s.t, 'h' + (p.row + 1) + '_' + p.col)].filter(Boolean)]); s.places = s.t.reserves = g; }   // a card is free when the cell below it is empty
function separateDecks(s)  { const st = place(s.t, 'stock'), n = size(st) / 52, packs = Array.from({ length: n }, (_, k) => Object.assign(place(s.t, 'pack' + k) || addPlace(s.t, 'pack' + k), { shuffled: true }));
                             st.cards.slice().forEach((c, i) => move([c], packs[Math.floor(i / 52)])); st.shuffled = false; packs.slice().reverse().forEach(pk => { while (!isEmpty(pk)) deal(pk, st); }); }   // each pack drawn at random into the stock, the first pack last, so it is on top
function splitAt(s, starts) { const st = place(s.t, 'stock'), ps = s.places; let k = 0; move([st.cards.find(starts)], ps[0]); faceUp(topOf(ps[0])); while (!isEmpty(st)) { dealUp(st, ps[k]); const c = topOf(ps[k]); if (starts(c) && ps[k + 1]) move([c], ps[++k]); } }   // a starting card begins each pile; cards go on it until the next
function kingsUnder(t, p)   { const a = p.cards.slice(), hand = place(t, 'hand') || addPlace(t, 'hand'); a.slice().reverse().forEach(c => move([c], hand)); [...a.filter(king), ...a.filter(c => !king(c))].forEach(c => move([c], p)); }   // lift the pile into a hand, put it back kings first; while dealing, any card can come out of the hand
function anyOf(t, cards)    { return cards[t.rng.int(cards.length)]; }   // chosen by the deal's own random numbers, so a deal id fixes it
function discardCards(s)    { const d = place(s.t, 'discard'); s.cards.forEach(c => move([c], d)); s.cards = null; }
function dealInto(s, up)    { const from = place(s.t, 'stock'); dealOrder(s).forEach(p => up ? dealUp(from, p) : deal(from, p)); s.pattern = null; }
function dealOrder(s)       { const ps = s.places, pt = s.pattern || {}; return pt.chunk ? Array.from({ length: Math.min(size(place(s.t, 'stock')), ps.length * pt.chunk) }, (_, i) => ps[Math.floor(i / pt.chunk)]) : pt.around ? Array.from({ length: Math.min(pt.around, size(place(s.t, 'stock'))) }, (_, i) => ps[i % ps.length]) : pt.staircase ? staircase(ps) : ps.slice(0, size(place(s.t, 'stock'))); }   // a plain deal stops when the stock runs out (Agnes's last short row)
function staircase(ps)      { const o = []; for (let row = 0; row < ps.length; row++) for (let i = row; i < ps.length; i++) o.push(ps[i]); return o; }

// ---- Places with a position: a grid of cells (each knows the cell on its left) and a pyramid ----
function makeGrid(s, [rows, cols]) { const g = []; for (let r = 0; r < rows; r++) for (let c = 0; c < cols; c++) g.push(cellAt(s.t, 'r' + r + 'c' + c, 'cell', r, c, c ? g[g.length - 1] : null)); s.places = s.t.grid = g; }
function makePyramid(s, rows)      { const g = []; for (let r = 0; r < rows; r++) for (let c = 0; c <= r; c++) g.push(cellAt(s.t, 'p' + r + '_' + c, 'pyramid', r, c, null)); g.forEach(p => p.coveredBy = p.row < rows - 1 ? [0, 1].map(d => place(s.t, 'p' + (p.row + 1) + '_' + (p.col + d))) : []); s.places = s.t.pyramid = g; }
function makeQuilt(s, [rows, cols]) { const g = []; for (let r = 0; r < rows; r++) for (let c = 0; c < cols; c++) g.push(Object.assign(cellAt(s.t, 'q' + r + '_' + c, 'quilt', r, c, null), { turned: (r + c) % 2 === 1 })); g.forEach(p => p.ends = quiltEnds(s.t, p, rows, cols)); s.places = s.t.quilt = g; }
function quiltEnds(t, p, rows, cols) { const [dr, dc] = p.turned ? [0, 1] : [1, 0]; return [-1, 1].map(d => [place(t, 'q' + (p.row + d * dr) + '_' + (p.col + d * dc))].filter(Boolean)); }   // the cells off each short end; none past the edge
function makePeaks(s, n)           { const g = [n, 2 * n, 3 * n, 3 * n + 1].map((len, r) => Array.from({ length: len }, (_, i) => cellAt(s.t, 'k' + r + '_' + i, 'peak', r, i, null))); g.forEach((row, r) => row.forEach((p, i) => p.coveredBy = r < 3 ? peakCover(r, i).map(j => g[r + 1][j]) : [])); s.places = s.t.peaks = g.flat(); }
function peakCover(r, i)           { const j = r === 0 ? 2 * i : r === 1 ? 3 * Math.floor(i / 2) + i % 2 : i; return [j, j + 1]; }   // each card rests on two in the row below
function cellAt(t, name, kind, row, col, left) { const p = ofKind(addPlace(t, name), kind); Object.assign(p, { row, col, left }); return p; }
const onLeft = p => p.left ? topOf(p.left) : undefined;              // "the card at the left of the gap"

// ---- Rules vocabulary: each line is one way a kind of place accepts cards; a place accepts if any line does ----
//   piles build down alternating        a non-empty pile takes a card one lower, other color, on its top card
//   empty piles fill king                an empty pile takes a king
//   foundations one-at-a-time            a foundation never takes more than one card at once
const RELATIONS = { down: oneLower, up: oneHigher, 'up-or-down': (c, r) => oneLower(c, r) || oneHigher(c, r), 'in-suit': sameSuit, alternating, 'in-color': sameColor, matching: (c, r) => sameSuit(c, r) || c.rank === r.rank, 'same-rank': (c, r) => c.rank === r.rank };   // matching: "in either suit or rank"
const WRAPPED   = { down: (c, r) => ringStep(c, r, -1), up: (c, r) => ringStep(c, r, 1), 'up-or-down': (c, r) => ringStep(c, r, -1) || ringStep(c, r, 1) };
const mod13     = n => ((n % 13) + 13) % 13;
const rankStep  = (r, d) => 1 + mod13(r - 1 + d);                     // the rank d away from r, round the ring: rankStep(1, -1) is a king
const ringStep  = (c, r, d) => (c.rank - r.rank - d) % 13 === 0;      // "wrapping from King to Ace and from Ace to King"
const CARDS     = { ace, king, any: () => true, base: (c, p) => c.rank === p.table.base,         // a test sees the card, the place and the rule
                    'one-or-three-left': (c, p) => [1, 3].includes(p.table.piles.indexOf(c.place) - p.table.piles.indexOf(p)),   // "the pile to its left, or the pile third to its left"
                    'by-base': (c, p) => size(p) < 13 && mod13(c.rank - topOf(p).rank - p.cards[0].rank) === 0,   // Calculation: up by the starting card's rank, wrapping, to the king
                    'from-stock': c => c.place.name === 'stock',
                    queen, jack, two: c => c.rank === 2, five: c => c.rank === 5, six: c => c.rank === 6,
                    'from-two': (c, p) => !isEmpty(p) && p.cards[0].rank === 2,                                  // Idle Aces: "build the twos up ... to Kings"
                    'on-queen': (c, p) => !isEmpty(p) && queen(topOf(p)),                                       // Intrigue: "the top card of any tableau pile can be moved onto an uncovered Queen"
                    touching: (c, p) => Math.abs(c.place.row - p.row) <= 1 && Math.abs(c.place.col - p.col) <= 1,   // Monte Carlo: "adjacent in a row, a diagonal, or a column"
                    'rank-built-above': (c, p) => { const fs = p.table.foundations, i = fs.indexOf(p); return i === 0 || fs[i - 1].cards.some(d => d.rank === c.rank); },   // Osmosis: "a card can be moved only if a card of the same rank has been built on the foundation above"
                    leftmost: (c, p) => p === p.table.piles.find(q => !isEmpty(q) && topOf(q).rank === c.rank),   // Perpetual Motion: "moved to the leftmost of the equal cards"
                    'unless-top-row': c => c.place.kind !== 'pile' || c.place.row !== 0 || c.place.table.redeals > 0,      // St Helena, first deal: top-row cards go to the Ace foundations only
                    'unless-bottom-row': c => c.place.kind !== 'pile' || c.place.row !== 1 || c.place.table.redeals > 0,   // ... and bottom-row cards to the King foundations only
                    'to-queens': c => c.rank <= 12, 'on-king': (c, p) => !isEmpty(p) && king(topOf(p)),   // Faerie Queen: "up ... to queens"; "an uncovered King may be treated as a space"
                    'start-once': (c, p) => !p.table.foundations.some(f => !isEmpty(f) && f.cards[0].rank === c.rank && f.cards[0].suit === c.suit),   // "an Ace and a King of each suit": two decks, but one start per suit
                    'below-base': (c, p) => c.rank === rankStep(p.table.base, -1), 'above-base': (c, p) => c.rank === rankStep(p.table.base, 1),   // Above and Below: one rank lower, one rank higher than the indicator
                    'from-below': (c, p) => !isEmpty(p) && p.cards[0].rank === rankStep(p.table.base, -1), 'from-above': (c, p) => !isEmpty(p) && p.cards[0].rank === rankStep(p.table.base, 1),
                    'finish-with-indicator': (c, p) => size(p) === 12 && c.rank === p.table.base && c.suit === p.cards[0].suit,   // "then each foundation is finished with an indicator of the same suit"
                    'from-waste': c => c.place.name === 'waste',
                    'first-row': (c, p) => p.row === 0, 'second-row': (c, p) => p.row === 1, 'third-row': (c, p) => p.row === 2,   // Adela's three rows of foundations
                    'beside-jack': (c, p) => { const j = p.table.foundations.find(f => f.row === 1 && f.col === p.col); return !isEmpty(j) && j.cards[0].suit === c.suit; },   // "King is placed above the Jack and Queen below": same column, same suit
                    'paired-by-suit': (c, p) => { const i = p.table.foundations.indexOf(p); return c.suit === PAIR_SUITS[Math.floor(i / 2) % 4]; },   // Algerian (Marlin): foundations in pairs, one suit to a pair, ♠ ♥ ♣ ♦
                    'first-of-pair': (c, p) => p.table.foundations.indexOf(p) % 2 === 0, 'second-of-pair': (c, p) => p.table.foundations.indexOf(p) % 2 === 1,
                    'from-ace': (c, p) => !isEmpty(p) && ace(p.cards[0]), 'from-king': (c, p) => !isEmpty(p) && king(p.cards[0]),   // a foundation by the card it started with
                    beaten: (c, p, r) => p.table.piles.some(q => q !== c.place && !isEmpty(q) && sameSuit(topOf(q), c) && high(topOf(q), r) > high(c, r)) };   // "a higher card of its suit shows on another pile"
const PAIR_SUITS = ['S', 'H', 'C', 'D'];   // colours alternate along the row
const high      = (c, r) => r.acesHigh && ace(c) ? 14 : c.rank;
const RULE = {
  build:         r => { r.verb = 'build'; r.empty = false; },
  fill:          r => { r.verb = 'fill'; r.empty = true; },
  empty:         r => r.empty = true,
  gaps:          r => { r.kind = 'cell'; r.empty = true; },              // Mom's word for an empty cell
  left:          r => r.left = true,                                     // only the left column
  'from-left':   r => r.neighbor = onLeft,                               // compare with the card on the left, not the top
  'one-at-a-time': r => r.single = true,
  supermove:       r => r.super = true,
  macros:          r => r.macro = true,                                   // a build moves as the single moves that would carry it, played out step by step                                   // a build moves if single moves through empty cells and piles could move it (FreeCell's limit)
  wrapping:      r => r.wrap = true,                                     // down and up go round: ace follows king
  'any-suit':    r => {},                                                // says out loud that there is no suit test
  take:          r => { r.verb = 'take'; r.empty = undefined; },         // empty or not
  discard:       r => r.kind = 'discard',
  'aces-high':   r => r.acesHigh = true,                                 // "aces in this game are considered to be of the highest rank"
  waste:         r => r.kind = 'waste',
  indicator:     r => r.kind = 'indicator',                                  // Tri Peaks builds on its waste
  tops:          r => r.byTop = true,
  high:          r => { const n = r.n; r.tests.push((c, p) => size(p) < n); },   // "26 high": a pile of at most 26 cards (Gloucestershire; Above and Below's 12)                                    // compare the moving pile's top card, not its bottom (Accordion)
};
function ruleOf(words)      { const r = { kind: null, verb: null, empty: false, left: undefined, neighbor: onTop, names: [], tests: [], single: false, wrap: false }; words.forEach(w => ruleWord(r, w)); return finishRule(r); }
function ruleWord(r, w)     { /^\d+$/.test(w) ? r.n = +w : RELATIONS[w] ? r.names.push(w) : CARDS[w] ? r.tests.push(CARDS[w]) : KINDS[w] ? r.kind = KINDS[w] : (RULE[w] || unknownWord(w))(r); }
function finishRule(r)      { const rels = r.names.map(n => (r.wrap && WRAPPED[n]) || RELATIONS[n]); r.phrase = rels.length ? takes(r.neighbor, ...rels) : null; return r; }
function acceptsOf(rules)   { const ways = rules.filter(r => r.verb), single = new Set(rules.filter(r => r.single).map(r => r.kind)), sup = new Set(rules.filter(r => r.super).map(r => r.kind)); return (p, run) => !(single.has(p.kind) && run.length > 1) && !(sup.has(p.kind) && run.length > supermoveLimit(p, (p.table.cells || []).filter(isEmpty).length)) && ways.some(r => fits(r, p, r.byTop ? run[run.length - 1] : run[0])); }
function fits(r, p, c)      { return r.kind === p.kind && (r.empty === undefined || r.empty === isEmpty(p)) && (r.left === undefined || r.left === (p.col === 0)) && r.tests.every(f => f(c, p, r)) && (!r.phrase || r.phrase(p, c)); }
// ---- Macros: a build moved as the single moves that would carry it (Marlin's generalized supermove) ----
// Only the build's own cards move; they may park on any place that legally takes one card (a cell, an empty pile,
// a table card that takes it) and must end on the target in order, with every other place as it was. Nothing
// one-way happens on the way: no foundations, no stock, no card turned over, and the after-rules wait for the end.
// Best-first: states with more of the build already in place on the target are tried first (moves so far + twice the
// cards still out of place), so a short way is found fast; capped, so a hopeless search gives up quickly.
const MACRO_NODES = 600, MACRO_LONGEST = 8;   // longer builds than this are not searched: supermoves rarely run past a handful of cards
function macroSteps(t, accepts, kinds, run, to) { const cache = t.macroCache || (t.macroCache = new Map()), key = t.cards.indexOf(run[0]) + ':' + run.length + '>' + to.name;
  if (!cache.has(key)) cache.set(key, searchMacro(t, accepts, kinds, run, to)); return cache.get(key); }
function searchMacro(t, accepts, kinds, run, to) { const src = run[0].place, n = run.length; if (n > MACRO_LONGEST) return null;
  const places = Object.values(t.places).filter(q => kinds.includes(q.kind) && q.kind !== 'foundation' && (q === to || q === src || isEmpty(q) || topOf(q).up));
  const base = places.map(q => q === src ? q.cards.slice(0, -n) : q.cards.slice()), saved = places.map(q => q.cards), held = run.map(c => c.place);
  const si = places.indexOf(src), ti = places.indexOf(to), start = places.map((q, i) => i === si ? run.map((c, k) => k) : []);
  const keyOf = st => st.map(a => a.join(',')).join('|'), goal = keyOf(places.map((q, i) => i === ti ? run.map((c, k) => k) : []));
  const lay = st => st.forEach((a, i) => { places[i].cards = base[i].concat(a.map(k => run[k])); a.forEach(k => run[k].place = places[i]); });
  const away = st => { const a = st[ti]; let m = 0; while (m < a.length && a[m] === m) m++; return n - m; }   // cards not yet in their final place
  const seen = new Set([keyOf(start)]), buckets = [[[start, []]]]; let tried = 0;
  try { for (;;) { const f = buckets.findIndex(b => b && b.length); if (f < 0 || tried >= MACRO_NODES) break; { const [st, path] = buckets[f].pop(); tried++; lay(st);
      for (let i = 0; i < st.length; i++) { if (!st[i].length) continue; const k = st[i][st[i].length - 1];
        for (let j = 0; j < st.length; j++) { if (j === i || !accepts(places[j], [run[k]])) continue;
          const next = st.map(a => a.slice()); next[i].pop(); next[j].push(k); const nk = keyOf(next); if (seen.has(nk)) continue;
          const steps = path.concat([[run[k], places[j]]]); if (nk === goal) return steps; seen.add(nk); const g = steps.length + 2 * away(next); (buckets[g] = buckets[g] || []).push([next, steps]); } } } }
    return null; }
  finally { places.forEach((q, i) => q.cards = saved[i]); run.forEach((c, k) => c.place = held[k]); } }
function buildsOf(rules)    { const r = rules.find(r => r.kind === 'pile' && r.verb === 'build'); return r ? r.phrase : null; }   // for "unneeded go up"

// ---- Access vocabulary: which cards may be picked up. A place word, then what of it is free ----
// "the top cards of the tableau piles and the waste are available" -> piles top  waste top
const ACCESS = {
  top:       p => isEmpty(p) || !topOf(p).up ? [] : [[topOf(p)]],          // the top card alone, if face up
  builds:    (p, b) => isEmpty(p) ? [] : builtRuns(p, b),                  // "one card or a group in proper sequence"
  'face-up': p => faceUpRuns(p),                                           // any face-up card, with the cards on it, in order or not (Yukon)
  whole:     p => isEmpty(p) ? [] : [p.cards.slice()],                     // the pile moves as one (Accordion)
};
ACCESS.tops = ACCESS.top;
ACCESS.free = p => !isEmpty(p) && endFree(p) ? [[topOf(p)]] : [];          // "cards that have their lower edge free" (Babette)
ACCESS.uncovered = p => !isEmpty(p) && !isCovered(p) && topOf(p).up ? [[topOf(p)]] : [];   // "uncovered cards of the backbone"
ACCESS['top-not-bottom'] = p => size(p) > 1 ? [[topOf(p)]] : [];            // Babette: "any or all cards ... except the Ace or King at the bottom"
function accessOf(words)    { const out = []; let noun = null; words.forEach(w => ACCESS[w] ? out.push([noun || unknownWord(w), ACCESS[w]]) : noun = w); return out; }
function placesNamed(t, w)  { return KINDS[w] ? Object.values(t.places).filter(p => p.kind === KINDS[w]) : [place(t, w)].filter(Boolean); }   // "piles" is a kind; "waste" a single place
function placesOfKinds(t, kinds) { return Object.values(t.places).filter(p => kinds.includes(p.kind)); }

// ---- After vocabulary: what happens by itself after every play, tried in order until nothing fires ----
// Fixed phrases for now: they read as sentences but do not yet compose from smaller words.
const AFTER = {
  'exposed turn over': exposedTurnOver,
  'uncovered turn over': uncoveredTurnOver,                          // Tri Peaks: a face-down card turns up when nothing covers it
  'empty piles close up': emptyPilesCloseUp,                        // Accordion: "all the other piles are shifted to fill an empty space"
  'aces go up':        acesGoUp,
  'jacks go up':       jacksGoUp,                                   // Adela: "Jacks are moved to the foundations as they become available"
  'empty piles fill from stock': emptyPilesFillFromStock,
  'empty piles fill from waste': emptyPilesFillFromWaste,          // Square: "spaces are automatically filled from the waste or stock piles"
  'four alike go up':  fourAlikeGoUp,
  'indicators pile up': indicatorsPileUp,                          // Above and Below: "the seven other cards of the same rank are piled on top of the first indicator during play as they become available"                              // Perpetual Motion: "if four cards in a row are of the same rank, they are immediately discarded"          // Adela: "spaces are filled automatically from the stock pile"
  'unneeded go up':    unneededGoUp,
  'full suits go up':  fullSuitsGoUp,
  'starters go up':    startersGoUp,                                   // "placed next to it as soon as they become available"
  'empty piles fill from reserve': emptyPilesFillFromReserve,
};
function emptyPilesCloseUp(t) { const ps = t.piles, i = ps.findIndex((p, k) => isEmpty(p) && ps.slice(k + 1).some(q => !isEmpty(q))); if (i < 0) return false; const j = ps.findIndex((q, k) => k > i && !isEmpty(q)); move(ps[j].cards.slice(), ps[i]); return true; }   // the next pile moves into the first gap; repeated until no gap has a pile after it
function uncoveredTurnOver(t) { const p = Object.values(t.places).find(p => p.coveredBy && !isEmpty(p) && !topOf(p).up && !isCovered(p)); return p ? (faceUp(topOf(p)), true) : false; }
function exposedTurnOver(t) { return turnExposed(t.piles) || turnExposed(reserveOf(t)); }
function reserveOf(t)       { const r = place(t, 'reserve'); return r ? [r] : []; }
function startersGoUp(t, R) { const m = legalMoves(t, R).find(m => m.to.kind === 'foundation' && isEmpty(m.to) && m.run.length === 1); return m ? (move(m.run, m.to), true) : false; }
function emptyPilesFillFromReserve(t) { const r = reserveOf(t)[0], p = t.piles.find(isEmpty); return r && !isEmpty(r) && p ? (move([topOf(r)], p), faceUp(topOf(p)), true) : false; }
function afterOf(words)     { return AFTER[words.join(' ')] || fail('unknown after phrase: ' + words.join(' ')); }
function fullSuitsGoUp(t)      { const p = t.piles.find(endsInFullSuit); return p ? (move(p.cards.slice(-13), t.foundations.find(isEmpty)), true) : false; }
function endsInFullSuit(p)  { const a = p.cards.slice(-13); return a.length === 13 && a.every((c, i) => c.up && c.rank === KING - i && sameSuit(c, a[0])); }
