// Solitaire Workbench by Marlin Eller
// checks.js: things that must be true in every game, whatever version is running. The lockstep check proves
// nothing changed; these prove nothing is wrong. A random player drives each game through its own legal moves
// and buttons, and after every action each check below is asked. Run here with the button, or by Claude in node.
const SHUFFLED_REDEALS = { abovebelow: 'Marlin\'s reading: the rules are silent, so the redeal shuffles the gathered cards together', moms: 'her write-up: "add the aces back in, refill open part of the rect"', gaps: '"randomly dealt back"', lucie: '"the entire tableau is reshuffled and redealt"' };
const CHECKS = {
  'A deal id gives the same deal':                  'two deals from one seed are card for card the same',
  'Every card is in exactly one place':             'the table check after every move, and the card count never changes',
  'Only face-up cards can be picked up':            'every card of every offered move is face up',
  'No move goes back where it came from':           'an offered move never targets its own source',
  'Undo puts everything back':                      'restoring the snapshot taken before an action gives the table as it was',
  'Replaying an action gives the same result':      'after undo, the same action does exactly the same thing again',
  'Inside a shuffled pile, cards are face down':    'only a shuffled pile’s top may be face up; a face-up card below it would be dealt in order',
  'Redeals shuffle when the rules say so, and only then': 'a redeal from an empty stock depends on the random numbers exactly when the rules text says it is shuffled',
  'Cards on the foundations never go down':         'nothing the player can do takes a card off the foundations as a whole',
  'Nothing the page offers fails':                  'no offered move or enabled button throws'
};
function signature(t)      { return t.cards.map(c => c.place.name + '#' + c.place.cards.indexOf(c) + (c.up ? 'u' : 'd')).join(',') + JSON.stringify(Object.entries(plainFields(t)).filter(([k, v]) => v !== null && v !== undefined && !TRANSIENT.has(k))); }   // a field set to nothing counts as absent
const TRANSIENT = new Set(['note']);   // the message line is not the table: undo clears it
function onFoundations(t)  { return (t.foundations || []).reduce((n, p) => n + size(p), 0); }
function defaultOptions(d) { return Object.fromEntries((d.options || []).map(o => [o.id, o.value])); }
function variantsOf(d)     { const base = defaultOptions(d), vs = [base]; (d.options || []).forEach(o => o.choices.forEach(([, v]) => v !== o.value && vs.push({ ...base, [o.id]: v }))); return vs; }
function actionsOf(d, t)   { const R = d.test && d.test.RULES, ms = R ? legalMoves(t, R).map(m => ({ move: m, run: x => playMove(x, R, sameMove(x, m)) })) : [];
                             const clicks = d.test && d.test.clicks ? d.test.clicks(t).map(([p, c]) => ({ click: true, run: x => d.click(x, x.places[p.name], c && x.cards[t.cards.indexOf(c)]) })) : [];   // games played by clicking places: the clicks that do something
                             return [...ms, ...clicks, ...(d.buttons || []).filter(b => b.enabled(t)).map(b => ({ button: b, run: x => b.run(x) }))]; }
function sameMove(t, m)    { return { ...m, run: m.run.map(c => t.cards[m.table.cards.indexOf(c)]), to: t.places[m.to.name] }; }
function pickAction(acts, rng) { const up = acts.filter(a => a.move && a.move.to.kind === 'foundation'); return up.length && rng.int(2) ? up[rng.int(up.length)] : acts[rng.int(acts.length)]; }
function checkGame(d, { deals = 6, steps = 200 } = {}) {
  const fails = {}, fail = (name, why) => { (fails[name] = fails[name] || []).length < 3 && fails[name].push(why); };
  let actions = 0, redealsTried = 0;
  for (const o of variantsOf(d)) for (let i = 1; i <= deals; i++) {
    const seed = 1000 + i, a = d.newGame(seed, o), b = d.newGame(seed, o);
    if (signature(a) !== signature(b)) fail('A deal id gives the same deal', `seed ${seed}`);
    const t = a; try { if (d.opening) d.opening(t); } catch (e) { fail('Nothing the page offers fails', 'opening: ' + e.message); continue; }
    const rng = Rng(seed * 7 + 3), total = t.cards.length;
    for (let s = 0; s < steps; s++) {
      if (d.finished(t)) break;
      let acts; try { acts = actionsOf(d, t); } catch (e) { fail('Nothing the page offers fails', 'listing moves: ' + e.message); break; }
      for (const x of acts) if (x.move) { if (x.move.run.some(c => !c.up)) fail('Only face-up cards can be picked up', `${label(x.move.run[0])} from ${x.move.run[0].place.name}`); if (x.move.to === x.move.run[0].place) fail('No move goes back where it came from', x.move.to.name); }
      if (!acts.length) break;
      acts.forEach(x => x.move && (x.move.table = t));
      const act = pickAction(acts, rng), snap = snapshot(t), before = signature(t), up = onFoundations(t), stockWasEmpty = !!t.places.stock && isEmpty(t.places.stock), movesBefore = t.moves;
      try { act.run(t); } catch (e) { fail('Nothing the page offers fails', `${act.button ? act.button.label : 'a move'}: ${e.message}`); break; }
      actions++;
      const after = signature(t), moved = t.moves - movesBefore;
      if (t.cards.length !== total) fail('Every card is in exactly one place', 'card count changed');
      try { checkTable(t); } catch (e) { fail('Every card is in exactly one place', e.message); }
      for (const p of Object.values(t.places)) if (p.shuffled && p.cards.slice(0, -1).some(c => c.up)) fail('Inside a shuffled pile, cards are face down', `${p.name} after ${act.button ? act.button.label : 'a move'}`);
      if (onFoundations(t) < up) fail('Cards on the foundations never go down', `after ${act.button ? act.button.label : 'a move'}`);
      restore(t, snap); if (signature(t) !== before) fail('Undo puts everything back', `after ${act.button ? act.button.label : 'a move'}`);
      act.run(t); if (signature(t) !== after) fail('Replaying an action gives the same result', `${act.button ? act.button.label : 'a move'}`);
      if (act.button && !act.button.repeat && stockWasEmpty && moved >= 4) { redealsTried++;   // a redeal: a button pressed on an empty stock that moved at least a few cards (with fewer, order cannot show)
        const results = [11, 22, 33, 44, 55].map(k => { restore(t, snap); t.rng = Rng(k); act.run(t); return t.cards.map(c => c.place.name + '#' + c.place.cards.indexOf(c)).join(); });
        const random = new Set(results).size > 1, want = !!SHUFFLED_REDEALS[d.id];
        if (random !== want) fail('Redeals shuffle when the rules say so, and only then', `${act.button.label}: ${random ? 'shuffled' : 'kept in order'}, but the rules say ${want ? 'shuffled' : 'not shuffled'}`);
        restore(t, snap); act.run(t); }
    }
  }
  return { id: d.id, title: d.title, actions, redealsTried, fails };
}
function checkAll(defs, opts) { return Object.values(defs).map(d => checkGame(d, opts)); }
