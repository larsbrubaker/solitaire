// Solitaire Workbench by Marlin Eller
// standard.js: the unwritten prologue. What nearly every rules text assumes and never says:
// the game is won when every card is on the foundations; a card that can go up goes up on one click;
// "All to foundations" plays them up; the stock turns at a click and may be flipped a limited number of times
// (more flips are allowed, but then the win does not count); the score is wins and fewest plays.
// A game that says only what its rules text says hands standardGame its script, layout and words.
//   standardGame({ id, title, eyebrow, intro, hint, script, layout, viewBox, labels?, idle?,
//                  turn?: setup words for a stock click, turnLabel?, redeal?: setup words when the stock is empty,
//                  redeals?: how many count, turnIf?: when the stock may be clicked, goal?: cards up to win,
//                  rank?, targets?, refuse?, extra?: more of the shell's definition })

function standardGame(g) {
  const S = g.script, R = { runs: S.runs, targets: g.targets || (t => oneEmptyOfEach(placesOfKinds(t, S.kinds))), accepts: S.accepts, builds: S.builds, after: settle, rank: g.rank || upFirst, refuse: g.refuse || stuckWords, play: g.play || S.play || undefined };   // play: what a move does, when it is more than moving the run (Monte Carlo's pairs)
  function settle(t)       { S.after(t, R); finishUp(t, R, isWon); }   // the flourish, when the win is certain
  function newGame(seed)   { const t = Table(seed); t.redeals = 0; S.setup(t); return t; }
  function stock(t)        { return place(t, 'stock'); }
  function canTurn(t)      { return !!g.turn && !!stock(t) && (!g.turnIf || g.turnIf(t)) && (!isEmpty(stock(t)) || (!!g.redeal && somethingToRedeal(t))); }
  function somethingToRedeal(t) { const keep = { journal: t.journal.length, sel: t.sel, note: t.note }, snap = snapshot(t), moves = t.moves;   // would the redeal move any card? try it, then put everything back
                                  say(t, typeof g.redeal === 'function' ? g.redeal(t) : g.redeal); const moved = t.moves !== moves; restore(t, snap); t.journal.length = keep.journal; t.sel = keep.sel; t.note = keep.note; return moved; }
  function turnStock(t)    { if (!canTurn(t)) return; t.sel = null; t.note = null; if (isEmpty(stock(t))) { say(t, typeof g.redeal === 'function' ? g.redeal(t) : g.redeal); t.redeals++; } else say(t, typeof g.turn === 'function' ? g.turn(t) : g.turn); settle(t); t.plays++; }
  function click(t, p, c)  { if (p && !isWon(t)) p === stock(t) && g.turn ? turnStock(t) : clickPair(t, R, p, c); }
  function onUp(t)         { return t.foundations.reduce((n, p) => n + size(p), 0); }
  function isWon(t)        { return onUp(t) === (g.goal || t.cards.length); }   // goal: when not every card goes up (Faerie Queen's kings stay)
  function withinRule(t)   { return g.redeals === undefined || t.redeals <= g.redeals; }
  function upMove(t)       { return legalMoves(t, R).find(m => m.to.kind === 'foundation'); }
  function oneUp(t)        { const m = upMove(t); if (m) playMove(t, R, m); }
  function message(t)      { return isWon(t) ? wonWords(t) : t.sel ? choiceWords(t.sel) : t.note || idleWords(t); }
  function wonWords(t)     { return withinRule(t) ? `Won in ${t.plays} plays.` : `All up, but with ${t.redeals} redeals. The rule allows ${g.redeals}, so this one does not count as a win.`; }
  function idleWords(t)    { return (typeof g.idle === 'function' ? g.idle(t) : g.idle || '') + (g.turn && stock(t) ? (isEmpty(stock(t)) ? (canTurn(t) ? ' Click the empty stock to redeal.' : ' The stock is used up.') : ' Click the stock to turn.') : ''); }
  const turnButton = g.turn ? [{ label: g.turnLabel || 'Turn a card', run: turnStock, enabled: canTurn, primary: true }] : [];
  return Object.assign({
    id: g.id, title: g.title, eyebrow: g.eyebrow, intro: g.intro + (S.play ? ' A build of several cards can move too: it is played out, step by step, as the single moves that would carry it.' : ''), hint: g.hint,
    viewBox: g.viewBox, layout: g.layout, newGame, opening: settle, labels: g.labels, marks: t => t.sel ? pairingMarks({}, t.sel) : offerMarks(t), click,
    buttons: [...turnButton, { label: 'All to foundations', run: oneUp, enabled: t => !!upMove(t), repeat: true, primary: !turnButton.length }],
    message, finished: isWon,
    emptyStats: () => ({ won: 0, over: 0, best: null }),
    record: (t, s) => { if (!withinRule(t)) return void s.over++; s.won++; if (s.best === null || t.plays < s.best) s.best = t.plays; },
    counts: (t, s) => [[onUp(t), `Cards on foundations of ${g.goal || t.cards.length}`], stock(t) && g.turn ? [size(stock(t)), 'Cards in the stock'] : [t.plays, 'Plays'],
                       wonCount(s), [s.best === null ? '–' : s.best, 'Fewest plays to win']],
    test: { RULES: R, isWon, settle, turnStock, canTurn }
  }, g.extra || {});
}
function wonCount(s)       { return s.over ? [`${s.won} + ${s.over}`, 'Deals won, + won past the limit'] : [s.won, 'Deals won']; }   // a win past the redeal limit is not a failure: it shows, beside the wins that count
function upFirst(m)        { return m.to.kind === 'foundation' ? 0 : isEmpty(m.to) ? 2 : 1; }   // up if it can; onto a card before into a space
function choiceWords(s)    { const run = s.moves[0].run; return anchorIsSource(s) ? `Choose where the ${label(run[0])}${run.length > 1 ? ' and the cards on it go' : ' goes'}.` : 'Choose a card for this place.'; }
function stuckWords(t, p, c) { return !c ? 'Nothing can move there.' : `Nothing will take the ${label(c)}${c === topOf(c.place) ? '' : ' and the cards on it'}.`; }
