// Solitaire Workbench by Marlin Eller
(() => {
// pokersquares.js: Poker Squares. Twenty-five cards are turned one at a time, and each is placed in an empty square of a
// five by five grid, where it stays. Every row and every column is then a poker hand, and scores by a table.
// New here: a score instead of won or lost, and judging a poker hand, which is a small program of its own.
// Written on the bottom of the library only.
//
// A reading: an ace counts high or low in a straight (A 2 3 4 5 and 10 J Q K A), but a straight does not go round
// the corner (Q K A 2 3 is not one). Unfinished lines score what they already hold, so the total grows as you play.

const N = 5;
const TABLES = {   // points by hand: American and English scoring (Morehead and Mott-Smith)
  american: { 'Royal flush': 100, 'Straight flush': 75, 'Four of a kind': 50, 'Full house': 25, 'Flush': 20, 'Straight': 15, 'Three of a kind': 10, 'Two pairs': 5, 'One pair': 2 },
  english:  { 'Royal flush': 30, 'Straight flush': 30, 'Four of a kind': 16, 'Full house': 10, 'Flush': 5, 'Straight': 12, 'Three of a kind': 6, 'Two pairs': 3, 'One pair': 1 } };
function squares(t)   { return t.squares; }
function nextUp(t)    { return place(t, 'next'); }

function newPokerSquares(seed, o) { const t = Table(seed), deck = shuffled(addPlace(t, 'deck')); t.scoring = (o && o.scoring) || 'american';
  t.squares = addKind(t, 'square', N * N); addPlace(t, 'next'); singleDeck(t, deck); dealUp(deck, nextUp(t)); return t; }

// ---- Play: put the turned card in an empty square; turn the next ----
function placed(t)    { return squares(t).filter(p => !isEmpty(p)).length; }
function click(t, p)  { if (!p || p.kind !== 'square' || !isEmpty(p) || isEmpty(nextUp(t))) return; move([topOf(nextUp(t))], p); t.plays++; if (placed(t) < N * N) dealUp(place(t, 'deck'), nextUp(t)); }

// ---- Judging a hand ----
function lineCards(t, i, across) { return Array.from({ length: N }, (_, k) => squares(t)[across ? i * N + k : k * N + i]).filter(p => !isEmpty(p)).map(topOf); }
function hand(cs)     { const counts = Object.values(cs.reduce((m, c) => (m[c.rank] = (m[c.rank] || 0) + 1, m), {})).sort((a, b) => b - a);
  const five = cs.length === N, flush = five && cs.every(c => c.suit === cs[0].suit), rs = cs.map(c => c.rank).sort((a, b) => a - b);
  const straight = five && counts[0] === 1 && (rs[4] - rs[0] === 4 || rs.join() === '1,10,11,12,13'), royal = straight && rs[0] === 1 && rs[1] === 10;
  return straight && flush ? (royal ? 'Royal flush' : 'Straight flush') : counts[0] === 4 ? 'Four of a kind' : counts[0] === 3 && counts[1] === 2 ? 'Full house'
       : flush ? 'Flush' : straight ? 'Straight' : counts[0] === 3 ? 'Three of a kind' : counts[0] === 2 && counts[1] === 2 ? 'Two pairs' : counts[0] === 2 ? 'One pair' : null; }
function lines(t)     { const out = []; for (let i = 0; i < N; i++) { out.push(['row', i, hand(lineCards(t, i, true))]); out.push(['col', i, hand(lineCards(t, i, false))]); } return out; }
function points(t, h) { return h ? TABLES[t.scoring][h] : 0; }
function score(t)     { return lines(t).reduce((n, [, , h]) => n + points(t, h), 0); }

// ---- Layout: the grid, the card to place, and each line's hand written beside it ----
const X0 = 56, Y0 = 56, DX = 64, DY = 84;
function layout()     { const L = { next: { x: 600, y: 120, dx: 0, dy: 0 } }; for (let i = 0; i < N * N; i++) L['square' + i] = { x: X0 + (i % N) * DX, y: Y0 + Math.floor(i / N) * DY, dx: 0, dy: 0 }; return L; }
function scoreLabels(t) {
  const labels = [[600,60,'PLACE THIS',false]];
  for (const [kind,i,hand] of lines(t)) {
    if (!hand) continue;
    const score = String(points(t,hand));
    if (kind === 'row') labels.push([450,Y0+i*DY,hand+' '+score,false]);
    else labels.push([X0+i*DX,446,short(hand),false],[X0+i*DX,462,score,false]);
  }
  return labels;
}
function short(h)     { return { 'Royal flush': 'Royal', 'Straight flush': 'St. flush', 'Four of a kind': 'Four', 'Full house': 'Full', 'Three of a kind': 'Three', 'Two pairs': '2 pairs', 'One pair': 'Pair' }[h] || h; }

register({
  id: 'pokersquares', title: 'Poker Squares', eyebrow: 'Waypoint · a score, not a win',
  intro: 'Twenty-five cards come up one at a time. Put each one in an empty square of the five by five grid; once placed, it stays. Every row and every column is a poker hand and scores points. Aim for 200 in American scoring, 70 in English.',
  hint: 'The score beside each row and under each column counts what that line already holds.',
  options: [{ id: 'scoring', label: 'Scoring', choices: [['American', 'american'], ['English', 'english']], value: 'american' }],
  viewBox: [700, 520], layout: layout(), scoreLabels,
  newGame: newPokerSquares, click,
  message: t => placed(t) === N * N ? `All 25 placed: ${score(t)} points.` : `Place the ${label(topOf(nextUp(t)))} in an empty square.`,
  finished: t => placed(t) === N * N,
  emptyStats: () => ({ played: 0, best: 0, total: 0 }), record: (t, s) => { s.played++; s.total += score(t); s.best = Math.max(s.best, score(t)); },
  counts: (t, s) => [[score(t), 'Points'], [N * N - placed(t), 'Cards to place'], [s.best || '–', 'Best score'], [s.played ? Math.round(s.total / s.played) : '–', 'Average']],
  test: { clicks: t => isEmpty(nextUp(t)) ? [] : squares(t).filter(isEmpty).map(p => [p, null]), hand }
});
})();
