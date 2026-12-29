// Page thread: hands out batches of games to Web Workers, adds up their totals, and draws. It never plays a game itself.
const $ = (id) => document.getElementById(id);
const fmt = (n) => Math.round(n).toLocaleString('en-US');
const PHASES = ['Untap', 'Upkeep', 'Draw', 'Main 1', 'Beginning of combat', 'Declare attackers', 'Declare blockers', 'First strike damage', 'Combat damage', 'End of combat', 'Main 2', 'End step', 'Cleanup'];
const MILLION = 1e6;
// Java Forge's pace: about 90 million CPU cycles per turn, taken at 4 GHz
const FORGE_TURNS_PER_CORE_SECOND = 4e9 / 90e6;

let DECKS = [], CARDS = {}, module = null;
const cores = Math.max(1, Math.min(navigator.hardwareConcurrency || 4, 32));
const S = { running: false, mode: 'h2h', games: 0, turns: 0, forgeTurns: 0, last: 0, elapsed: 0, mElapsed: 0, seed: 1, crashes: 0,
  hist: [], h2h: null, grid: null, million: 0, millionDone: false, want: Math.max(1, cores - 1) };

// ---------- workers ----------
const pool = [];
function addWorker() {
  const w = { w: new Worker('worker.js'), busy: false, ready: false, retire: false, msPerGame: 0.3 };
  w.w.onmessage = ({ data: m }) => onWorker(w, m);
  w.w.postMessage({ type: 'init', module });
  pool.push(w);
}
function setWorkers(n) {
  S.want = n; $('wn').textContent = n; $('cores').textContent = n;
  const live = pool.filter((w) => !w.retire);
  for (let i = live.length; i < n; i++) addWorker();
  for (let i = n; i < live.length; i++) live[i].retire = true;
  reap();
  if (S.running) pool.forEach(feed);
}
function reap() { for (let i = pool.length - 1; i >= 0; i--) if (pool[i].retire && !pool[i].busy) { pool[i].w.terminate(); pool.splice(i, 1); } }

function nextPair() {
  const n = DECKS.length;
  if (S.mode === 'h2h') return [+$('deckA').value, +$('deckB').value];
  if (S.mode === 'gauntlet') {
    let best = Infinity, pairs = [];
    for (let a = 0; a < n; a++) for (let b = a + 1; b < n; b++) { const g = S.grid.g[a][b] + S.grid.pending[a][b]; if (g < best) { best = g; pairs = [[a, b]]; } else if (g === best) pairs.push([a, b]); }
    const p = pairs[(Math.random() * pairs.length) | 0]; return Math.random() < 0.5 ? p : [p[1], p[0]];
  }
  return [(Math.random() * n) | 0, (Math.random() * n) | 0];
}
function feed(w) {
  if (!S.running || w.busy || !w.ready || w.retire) return;
  if (S.mode === 'million' && S.million >= MILLION) return;
  const [a, b] = nextPair();
  // about 100 ms of work a batch, so totals stream in smoothly and a stop is quick
  const n = Math.max(10, Math.min(4000, Math.round(100 / w.msPerGame)));
  if (S.mode === 'gauntlet') S.grid.pending[Math.min(a, b)][Math.max(a, b)] += n;
  w.busy = true; w.job = { a, b, n, mode: S.mode };
  w.w.postMessage({ type: 'job', id: 0, a, b, n, seed: S.seed++ });
}
function onWorker(w, m) {
  if (m.type === 'ready') { w.ready = true; feed(w); return; }
  w.busy = false;
  const job = w.job; if (job && job.mode === 'gauntlet' && S.grid) S.grid.pending[Math.min(job.a, job.b)][Math.max(job.a, job.b)] -= job.n;
  if (m.type === 'crash') { S.crashes++; }
  if (m.type === 'done') {
    const st = m.stats; w.msPerGame = 0.7 * w.msPerGame + 0.3 * (m.ms / Math.max(1, st[0]));
    S.games += st[0]; S.turns += st[7]; if (job.mode === S.mode) take(m.a, m.b, st);
    storm.burst(m.a, m.b, st[0]);
  }
  if (w.retire) reap(); else feed(w);
}
function take(a, b, st) {
  for (let i = 0; i < 40; i++) S.hist[i] += st[8 + i];
  if (S.mode === 'h2h') { S.h2h.g += st[0]; S.h2h.a += st[1]; S.h2h.b += st[2]; }
  else if (S.mode === 'gauntlet') { const [x, y] = a < b ? [a, b] : [b, a]; S.grid.g[x][y] += st[0]; S.grid.w[a][b] += st[1]; S.grid.w[b][a] += st[2]; }
  else {
    S.million += st[0];
    if (S.million >= MILLION && !S.millionDone) { S.millionDone = true; stop(); $('raceDone').textContent = `1,000,000 games in ${S.mElapsed.toFixed(1)} seconds`; storm.party(); }
  }
}

// ---------- run state: the totals in the header add up over the whole visit; each mode keeps its own results ----------
function reset() {
  S.hist = new Array(40).fill(0); S.million = 0; S.mElapsed = 0; S.millionDone = false;
  S.h2h = { g: 0, a: 0, b: 0 };
  const n = DECKS.length; const z = () => Array.from({ length: n }, () => new Array(n).fill(0));
  S.grid = { g: z(), w: z(), pending: z() };
  $('raceDone').textContent = '';
}
function start() {
  if (S.mode === 'million' && S.millionDone) reset();
  S.running = true; S.last = performance.now(); $('start').textContent = 'Stop'; $('start').classList.add('stop');
  pool.forEach(feed);
}
function stop() { S.running = false; $('start').textContent = 'Start'; $('start').classList.remove('stop'); }

// ---------- numbers on screen ----------
const rateLog = []; let shown = 0, lastText = 0, lastMilestone = 0; // shown: the turn count on screen, catching up with the real one
function numbers(now) {
  if (S.running) { const d = (now - S.last) / 1000; S.elapsed += d; if (S.mode === 'million') S.mElapsed += d; S.forgeTurns += d * pool.filter((w) => !w.retire).length * FORGE_TURNS_PER_CORE_SECOND; } S.last = now;
  rateLog.push([now, S.turns]); while (rateLog.length > 2 && now - rateLog[0][0] > 1500) rateLog.shift();
  shown += (S.turns - shown) * 0.18; if (S.turns - shown < 1) shown = S.turns;
  if (now - lastText < 50) return; lastText = now;
  $('count').textContent = fmt(shown);
  const [t0, g0] = rateLog[0]; const rate = now > t0 ? (S.turns - g0) / ((now - t0) / 1000) : 0;
  $('rate').textContent = fmt(S.running ? rate : 0);
  $('games').textContent = fmt(S.games);
  $('avg').textContent = S.games ? (S.turns / S.games).toFixed(1) : '0';
  $('clock').textContent = S.elapsed.toFixed(1) + 's';
  const jf = S.forgeTurns;
  $('rsCount').textContent = fmt(shown) + ' turns'; $('jfCount').textContent = (jf < 1000 ? jf.toFixed(1) : fmt(jf)) + ' turns';
  // drawn 1,000 times longer than its true share; at its true size it would be under a pixel
  $('jfBar').style.width = (shown ? Math.min(100, (100 * 1000 * jf) / shown) : 0) + '%';
  if (S.forgeTurns > 0 && S.turns > 0) $('times').textContent = fmt(S.turns / S.forgeTurns) + 'x';
  const m = Math.pow(10, Math.floor(Math.log10(Math.max(1, S.turns))));
  if (m >= 100000 && m > lastMilestone) { lastMilestone = m; $('count').animate([{ transform: 'scale(1.12)' }, { transform: 'scale(1)' }], { duration: 500, easing: 'ease-out' }); }
}
let lastPanel = 0;
function panels(now) {
  if (now - lastPanel < 250) return; lastPanel = now;
  if (S.mode === 'h2h') {
    const { g, a, b } = S.h2h; const pa = g ? a / g : 0, pb = g ? b / g : 0;
    const wa = a + b ? (100 * a) / (a + b) : 50;
    $('barA').style.width = wa + '%'; $('barB').style.width = 100 - wa + '%';
    $('pctA').textContent = g ? `${(100 * pa).toFixed(1)}% wins` : '–'; $('pctB').textContent = g ? `${(100 * pb).toFixed(1)}% wins` : '–';
    $('ci').textContent = g ? `± ${(196 * Math.sqrt((pa * (1 - pa)) / g)).toFixed(2)} points after ${fmt(g)} games` : '';
    const max = Math.max(1, ...S.hist); [...$('hist').children].forEach((d, i) => { d.style.height = (100 * S.hist[i]) / max + '%'; d.dataset.t = `${i === 39 ? '40+' : i + 1} turns: ${fmt(S.hist[i])}`; });
  } else if (S.mode === 'gauntlet') {
    const n = DECKS.length;
    for (let a = 0; a < n; a++) for (let b = 0; b < n; b++) { if (a === b) continue;
      const cell = grid.cells[a][b]; const g = S.grid.g[Math.min(a, b)][Math.max(a, b)]; if (!g) continue;
      const p = S.grid.w[a][b] / g; const d = Math.min(1, Math.abs(p - 0.5) * 2.4);
      cell.style.background = p >= 0.5 ? `rgba(255,61,127,${0.15 + 0.85 * d})` : `rgba(61,155,255,${0.15 + 0.85 * d})`;
      cell.textContent = Math.round(100 * p); cell.title = `${DECKS[a].name} beats ${DECKS[b].name} in ${(100 * p).toFixed(1)}% of ${fmt(g)} games`; }
  } else {
    const p = Math.min(1, S.million / MILLION); $('raceFill').style.width = 100 * p + '%'; $('raceText').textContent = `${fmt(Math.min(S.million, MILLION))} / 1,000,000`;
  }
}

// ---------- background: cards flying past, more of them the faster games finish ----------
const storm = (() => {
  const cv = $('storm'), cx = cv.getContext('2d'); let W = 0, H = 0, dpr = 1; const sprites = []; const imgs = {}; let budget = 0;
  const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
  const resize = () => { dpr = Math.min(2, devicePixelRatio || 1); W = innerWidth; H = innerHeight; cv.width = W * dpr; cv.height = H * dpr; };
  addEventListener('resize', resize); resize();
  const img = (name) => { const c = CARDS[name]; if (!c) return null; if (!imgs[name]) { const i = new Image(); i.src = c.small; imgs[name] = i; } return imgs[name].complete && imgs[name].naturalWidth ? imgs[name] : null; };
  const spells = (d) => DECKS[d].cards.filter(([, n]) => CARDS[n] && !CARDS[n].type.includes('Basic Land'));
  function spawn(name, big) {
    if (sprites.length > (calm ? 20 : 160)) return;
    const z = 0.35 + Math.random() * (big ? 1.1 : 0.75); const fromLeft = Math.random() < 0.5;
    sprites.push({ name, z, x: fromLeft ? -120 : W + 120, y: H * (0.1 + 0.8 * Math.random()), vx: (fromLeft ? 1 : -1) * (180 + 420 * Math.random()) * z, vy: (Math.random() - 0.5) * 120,
      r: (Math.random() - 0.5) * 0.6, vr: (Math.random() - 0.5) * 1.6, life: 1 });
  }
  function burst(a, b, games) { budget = Math.min(24, budget + Math.log10(games + 1) * 1.5); const pool = spells(a).concat(spells(b));
    while (budget >= 1 && pool.length) { budget -= 1; spawn(pool[(Math.random() * pool.length) | 0][1]); } }
  function party() { const names = Object.keys(CARDS); for (let i = 0; i < 140; i++) spawn(names[(Math.random() * names.length) | 0], true); }
  let last = performance.now();
  function draw(now) {
    const dt = Math.min(0.05, (now - last) / 1000); last = now;
    cx.setTransform(dpr, 0, 0, dpr, 0, 0); cx.clearRect(0, 0, W, H);
    sprites.sort((p, q) => p.z - q.z);
    for (let i = sprites.length - 1; i >= 0; i--) {
      const s = sprites[i]; s.x += s.vx * dt; s.y += s.vy * dt; s.r += s.vr * dt;
      if (s.x < -200 || s.x > W + 200) { sprites.splice(i, 1); continue; }
      const w = 90 * s.z, h = w * 1.395, im = img(s.name);
      cx.save(); cx.translate(s.x, s.y); cx.rotate(s.r); cx.globalAlpha = Math.min(0.55, 0.12 + 0.35 * s.z);
      if (im) cx.drawImage(im, -w / 2, -h / 2, w, h); else { cx.fillStyle = '#2a1f44'; cx.fillRect(-w / 2, -h / 2, w, h); }
      cx.restore();
    }
  }
  return { burst, party, draw };
})();

// ---------- the table: one traced game replayed with cards moving between zones ----------
const table = (() => {
  const board = $('board'), tracer = new Worker('worker.js'); const els = new Map(); let frames = [], k = 0, pair = [0, 1], timer = 0, prevLife = [20, 20];
  tracer.onmessage = ({ data: m }) => { if (m.type === 'ready') request(); else if (m.type === 'trace') play(m); else if (m.type === 'crash') setTimeout(request, 500); };
  function request() {
    pair = S.mode === 'h2h' && DECKS.length ? [+$('deckA').value, +$('deckB').value] : [(Math.random() * DECKS.length) | 0, (Math.random() * DECKS.length) | 0];
    tracer.postMessage({ type: 'trace', a: pair[0], b: pair[1], seed: (Math.random() * 1e9) | 0 });
  }
  function play(m) {
    for (const el of els.values()) el.remove(); els.clear(); frames = m.frames; k = 0; prevLife = [20, 20];
    $('name0').textContent = DECKS[m.a].name; $('name1').textContent = DECKS[m.b].name; $('banner').classList.remove('on');
    clearInterval(timer); timer = setInterval(step, 420);
  }
  function step() {
    if (k >= frames.length) { clearInterval(timer); const o = frames[frames.length - 1].o;
      $('banner').textContent = o === 1 ? `${DECKS[pair[0]].name} wins` : o === 2 ? `${DECKS[pair[1]].name} wins` : o === 3 ? 'Draw' : 'Turn limit';
      $('banner').classList.add('on'); setTimeout(request, 2600); return; }
    render(frames[k++]);
  }
  const rel = (el) => { const r = el.getBoundingClientRect(), b = board.getBoundingClientRect(); return { x: r.left - b.left, y: r.top - b.top, w: r.width, h: r.height }; };
  function card(e, name) {
    let el = els.get(e);
    if (!el) { el = document.createElement('div'); el.className = 'card'; const c = CARDS[name];
      if (c) el.style.backgroundImage = `url(${c.small})`; else { el.classList.add('back'); }
      el.title = name; board.appendChild(el); els.set(e, el); el.dataset.fresh = '1'; }
    return el;
  }
  function place(el, x, y, { rot = 0, scale = 1, op = 1 } = {}) {
    const t = `translate(${x}px, ${y}px) rotate(${rot}deg) scale(${scale})`;
    if (el.dataset.fresh) { delete el.dataset.fresh; el.style.transition = 'none'; el.style.transform = el.dataset.from || t; el.style.opacity = 0; el.getBoundingClientRect(); el.style.transition = ''; }
    el.style.transform = t; el.style.opacity = op;
  }
  function row(zone, items, opts) {
    const z = rel(board.querySelector(`[data-z="${zone}"]`)); const cw = parseFloat(getComputedStyle(board).getPropertyValue('--card-w')) * (opts.scale || 1);
    const step = items.length > 1 ? Math.min(cw + 6, (z.w - cw) / (items.length - 1)) : 0;
    items.forEach((it, i) => it(z.x + i * step - (cw / (opts.scale || 1) - cw) / 2, z.y));
  }
  function render(f) {
    const seen = new Set(); const libPos = [rel($('lib0')), rel($('lib1'))];
    for (let p = 0; p < 2; p++) {
      const lp = libPos[p]; const from = `translate(${lp.x}px, ${lp.y}px) scale(.8)`;
      const fresh = (el) => { if (el.dataset.fresh) el.dataset.from = from; };
      row('h' + p, f.h[p].map(([e, n]) => (x, y) => { seen.add(e); const el = card(e, n); fresh(el); el.className = 'card'; place(el, x, y, { scale: 0.72 }); }), { scale: 0.72 });
      const lands = f.b[p].filter((c) => c[2] & 32), others = f.b[p].filter((c) => !(c[2] & 32));
      for (const [zone, list] of [['l' + p, lands], ['c' + p, others]]) {
        row(zone, list.map(([e, n, fl, pw, tf]) => (x, y) => { seen.add(e); const el = card(e, n); fresh(el);
          el.className = 'card' + (fl & 2 ? ' atk' : '') + (fl & 4 ? ' blk' : '');
          el.innerHTML = fl & 16 ? `<span class="pt">${pw}/${tf}</span>` : '';
          place(el, x, y + (fl & 2 ? (p === 0 ? -28 : 28) : 0), { rot: fl & 1 ? 90 : 0 }); }), {});
      }
      const gp = rel($('gy' + p));
      f.g[p].forEach(([e, n], i) => { seen.add(e); const el = card(e, n); fresh(el); el.className = 'card'; el.innerHTML = ''; place(el, gp.x - 6 + Math.min(i, 8) * 1.5, gp.y - 8 - Math.min(i, 8) * 1.5, { scale: 0.8, rot: (i % 5) - 2 }); });
      f.x[p].forEach(([e, n], i) => { seen.add(e); const el = card(e, n); fresh(el); el.className = 'card'; place(el, gp.x - 70 - i * 3, gp.y, { scale: 0.7, op: 0.5 }); });
      $('lib' + p).textContent = f.lb[p];
      const life = $('life' + p); life.textContent = f.l[p];
      if (f.l[p] !== prevLife[p]) { life.classList.remove('hit', 'heal'); void life.offsetWidth; life.classList.add(f.l[p] < prevLife[p] ? 'hit' : 'heal'); setTimeout(() => life.classList.remove('hit', 'heal'), 500); prevLife[p] = f.l[p]; }
    }
    // spells on the stack have no entity here: show them by name in the middle, newest on top
    const sp = rel(board.querySelector('[data-z="st"]'));
    f.s.forEach((n, i) => { const key = 'st' + i + n; seen.add(key); const el = card(key, n); el.className = 'card onstack'; place(el, sp.x - 32 + i * 14, sp.y - 44 - i * 6, { scale: 1.15 }); });
    for (const [e, el] of els) if (!seen.has(e)) { el.style.opacity = 0; els.delete(e); setTimeout(() => el.remove(), 500); }
    $('phase').textContent = `Turn ${f.t} · ${PHASES[f.ph] || ''}`;
    $('tinfo').textContent = `${DECKS[pair[0]].name} vs ${DECKS[pair[1]].name}`;
  }
  return { start: () => tracer.postMessage({ type: 'init', module }) };
})();

// ---------- setup ----------
const grid = { cells: [] };
function buildGrid() {
  const n = DECKS.length, el = $('grid'); el.style.gridTemplateColumns = `minmax(110px, 180px) repeat(${n}, minmax(30px, 1fr))`; el.innerHTML = '<div></div>';
  DECKS.forEach((d) => { const h = document.createElement('div'); h.className = 'h colh'; h.textContent = d.name; el.appendChild(h); });
  grid.cells = DECKS.map((d, a) => { const h = document.createElement('div'); h.className = 'h'; h.textContent = d.name; el.appendChild(h);
    return DECKS.map((_, b) => { const c = document.createElement('div'); c.className = 'c'; if (a === b) c.textContent = '–'; el.appendChild(c); return c; }); });
}
async function main() {
  [DECKS, CARDS] = await Promise.all([fetch('decks.json').then((r) => r.json()), fetch('cards.json').then((r) => r.json())]);
  module = await WebAssembly.compileStreaming(fetch('forge.wasm'));
  for (const id of ['deckA', 'deckB']) $(id).innerHTML = DECKS.map((d, i) => `<option value="${i}">${d.name}${d.kind === 'classic' ? ' (classic)' : ''}</option>`).join('');
  $('deckA').value = Math.max(0, DECKS.findIndex((d) => d.name === 'Mono-Red Burn')); $('deckB').value = Math.max(0, DECKS.findIndex((d) => d.name === 'Mono-Blue Fliers'));
  $('hist').innerHTML = '<div></div>'.repeat(40);
  buildGrid(); reset();
  $('workers').max = cores; $('workers').value = S.want; setWorkers(S.want);
  $('workers').oninput = (ev) => setWorkers(+ev.target.value);
  $('start').onclick = () => (S.running ? stop() : start());
  start();
  for (const id of ['deckA', 'deckB']) $(id).onchange = () => { S.h2h = { g: 0, a: 0, b: 0 }; S.hist.fill(0); };
  document.querySelectorAll('.tabs button').forEach((b) => (b.onclick = () => {
    const was = S.running; stop();
    document.querySelectorAll('.tabs button').forEach((x) => x.classList.toggle('on', x === b));
    document.querySelectorAll('.mode').forEach((x) => x.classList.toggle('on', x.id === b.dataset.mode));
    S.mode = b.dataset.mode; reset(); if (was) start();
  }));
  table.start();
  const frame = (now) => { numbers(now); panels(now); storm.draw(now); requestAnimationFrame(frame); };
  requestAnimationFrame(frame);
}
main();
