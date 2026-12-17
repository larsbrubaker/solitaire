// Solitaire Workbench by Marlin Eller
// cards.js: the shared library. Clock, Mom's Solitaire, Klondike and FreeCell are built on it.

// ---- Seeded random: every deal has a number ----
function Rng(seed) {
  let s = seed >>> 0;
  return { int: n => Math.floor(next() * n), save: () => s, load: v => { s = v; } };
  function next() {                                   // mulberry32
    s = (s + 0x6D2B79F5) >>> 0;
    let t = Math.imul(s ^ (s >>> 15), 1 | s);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  }
}

// ---- B52: Marlin's integer encoding, ported from richText graphics/B52.java (int range) ----
// A lead digit 1-9, then base-52 letters (A-Z = 0-25, a-z = 26-51). "0" is zero; "0" plus letters is negative.
// Every token starts with a digit and has only letters after it, so tokens pack with no separator.
const B52 = (() => {
  const p52 = [1], nBlock = [10], cumN = [0];
  for (let i = 1; i <= 6; i++) { p52[i] = p52[i - 1] * 52; nBlock[i] = 9 * p52[i]; cumN[i] = cumN[i - 1] + p52[i]; }
  const iL = c => c < 'a' ? c.charCodeAt(0) - 65 : 26 + c.charCodeAt(0) - 97;   // letter -> 0..51
  const cL = i => String.fromCharCode(i < 26 ? 65 + i : 97 + i - 26);           // 0..51 -> letter
  const letters = (k, v) => { let s = ''; for (let i = 0; i < k; i++, v = Math.floor(v / 52)) s = cL(v % 52) + s; return s; };
  const iLs = s => [...s].reduce((n, c) => n * 52 + iL(c), 0);
  const below = k => nBlock.slice(0, k).reduce((a, b) => a + b, 0);            // count of positives in smaller blocks
  function toString(n)  { return n === 0 ? '0' : n > 0 ? pos(n) : neg(n); }
  function pos(n)       { let rem = n; for (let k = 0; ; k++) { if (rem < nBlock[k]) return k ? (Math.floor(rem / p52[k]) + 1) + letters(k, rem % p52[k]) : String(rem); rem -= nBlock[k]; } }
  function neg(n)       { const mag = -n; for (let k = 1; k <= 6; k++) if (mag <= cumN[k]) return '0' + letters(k, mag - cumN[k - 1] - 1); throw new Error('B52 out of range: ' + n); }
  function fromString(s) { if (!/^[0-9][A-Za-z]{0,6}$/.test(s)) return null; const k = s.length - 1; return s[0] === '0' ? (k ? -(cumN[k - 1] + 1 + iLs(s.slice(1))) : 0) : k ? below(k) + (+s[0] - 1) * p52[k] + iLs(s.slice(1)) : +s; }
  return { toString, fromString };
})();

// ---- Deal ids: the seed written in B52 ----
function dealId(seed)     { return B52.toString(seed); }
function seedOf(id)       { return B52.fromString(id); }

// ---- Cards: identity is the object; face is rank + suit ----
const SUITS = ['C', 'D', 'H', 'S'];
const ACE = 1, KING = 13;
function Card(rank, suit) { return { rank, suit, up: false, place: null }; }
function isRed(c)         { return c.suit === 'D' || c.suit === 'H'; }
function faceUp(c)        { c.up = true; }
function faceDown(c)      { c.up = false; }
function rankName(r)      { return ['', 'A', '2', '3', '4', '5', '6', '7', '8', '9', '10', 'J', 'Q', 'K'][r]; }
function suitGlyph(s)     { return { C: '♣', D: '♦', H: '♥', S: '♠' }[s]; }
function label(c)         { return rankName(c.rank) + suitGlyph(c.suit); }

// ---- Words about one card ----
const king = c => c.rank === KING;
const ace  = c => c.rank === ACE;
const jack = c => c.rank === 11;
const queen = c => c.rank === 12;

// ---- Relations: a card against a reference card ----
const oneLower    = (c, r) => c.rank === r.rank - 1;
const oneHigher   = (c, r) => c.rank === r.rank + 1;
const sameSuit    = (c, r) => c.suit === r.suit;
const alternating = (c, r) => isRed(c) !== isRed(r);
const sameColor   = (c, r) => isRed(c) === isRed(r);

// ---- Places: an ordered list of cards; the top is the end ----
function Place(table, name) { return { table, name, cards: [], shuffled: false }; }
function topOf(p)           { return p.cards[p.cards.length - 1]; }
function size(p)            { return p.cards.length; }
function isEmpty(p)         { return size(p) === 0; }
function runFrom(c)         { const a = c.place.cards; return a.slice(a.indexOf(c)); }
function faceUpRuns(p)      { return p.cards.filter(c => c.up).map(runFrom); }   // any face-up card with the cards on it (Klondike, Yukon)
function builtRuns(p, phrase) { const a = p.cards, runs = []; for (let i = a.length - 1; i >= 0 && a[i].up; i--) { runs.push(a.slice(i)); if (i > 0 && !phrase.rels.every(f => f(a[i], a[i - 1]))) break; } return runs; }   // a run stops at a face-down card (Alternations, Baby Spiderette)   // the top cards that follow the build phrase (FreeCell, Forty Thieves)
function supermoveLimit(to, freeCells) { return (freeCells + 1) * 2 ** to.table.piles.filter(p => p !== to && isEmpty(p)).length; }   // a build moves if single moves through empty places could move it

// ---- A rule phrase: "takes one lower, alternating, on top" ----
// neighbor(p) names the reference card; every relation must hold between card and reference.
const onTop = p => topOf(p);
function takes(neighbor, ...rels) { const phrase = (p, c) => { const r = neighbor(p); return !!r && r.up && rels.every(f => f(c, r)); }; phrase.rels = rels; return phrase; }   // the phrase keeps its relations, so other rules can read them

// ---- Table: every place and every card of one game ----
function Table(seed)       { return { seed, rng: Rng(seed), places: {}, cards: [], journal: [], moves: 0, plays: 0 }; }
function addPlace(t, name) { return t.places[name] = Place(t, name); }
function place(t, name)    { return t.places[name]; }
function addKind(t, kind, n) { return Array.from({ length: n }, (_, i) => ofKind(addPlace(t, kind + i), kind)); }
function ofKind(p, kind)   { p.kind = kind; return p; }
function oneEmptyOfEach(ps) { const seen = new Set(), key = p => p.kind === 'foundation' ? p.name : p.kind + '/' + (p.row ?? '');   // every empty foundation counts: a foundation may be pinned to a suit or a column (Algerian, Adela); sameUpOnce merges any that really are alike
  return ps.filter(p => !isEmpty(p) || (!seen.has(key(p)) && seen.add(key(p)))); }   // empty places of one kind are interchangeable, unless they sit in different rows (Adela)

// ---- Creation: the only way a card enters the table ----
function create(t, card, p) { t.cards.push(card); attach([card], p); }
function singleDeck(t, p)   { for (const s of SUITS) for (let r = ACE; r <= KING; r++) create(t, Card(r, s), p); }
// ---- Fewer suits: a variant that changes only the deck. Safe only if no rule asks for a suit or color the deck lacks. ----
const SUIT_SETS = { 1: ['S'], 2: ['S', 'H'], 4: SUITS };      // two suits keep one black and one red
function suitsOf(o)         { return SUIT_SETS[o && o.suits || 4]; }
function suitsOption(...ns) { return { id: 'suits', label: 'Suits', choices: ns.map(n => [n === 1 ? '1 suit' : n + ' suits', n]), value: 4 }; }
function decks(t, p, n, suits = SUITS) { for (let k = 0; k < n * 4 / suits.length; k++) for (const s of suits) for (let r = ACE; r <= KING; r++) create(t, Card(r, s), p); }   // n packs' worth (n x 52 cards) in the given suits; two 6 of clubs are two objects

// ---- The one mutator: move a top run of cards onto a place; the journal remembers the order ----
function move(cards, to)   { if (searchable(cards)) toTop(cards[0]); requireTopRun(cards); detach(cards); attach(cards, to); if (to.shuffled) cards.forEach(faceDown); afterMove(to.table, cards); }   // a card put back into a shuffled pile goes face down, back into the deck (a face-up top would be dealt next, not at random)
function searchable(cards) { return cards.length === 1 && (cards[0].place.shuffled || cards[0].place.loose || cards[0].place.table.dealing); }   // a shuffled place has no order yet, a loose place is a heap (52 Pickup's floor), and while dealing the dealer may take any card ("any kings are extracted from the reserve piles")
function toTop(c)          { const a = c.place.cards, i = a.indexOf(c); if (c.place.shuffled) { a[i] = a[a.length - 1]; a[a.length - 1] = c; } else { a.splice(i, 1); a.push(c); } }   // in an ordered pile the others keep their order
function detach(cards)     { cards[0].place.cards.length -= cards.length; }
function attach(cards, to) { for (const c of cards) { c.place = to; to.cards.push(c); } }
function afterMove(t, cards) { t.moves++; t.macroCache = null; t.journal.push(cards); if (DEBUG) checkTable(t); }

// ---- Debug checks: a bad state is caught in one place ----
let DEBUG = true;
function requireTopRun(cards)  { if (!isTopRun(cards)) fail('move: cards are not the top run of their place'); }
function isTopRun(cards)       { const a = cards[0].place.cards, k = a.length - cards.length; return cards.every((c, i) => a[k + i] === c); }
function checkTable(t)         { const seen = new Set(); for (const p of Object.values(t.places)) checkPlace(p, seen); requireAllSeen(t, seen); }
function checkPlace(p, seen)   { for (const c of p.cards) checkCard(c, p, seen); }
function checkCard(c, p, seen) { if (!c || c.place !== p || seen.has(c)) fail('card in two places: ' + (c ? label(c) : 'a missing card')); seen.add(c); }
function requireAllSeen(t, seen) { if (seen.size !== t.cards.length) fail('cards lost: ' + (t.cards.length - seen.size)); }
function fail(msg)             { throw new Error(msg); }

// ---- Shuffled is a property of a place: draw at random until its order is known ----
function shuffled(p)      { p.shuffled = true; return p; }
function draw(p)          { return p.shuffled && !topOf(p).up ? pickRandom(p) : topOf(p); }   // a face-up top is already decided
function showTop(p)       { if (!isEmpty(p)) faceUp(draw(p)); }                               // decide the top card and turn it up
function deal(from, to)   { move([draw(from)], to); }
function dealUp(from, to) { deal(from, to); faceUp(topOf(to)); }
function pickRandom(p)    { swapToTop(p.cards, p.table.rng.int(size(p))); return topOf(p); }
function swapToTop(a, i)  { const j = a.length - 1; [a[i], a[j]] = [a[j], a[i]]; }

// ---- Snapshots: the whole table as data; undo puts it back ----
// Restoring the random generator too means an undone redeal deals the same cards again.
function snapshot(t)     { return { where: t.cards.map(c => [c.place.name, c.place.cards.indexOf(c), c.up]), shuffled: Object.values(t.places).map(p => p.shuffled), rng: t.rng.save(), fields: plainFields(t) }; }
function plainFields(t)  { const f = {}; for (const [k, v] of Object.entries(t)) if (v === null || typeof v !== 'object') f[k] = v; return f; }
function restore(t, s)   { emptyAll(t, s.shuffled); placeBack(t, s.where); t.rng.load(s.rng); resetFields(t, s.fields); checkTable(t); }
function emptyAll(t, sh) { Object.values(t.places).forEach((p, i) => { p.cards.length = 0; p.shuffled = sh[i]; }); }
function placeBack(t, w) { t.cards.forEach((c, i) => { const [n, k, up] = w[i]; c.place = place(t, n); c.place.cards[k] = c; c.up = up; }); }
function resetFields(t, f) { for (const k of Object.keys(plainFields(t))) if (!(k in f)) delete t[k]; Object.assign(t, f); t.sel = null; t.note = null; t.offer = null; t.macroCache = null; }

// ---- Moves: ACCESS gives the free runs, ACCEPT tests a place ----
// rules = { runs(t): free runs, each the top run of its place;  targets(t): places a run might go;
//           accepts(p, run);  after?(t): what happens by itself;  rank?(m): lower plays first;  refuse?(t, p, c) }
function Move(run, to)     { return { run, to }; }
function legalMoves(t, R)  { return R.runs(t).flatMap(run => R.targets(t).filter(p => p !== run[0].place && R.accepts(p, run)).map(p => Move(run, p))); }
function playMove(t, R, m) { R.play ? R.play(t, m) : move(m.run, m.to); t.plays++; if (R.after) R.after(t); }   // R.play: a move that is not just one move (Pyramid's pair)
function endFree(p)        { return p.ends.some(e => e.every(isEmpty)); }   // "at least one of their shorter edges free" (Crazy Quilt)
function isCovered(p)      { return (p.coveredBy || []).some(q => !isEmpty(q)); }   // "only uncovered cards are available" (Pyramid, Tri Peaks)
function turnExposed(piles) { const p = piles.find(p => !isEmpty(p) && !topOf(p).up); return p ? (faceUp(topOf(p)), true) : false; }   // "a closed card that becomes the top turns over"
function jacksGoUp(t, R)   { const m = legalMoves(t, R).find(m => jack(m.run[0]) && m.run.length === 1 && m.to.kind === 'foundation'); return m ? (move(m.run, m.to), true) : false; }
function emptyPilesFillFromWaste(t) { const w = place(t, 'waste'), p = t.piles.find(isEmpty); return w && !isEmpty(w) && p ? (move([topOf(w)], p), true) : false; }
function indicatorsPileUp(t, R) { const ind = place(t, 'indicator'), m = ind && legalMoves(t, R).find(m => m.to === ind); return m ? (move(m.run, ind), true) : false; }
function fourAlikeGoUp(t)  { const p = t.piles.find(p => size(p) >= 4 && p.cards.slice(-4).every(c => c.rank === topOf(p).rank)); return p ? (move(p.cards.slice(-4), t.foundations[0]), true) : false; }
function emptyPilesFillFromStock(t) { const st = place(t, 'stock'), p = t.piles.find(isEmpty); return st && !isEmpty(st) && p ? (dealUp(st, p), true) : false; }
function acesGoUp(t, R)    { const m = legalMoves(t, R).find(m => ace(m.run[0]) && m.to.kind === 'foundation'); return m ? (move(m.run, m.to), true) : false; }

// ---- "Goes up once no longer needed": safe autoplay, read from the game's own build phrase ----
// The foundation is a one-way door. A card may go through it once every card that could still
// build on it, by the pile phrase in R.builds, is already on a foundation.
function unneededGoUp(t, R)    { const m = legalMoves(t, R).find(m => m.to.kind === 'foundation' && m.run.length === 1 && notNeeded(t, m.run[0], R.builds)); return m ? (move(m.run, m.to), true) : false; }
// The flourish: once nothing is hidden and the foundations alone can finish the game, finish it. Tried first on the
// table and put back, so it only ever plays a win that is certain; it never makes a choice the player could want.
// It only brings cards onto the foundations, never between them: where foundation tops may move (Idle Aces), a card
// could pass back and forth between two foundations forever, and the page froze when the stock ran out.
// Each loop is capped at one move per card: every card goes up at most once, so that is always enough.
function finishUp(t, R, won)    { if (!finishable(t, R, won)) return false; for (let m, n = 0; n < t.cards.length && (m = upNow(t, R)); n++) move(m.run, m.to); return true; }
function finishable(t, R, won)  { const s = place(t, 'stock'); if (won(t) || (s && !isEmpty(s)) || t.cards.some(c => !c.up && c.place.kind !== 'foundation')) return false;
  const snap = snapshot(t), j = t.journal.length; let n = 0; for (let m; n < t.cards.length && (m = upNow(t, R)); n++) move(m.run, m.to); const ok = n > 0 && won(t); restore(t, snap); t.journal.length = j; return ok; }
function upNow(t, R)            { const ups = R.targets(t).filter(p => p.kind === 'foundation'); for (const run of R.runs(t)) if (run[0].place.kind !== 'foundation') for (const p of ups) if (p !== run[0].place && R.accepts(p, run)) return Move(run, p); return null; }
function notNeeded(t, c, phrase)    { return t.cards.every(x => x.place.kind === 'foundation' || !couldBuildOn(x, c, phrase)); }
function couldBuildOn(x, c, phrase) { return phrase.rels.every(f => f(x, c)); }

// ---- Pairing click: a move has two ends, a run and a place; click either ----
function clickPair(t, R, p, c)   { t.note = null; const o = liveOffer(t); t.offer = null; if (!p) return; if (o && p === o.to) return takeBack(t, o); t.sel ? secondClick(t, R, p, c) : firstClick(t, R, p, c); }
// The oops offer: a click that sent a card up when it could have gone to the table leaves an offer on that foundation.
// Clicking the foundation next takes the card back and shows the table places instead; any other click drops the offer.
function liveOffer(t)            { const o = t.offer; return o && t.moves === o.moves && topOf(o.to) === o.card ? o : null; }
function takeBack(t, o)          { restore(t, o.snap); t.sel = { place: o.from, moves: o.alts }; t.note = 'Taken back: choose where on the table it goes.'; }
function upWithOffer(t, R, m, all) { const alts = all.filter(a => a.to.kind !== 'foundation' && a.run[0] === m.run[0]), snap = alts.length && snapshot(t);
  playMove(t, R, m); if (alts.length) t.offer = { to: m.to, card: m.run[m.run.length - 1], from: snap && m.run[0].place, alts, snap, moves: t.moves }, t.note = 'Played up. To put it on the table instead, click that foundation.'; }
function firstClick(t, R, p, c)  { const all = movesTouching(t, R, p, c), ms = sameUpOnce(t, R, best(R, all)); ms.length === 1 ? (ms[0].to.kind === 'foundation' ? upWithOffer(t, R, ms[0], all) : playMove(t, R, ms[0])) : ms.length ? (t.sel = { place: p, moves: ms }) : refuse(t, R, p, c); }
function secondClick(t, R, p, c) { const s = t.sel, m = s.moves.find(m => otherEnd(m, s.place) === p && (m.to === p || !c || m.run.includes(c))); t.sel = null; m ? playMove(t, R, m) : p !== s.place && firstClick(t, R, p, c); }   // a moving run is chosen by clicking a card of it, not just its pile
function movesTouching(t, R, p, c) { const ms = legalMoves(t, R), fromRun = c ? ms.filter(m => grips(R, m, c)) : []; return fromRun.length ? fromRun : !c || c === topOf(p) ? ms.filter(m => m.to === p) : []; }
function grips(R, m, c)          { return R.grip ? R.grip(m, c) : m.run[0] === c; }   // the card you take hold of to make the move; Accordion: any card of the pile
function best(R, ms)             { if (!R.rank || !ms.length || ms[0].to === ms[1]?.to) return ms; const r = Math.min(...ms.map(R.rank)); return ms.filter(m => R.rank(m) === r); }
// Two foundations are the same choice when nothing could tell them apart later: same kind and row, same height,
// the same top rank, and they take exactly the same cards both now and after this card lands (probed with one card
// of each face). Cards never leave a foundation, so beyond that which one a card goes on can't matter.
// Faerie Queen: a 5 offered on three 4s of different suits is one choice. An up foundation on a 6 and a down one
// on an 8 both take the 7, but afterwards one wants an 8 and the other a 6, so they stay two choices.
function sameUpOnce(t, R, ms)    { if (ms.length < 2) return ms; const faces = facesOf(t), seen = new Set();
  return ms.filter(m => { if (m.to.kind !== 'foundation') return true; const k = m.run.map(c => t.cards.indexOf(c)).join() + '|' + upKey(t, R, m.to, faces) + '|' + upKeyAfter(t, R, m, faces); return seen.has(k) ? false : (seen.add(k), true); }); }
function upKey(t, R, p, faces)   { return [p.kind, p.row, p.cards.length, p.cards.length ? topOf(p).rank : '-', faces.map(c => R.accepts(p, [c]) ? 1 : 0).join('')].join('|'); }
function upKeyAfter(t, R, m, faces) { const p = m.to, n = p.cards.length; p.cards.push(...m.run); try { return faces.map(c => R.accepts(p, [c]) ? 1 : 0).join(''); } finally { p.cards.length = n; } }   // a look only: the run is pushed and popped, its cards' places untouched
function facesOf(t)              { const by = new Map(); t.cards.forEach(c => by.has(c.rank + c.suit) || by.set(c.rank + c.suit, c)); return [...by.values()]; }
function otherEnd(m, anchor)     { return m.to === anchor ? m.run[0].place : m.to; }
function anchorIsSource(s)       { return s.moves[0].to !== s.place; }
function refuse(t, R, p, c)      { t.note = R.refuse ? R.refuse(t, p, c) : 'Nothing can move there.'; }
function pairingMarks(m, s)      { s.moves.forEach(mv => { const o = otherEnd(mv, s.place); addMark(m, o.name, 'm-option', o === mv.to ? null : mv.run[0]); }); addMark(m, s.place.name, 'm-chosen', anchorIsSource(s) ? s.moves[0].run[0] : null); return m; }
function offerMarks(t)          { const o = liveOffer(t); return o ? { [o.to.name]: 'm-offer' } : {}; }   // a quiet dashed ring: click here to take it back
function addMark(m, name, cls, card) { (m[name] = [].concat(m[name] || [])).push({ cls, card }); }   // outline the card a move starts from; a target is outlined at its top

// ---- Drawing: the game supplies a layout and marks; the library draws ----
// layout = { placeName: { x, y, dx, dy, dyDown?, fanLast?, turned? } }  x, y = centre of the bottom card;
//          dx, dy = fan step; dyDown = step after a face-down card; fanLast = fan only the last n cards; turned = lying sideways
// marks  = { placeName: className }   an outline drawn round the place's top card
const CARD_W = 50, CARD_H = 70;
// ---- The live layout: a game's layout says where places start; this works out where they are now ----
// A pile fanning downward may not run off the board: unless the game gives its own fit, it gets the room left below it.
// Places marked with the same flow (a row name) sit in a line, each starting where the one before it ends: a fan that
// grows pushes the rest along, and a row too long for the board tightens its fans (La Belle Lucie).
function liveLayout(t, layout, [w, h]) { const out = {}, rows = {};
  for (const [n, at] of Object.entries(layout)) { out[n] = at.flow ? at : { ...at, ...(at.dy > 0 && !at.fit ? { fit: Math.max(0, h - at.y - CARD_H / 2 - 8) } : {}), ...(at.dx > 1 && !at.fitX ? { fitX: Math.max(0, w - at.x - CARD_W / 2 - 8) } : {}) }; if (at.flow) (rows[at.flow] = rows[at.flow] || []).push(n); }
  for (const names of Object.values(rows)) flowRow(t, layout, names, w).forEach((at, i) => out[names[i]] = at);
  return out; }
function flowRow(t, layout, names, w) { const first = layout[names[0]], gap = first.gap ?? 14, n = names.map(k => size(place(t, k))), spread = names.reduce((a, k, i) => a + Math.max(0, n[i] - 1) * layout[k].dx, 0);
  const room = w - 8 - (first.x - CARD_W / 2) - names.length * CARD_W - (names.length - 1) * gap, squeeze = spread > room ? Math.max(0.25, room / spread) : 1;
  let x = first.x - CARD_W / 2; return names.map((k, i) => { const at = { ...layout[k], x: x + CARD_W / 2, dx: layout[k].dx * squeeze }; x += CARD_W + Math.max(0, n[i] - 1) * at.dx + gap; return at; }); }
function positions(p, at)      { if (at.scatter) return p.cards.map(c => p.table.spots.get(c) || [at.x, at.y, 0]);   // scatter: each card lies where it fell, [x, y, tilt] (52 Pickup)
  let x = at.x, y = at.y; const k = fanStart(p, at), squeeze = fitScale(p, at, k), across = at.fitX && at.dx > 0 && (size(p) - 1 - k) * at.dx > at.fitX ? at.fitX / ((size(p) - 1 - k) * at.dx) : 1; return p.cards.map((c, i) => { const xy = [x, y]; if (i >= k) { x += at.dx * across; y += stepAfter(c, at) * squeeze; } return xy; }); }   // fitX: the same squeeze sideways
function fitScale(p, at, k)    { if (!at.fit) return 1; const span = p.cards.slice(k, -1).reduce((h, c) => h + stepAfter(c, at), 0); return span > at.fit ? at.fit / span : 1; }   // fit: the most the fan may grow, in px; a longer pile squeezes (Faerie Queen's uneven piles)
function stepAfter(c, at)      { return !c.up && at.dyDown !== undefined ? at.dyDown : at.dy; }
function fanStart(p, at)       { return at.fanLast ? Math.max(0, size(p) - at.fanLast) : 0; }
function lastXY(xy, at)        { return xy.length ? xy[xy.length - 1] : [at.x, at.y]; }
// ---- Clicking: find what is under a point from the layout, not from the page ----
// The model knows where every card is drawn, so a click is resolved against that: the topmost
// card under the point wins, and an empty place only when no card is there. Works while cards fly.
function hitTest(t, layout, x, y) { let card = null, slot = null; for (const n of Object.keys(layout)) { const p = place(t, n), at = layout[n]; if (inCard(at.x, at.y, x, y, at.turned)) slot = { place: p, card: undefined }; card = cardHit(p, at, x, y) || card; } return card || slot || { place: null, card: undefined }; }
function cardHit(p, at, x, y)     { let hit = null; positions(p, at).forEach((xy, i) => { if (inCard(xy[0], xy[1], x, y, at.turned, xy[2])) hit = { place: p, card: p.cards[i] }; }); return hit; }
function inCard(cx, cy, x, y, turned, tilt) { if (tilt) { const a = -tilt * Math.PI / 180, dx = x - cx, dy = y - cy; x = cx + dx * Math.cos(a) - dy * Math.sin(a); y = cy + dx * Math.sin(a) + dy * Math.cos(a); }   // a tilted card: turn the point back into the card's own frame
  const [w, h] = turned ? [CARD_H, CARD_W] : [CARD_W, CARD_H]; return Math.abs(x - cx) <= w / 2 && Math.abs(y - cy) <= h / 2; }
