// Solitaire Workbench by Marlin Eller
const GAMES = {};
function register(d)   { GAMES[d.id] = { ...DEFAULTS, ...d }; }   // a game need only say what is different
const DEFAULTS = { eyebrow: '', intro: '', hint: '', viewBox: [600, 400], layout: {}, marks: () => ({}), click: () => {}, buttons: [],
                   message: t => t.note || '', finished: () => false, emptyStats: () => ({}), record: () => {}, counts: () => [] };
