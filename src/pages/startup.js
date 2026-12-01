import { api } from '../api.js';
import { esc, icon, panel, table, tag, empty, skeleton } from '../ui.js';
import { live, go } from '../main.js';

export async function startup(root, params = {}) {
  root.innerHTML = `<div class="grid g2-1"><div id="stRoot"></div><div id="stList"></div></div>`;
  const rootEl = root.querySelector('#stRoot');
  const listEl = root.querySelector('#stList');

  const data = await api.startupItems().catch(() => []);
  listEl.innerHTML = panel('Startup entries', '<div id="stTbl"></div>', { sub: 'Source: Registry Run keys, Startup folders, XDG autostart, LaunchAgents / LaunchDaemons' });
  const tbl = table(listEl.querySelector('#stTbl'), {
    pageSize: 100,
    columns: [
      { key: 'name', label: 'Name', render: (r) => `<span class="pname"><i class="pico">${esc((r.name || '?')[0].toUpperCase())}</i><b>${esc(r.name)}</b></span>` },
      { key: 'command', label: 'Command / path', render: (r) => `<span class="mono">${esc(r.command || '')}</span>` },
      { key: 'source', label: 'Source', render: (r) => tag(r.source || 'Registry') },
      { key: 'scope', label: 'Scope', render: (r) => tag(r.scope || 'user') },
      { key: 'enabled', label: 'Enabled', render: (r) => (r.enabled === null || r.enabled === undefined) ? tag('Manual') : tag(r.enabled ? 'Enabled' : 'Disabled') },
    ],
  });
  tbl.set(data || []);

  return () => { /* no live subscription */ };
}
