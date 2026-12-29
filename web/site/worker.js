// One engine instance per worker. Jobs: play n games of one matchup and return the totals, or trace one game for the table view.
// An engine panic traps the instance; the worker reports it and starts a fresh one.
let mod = null, e = null;
const fresh = async () => { e = (await WebAssembly.instantiate(mod, {})).exports; e.init(); };
onmessage = async ({ data: m }) => {
  if (m.type === 'init') { mod = m.module; await fresh(); postMessage({ type: 'ready' }); return; }
  try {
    if (m.type === 'job') {
      const t0 = performance.now();
      const p = e.run(m.a, m.b, m.n, m.seed);
      const stats = Array.from(new Uint32Array(e.memory.buffer, p, 48));
      postMessage({ type: 'done', id: m.id, a: m.a, b: m.b, stats, ms: performance.now() - t0 });
    } else if (m.type === 'trace') {
      const len = e.trace(m.a, m.b, m.seed);
      const text = new TextDecoder().decode(new Uint8Array(e.memory.buffer, e.trace_ptr(), len));
      postMessage({ type: 'trace', a: m.a, b: m.b, frames: JSON.parse(text) });
    }
  } catch (err) {
    postMessage({ type: 'crash', id: m.id, a: m.a, b: m.b, n: m.n, what: String(err) });
    await fresh();
  }
};
