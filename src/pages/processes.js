import { api } from '../api.js';
import { esc, icon, toast, dialog, stat, panel, table, bytes, rate, bits, pct, num, duration, tag, empty, skeleton } from '../ui.js';
import { live, go } from '../main.js';

export function endTask(p, tree) {
  return (async () => {
    const ok = await dialog({
      title: `End ${tree ? 'process tree' : 'process'}?`,
      danger: true,
      confirm: 'End task',
      impact: `<p>${esc(`${p.name} (${p.pid})`)} will be terminated immediately.${tree ? ' The whole child tree will be closed.' : ''} Open handles are closed forcibly when the tree option is on.</p>`,
      body: `<p class="muted">${esc(p.cmd || p.exe || '')}</p>`,
    });
    if (!ok) return;
    const r = await api.endProcess(p.pid, p.startTime || 0, tree, false);
    if (r?.ok) toast(r.message || 'Process ended', 'good', 6000);
    else toast((r && r.message) || 'Failed to end process', 'bad', 8000);
  })();
}

export function setPriority(p) {
  return (async () => {
    const ok = await dialog({
      title: `Set priority — ${p.name}`,
      form: true,
      confirm: 'Set priority',
      impact: '<p>The process CPU priority class will be changed. This requires an elevated session on Windows.</p>',
      body: `<label class="field">Priority level
        <select name="level" class="ctl">
          <option value="idle">Idle</option>
          <option value="belowNormal">Below normal</option>
          <option value="normal">Normal</option>
          <option value="aboveNormal">Above normal</option>
          <option value="high">High</option>
        </select>
      </label>`,
    });
    if (!ok) return;
    const r = await api.setPriority(p.pid, ok.level || 'normal');
    if (r?.ok) toast(r.message || 'Priority set', 'good', 6000);
    else toast((r && r.message) || 'Failed to set priority', 'bad', 8000);
  })();
}

const topProcs = (s) => (s?.procs || []).slice().sort((a, b) => (b.cpu || 0) - (a.cpu || 0));

export async function processes(root, params = {}) {
  root.innerHTML = `
    <div class="hero" id="prHero">${skeleton(2)}</div>
    <div class="grid g4" id="prStats"></div>
    <div id="prProcs"></div>`;

  const hero = root.querySelector('#prHero');
  const stats = root.querySelector('#prStats');
  const host = root.querySelector('#prProcs');
  const tblHost = document.createElement('div');
  host.innerHTML = panel('Processes', '<div id="procTbl"></div>', { sub: 'Sorted by CPU — click a row for details' });
  const procTbl = table(tblHost.querySelector('#procTbl'), {
    dense: true, pageSize: 14, exportName: 'processes', sort: null, dir: 1,
    columns: [
      { key: 'name', label: 'Process', render: (p) => `<span class="pname"><i class="pico">${esc((p.name || '?')[0].toUpperCase())}</i><b>${esc(p.name)}</b></span>` },
      { key: 'pid', label: 'PID', align: 'r', mono: true },
      { key: 'cpu', label: 'CPU', align: 'r', render: (p) => `<span class="cell-bar"><i style="width:${Math.min(100, (p.cpu || 0) * 4)}%"></i>${pct(p.cpu, 1)}</span>` },
      { key: 'mem', label: 'Memory', align: 'r', render: (p) => bytes(p.mem) },
      { key: 'virt', label: 'Virt', align: 'r', render: (p) => bytes(p.virt) },
      { key: 'readBps', label: 'Disk read', align: 'r', render: (p) => rate(p.readBps) },
      { key: 'writeBps', label: 'Disk write', align: 'r', render: (p) => rate(p.writeBps) },
      { key: 'user', label: 'User' },
      { key: 'status', label: 'Status' },
    ],
    rowActions: (p) => [
      { label: 'End task', icon: 'stop', run: () => endTask(p, false) },
      { label: 'End process tree', icon: 'trash', run: () => endTask(p, true) },
      { label: 'Set priority…', icon: 'edit', run: () => setPriority(p) },
      { label: 'Open executable', icon: 'folder', run: () => api.openLocation(p.exe || p.name) },
    ],
  });

  let painted = false;
  const card = (p) => `
    <article class="mcard"><header><span>${esc(p.name)}</span></header><div class="mc-body">
      <div><b class="mc-val">${pct(p.cpu, 1)}</b><small>CPU — of machine</small></div>
      <div><b class="mc-val">${bytes(p.mem)}</b><small>memory</small></div>
    </div><footer><span class="tag info">${esc(p.user || 'SYSTEM')}</span></footer></article>`;
  const paint = (s) => {
    if (!s) return;
    const list = topProcs(s);
    if (!painted) {
      hero.innerHTML = `
        <div class="hero-id">
          <div class="hero-pc">${icon('pc')}</div>
          <div><small>Task Manager</small><h2>${esc(s.hostname || 'this computer')}</h2>
            <div class="hero-tags">${tag('Windows 11 Pro', 'info')}${tag('Build 26100', 'muted')}${tag('64-bit', 'muted')}</div></div>
        </div>
        <div class="hero-stats">
          ${stat('Processes', num(list.length), 'with CPU sampling')}
          ${stat('Processor', `${pct(s.cpu?.total, 1)}`, `${s.cpu?.logical || 0} logical processors`)}
          ${stat('Memory', `${bytes(s.mem?.used)}`, `of ${bytes(s.mem?.total)}`)}
          ${stat('Uptime', duration(s.uptime), 'since boot')}
        </div>`;
      painted = true;
    }
    stats.innerHTML = list.slice(0, 4).map(card).join('') || `<div class="empty"><div class="empty-ico">?</div><b>No processes</b><small>Sampling…</small></div>`;
    procTbl.set(list);
  };
  if (live.last) paint(live.last);
  const off = live.on(paint);

  return off;
}
