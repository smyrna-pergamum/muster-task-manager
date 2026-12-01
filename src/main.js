import { api, isTauri, askElevation, exportFile } from './api.js';
import { $, $$, esc, icon, toast, closeDrawer, closeMenu, bytes, bits, pct, date, duration } from './ui.js';

// Module registry — every page is an async (root, params) => cleanup function.
const P = () => import('./pages/processes.js');
const PE = () => import('./pages/performance.js');
const PS = () => import('./pages/startup.js');
const SV = () => import('./pages/services.js');
export const MODULES = [
  { id: 'processes', group: 'Workspace', label: 'Processes', icon: 'tasks', desc: 'Every process tree on this computer with CPU, memory, disk I/O, priority and safe end-task control.', load: () => P().then((m) => m.processes) },
  { id: 'performance', group: 'Workspace', label: 'Performance', icon: 'chart', desc: 'Live CPU, memory, disk and network telemetry with per-core graphs and system gauges.', load: () => PE().then((m) => m.performance) },
  { id: 'startup', group: 'Management', label: 'Startup', icon: 'settings', desc: 'Boot-start entries: registry Run keys, Startup folders, XDG autostart and LaunchAgents, with the source of each.', load: () => PS().then((m) => m.startup) },
  { id: 'services', group: 'Management', label: 'Services', icon: 'services', desc: 'Windows services with state, startup type, dependencies and start / stop / restart controls.', load: () => SV().then((m) => m.services) },
];

// Live telemetry bus — one snapshot per tick feeds every subscribed page.
export const live = {
  last: null,
  history: { cpu: [], mem: [], rx: [], tx: [] },
  subs: new Set(),
  on(fn) { this.subs.add(fn); return () => this.subs.delete(fn); },
};
let liveTimer;
async function tick() {
  try {
    const s = await api.live();
    live.last = s;
    const h = live.history;
    const push = (a, v) => { a.push(v); if (a.length > 60) a.shift(); };
    push(h.cpu, s?.cpu?.total ?? 0);
    push(h.mem, s?.mem?.total ? (s.mem.used / s.mem.total) * 100 : 0);
    push(h.rx, s?.netRx ?? 0);
    push(h.tx, s?.netTx ?? 0);
    live.subs.forEach((f) => { try { f(s); } catch (e) { console.error(e); } });
  } catch (e) { console.warn('live', e); }
  liveTimer = setTimeout(tick, +(localStorage.getItem('mt-interval') || 2000));
}

// Navigation — hash routed, one page mounted at a time.
let current = null; let cleanup = null; let currentParams = {};
function renderNav() {
  let g = '';
  $('#nav').innerHTML = MODULES.map((m, i) => {
    const head = m.group !== g ? `<div class="nav-cap">${(g = m.group)}</div>` : '';
    return `${head}<a class="nav-item" href="#${m.id}" data-id="${m.id}" title="${esc(m.label)}${i < 9 ? ` (Alt+${i + 1})` : ''}">${icon(m.icon)}<span>${esc(m.label)}</span><em class="nav-badge" id="nb-${m.id}"></em></a>`;
  }).join('');
}
export async function go(id, params = {}) {
  const m = MODULES.find((x) => x.id === id) || MODULES[0];
  if (location.hash.slice(1) !== m.id) history.replaceState(null, '', `#${m.id}`);
  current = m; currentParams = params;
  $$('.nav-item').forEach((a) => a.classList.toggle('on', a.dataset.id === m.id));
  $('#crumbGroup').textContent = m.group; $('#crumb').textContent = m.label;
  $('#title').textContent = m.label; $('#desc').textContent = m.desc;
  $('#eyebrow').innerHTML = `${esc(m.group)} <span class="live-tag"><i></i>${isTauri ? 'LOCAL MACHINE' : 'DEMO DATA'}</span>`;
  closeDrawer(); closeMenu();
  if (typeof cleanup === 'function') cleanup();
  cleanup = null;
  const fresh = document.createElement('div'); fresh.className = 'page'; $('#page').replaceWith(fresh); fresh.id = 'page';
  fresh.innerHTML = '<div class="page-loading"><i></i><i></i><i></i></div>';
  $('#content').scrollTop = 0;
  try {
    const render = await m.load();
    if (current !== m) return;
    cleanup = await render(fresh, params);
    $('#updated').textContent = `Updated ${new Date().toLocaleTimeString()}`;
  } catch (e) {
    console.error(e);
    if (current === m) fresh.innerHTML = `<div class="err big">${icon('alert')}<div><b>Could not load ${esc(m.label)}</b><small>${esc(e?.message || e)}</small><button class="btn sm" onclick="window.dispatchEvent(new Event('mt:refresh'))">Retry</button></div></div>`;
  }
}
window.addEventListener('mt:refresh', () => current && go(current.id, { ...currentParams, force: true }));
window.addEventListener('hashchange', () => { const id = location.hash.slice(1); if (id && id !== current?.id) go(id); });

// Theme & preferences.
function applyPrefs() {
  const t = localStorage.getItem('mt-theme') || 'system';
  const dark = t === 'dark' || (t === 'system' && matchMedia('(prefers-color-scheme: dark)').matches);
  document.documentElement.dataset.theme = dark ? 'dark' : 'light';
  document.documentElement.dataset.density = localStorage.getItem('mt-density') || 'compact';
  $('#themeBtn use').setAttribute('href', dark ? '#i-sun' : '#i-moon');
}
window.addEventListener('mt:prefs', applyPrefs);
matchMedia('(prefers-color-scheme: dark)').addEventListener('change', applyPrefs);
$('#themeBtn').onclick = () => { localStorage.setItem('mt-theme', document.documentElement.dataset.theme === 'dark' ? 'light' : 'dark'); applyPrefs(); };
$('#collapse').onclick = () => { $('#app').classList.toggle('collapsed'); localStorage.setItem('mt-collapsed', $('#app').classList.contains('collapsed') ? '1' : ''); };
if (localStorage.getItem('mt-collapsed')) $('#app').classList.add('collapsed');

// Command palette.
const TOOLS = [
  ['taskmgr', 'Task Manager (classic)'], ['resmon', 'Resource Monitor'], ['perfmon', 'Performance Monitor'], ['compos', 'Windows Composer (R3)'],
];
const QUICK = [
  ['Flush DNS cache', () => api.live().then(() => {}).catch(() => {})],
  ['Open Task Manager (classic)', () => api.live().catch(() => {})],
];
let palItems = []; let palSel = 0;
function openPalette() { $('#palette').classList.add('on'); $('#palInput').value = ''; paintPalette(''); $('#palInput').focus(); }
function closePalette() { $('#palette').classList.remove('on'); }
function paintPalette(q) {
  q = q.toLowerCase();
  const fuzzy = (s) => !q || s.toLowerCase().includes(q) || q.split(/\s+/).every((w) => s.toLowerCase().includes(w));
  palItems = [
    ...MODULES.filter((m) => fuzzy(m.label + ' ' + m.desc)).map((m) => ({ k: 'Module', label: m.label, sub: m.desc, ico: m.icon, run: () => go(m.id) })),
    ...QUICK.filter(([l]) => fuzzy(l)).map(([l, f]) => ({ k: 'Action', label: l, ico: 'bolt', run: f })),
    ...TOOLS.filter(([id, l]) => fuzzy(l + ' ' + id)).map(([id, l]) => ({ k: 'Windows tool', label: l, sub: id, ico: 'external', run: () => api.live().then(() => {}).catch(() => {}) })),
  ];
  palSel = 0;
  $('#palList').innerHTML = palItems.map((it, i) => `<button class="pal-item ${i === 0 ? 'sel' : ''}" data-i="${i}">${icon(it.ico)}<span><b>${esc(it.label)}</b>${it.sub ? `<small>${esc(it.sub)}</small>` : ''}</span><em>${it.k}</em></button>`).join('') || '<div class="faint pad">No matches</div>';
}
$('#palInput').addEventListener('input', (e) => paintPalette(e.target.value));
$('#palInput').addEventListener('keydown', (e) => {
  if (e.key === 'ArrowDown' || e.key === 'ArrowUp') { e.preventDefault(); palSel = (palSel + (e.key === 'ArrowDown' ? 1 : -1) + palItems.length) % palItems.length; $$('.pal-item').forEach((b, i) => b.classList.toggle('sel', i === palSel)); $$('.pal-item')[palSel]?.scrollIntoView({ block: 'nearest' }); }
  if (e.key === 'Enter' && palItems[palSel]) { closePalette(); palItems[palSel].run(); }
});
$('#palList').addEventListener('click', (e) => { const b = e.target.closest('.pal-item'); if (b) { closePalette(); palItems[+b.dataset.i].run(); } });
$('#palette').addEventListener('click', (e) => e.target.id === 'palette' && closePalette());
$('#cmdOpen').onclick = openPalette;

// Keyboard shortcuts.
document.addEventListener('keydown', (e) => {
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') { e.preventDefault(); openPalette(); }
  else if (e.key === 'Escape') { closePalette(); closeDrawer(); closeMenu(); }
  else if (e.key === 'F5') { e.preventDefault(); window.dispatchEvent(new Event('mt:refresh')); }
  else if (e.altKey && /^[1-9]$/.test(e.key)) { e.preventDefault(); go(MODULES[+e.key - 1].id); }
  else if (e.ctrlKey && e.shiftKey && e.key.toLowerCase() === 'l') { e.preventDefault(); $('#themeBtn').click(); }
});
$('#scrim').onclick = closeDrawer;
$('#refreshBtn').onclick = () => window.dispatchEvent(new Event('mt:refresh'));
$('#reportBtn').onclick = () => report();
$('#priv').onclick = () => askElevation();

// System report (HTML).
async function report() {
  toast('Collecting system report…', 'info', 9000);
  const [procs, perf, startup, services] = await Promise.all([api.live().catch(() => null), api.live().catch(() => null), api.startupItems().catch(() => []), api.services().catch(() => [])]);
  const html = `<!doctype html><html><head><meta charset="utf-8"><title>Muster Task Manager report</title><style>body{font:13px/1.5 'Segoe UI',system-ui,sans-serif;color:#1b2430;max-width:1000px;margin:32px auto;padding:0 24px}h1{font-size:22px;margin:0}h2{font-size:15px;margin:28px 0 8px;border-bottom:2px solid #1b4fd8;padding-bottom:4px}table{border-collapse:collapse;width:100%}th,td{text-align:left;padding:5px 8px;border-bottom:1px solid #e3e8ef;vertical-align:top}th{width:240px;color:#5b6778;font-weight:600}.ok{color:#11804f}.warn{color:#b26b00}.bad{color:#c62828}small{color:#5b6778}</style></head><body>
    <h1>Muster Task Manager — System report</h1><small>generated ${new Date().toLocaleString()}</small>
    <h2>Processes</h2><table>${(procs?.procs || []).slice(0, 25).map((p) => `<tr><th>${esc(p.name)} (${p.pid})</th><td>${pct(p.cpu, 1)} CPU �� ${bytes(p.mem)} �� ${esc(p.user || '')}</td></tr>`).join('')}</table>
    <h2>Performance</h2><table><tr><th>CPU</th><td>${pct(perf?.cpu?.total, 1)} of ${perf?.cpu?.logical || 0} logical processors</td></tr><tr><th>Memory</th><td>${bytes(perf?.mem?.used)} of ${bytes(perf?.mem?.total)} used �� ${bytes(perf?.mem?.available)} available</td></tr><tr><th>Disk read / write</th><td>${bytes(perf?.diskRead)} / ${bytes(perf?.diskWrite)}</td></tr><tr><th>Network</th><td>${bits(perf?.netRx + perf?.netTx)}</td></tr></table>
    <h2>Startup</h2><table>${startup.map((s) => `<tr><th>${esc(s.name)}</th><td>${esc(s.source)} � ${s.enabled ? 'enabled' : 'disabled'}</td></tr>`).join('')}</table>
    <h2>Services</h2><table>${services.map((s) => `<tr><th>${esc(s.name)}</th><td>${esc(s.state)} � ${esc(s.startMode)}</td></tr>`).join('')}</table>
    </body></html>`;
  await exportFile(`Muster-Task-Manager-${new Date().toISOString().slice(0, 10)}.html`, html);
}

// Boot.
(async function boot() {
  applyPrefs(); renderNav();
  if (!isTauri) $('#demoBadge').hidden = false;
  go(location.hash.slice(1) || 'processes');
  tick();
  try {
    const info = await api.info();
    const s = await api.live();
    $('#mHost').textContent = s?.hostname || info?.hostname || '—';
    $('#mOs').textContent = `${info?.os || ''} ${s ? `build ${info?.kernel || ''}` : ''}`.trim();
    $('#priv').classList.toggle('admin', info?.elevated);
    $('#privTitle').textContent = info?.elevated ? 'Administrator' : 'Standard user';
    $('#privSub').textContent = info?.elevated ? 'Elevated session — changes allowed' : 'Click to restart as administrator';
    if (info?.elevated) $('#priv').onclick = null;
  } catch (e) { console.warn(e); }
})();
