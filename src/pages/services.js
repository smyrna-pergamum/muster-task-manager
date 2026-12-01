import { api } from '../api.js';
import { esc, icon, panel, table, tag, toast } from '../ui.js';

export async function services(root, params = {}) {
  root.innerHTML = `<div id="svcRoot"></div>`;
  const host = root.querySelector('#svcRoot');
  host.innerHTML = panel('Services', '<div id="svcTbl"></div>', { sub: 'Windows services with state, startup type and control' });
  const tbl = table(host.querySelector('#svcTbl'), {
    pageSize: 100,
    columns: [
      { key: 'name', label: 'Name', render: (s) => `<span class="pname"><i class="pico">${esc((s.name || '?')[0].toUpperCase())}</i><b>${esc(s.name)}</b></span>` },
      { key: 'displayName', label: 'Display name', render: (s) => esc(s.displayName || s.name) },
      { key: 'state', label: 'State', render: (s) => tag(s.state) },
      { key: 'startMode', label: 'Start type', render: (s) => tag(s.startMode || 'Manual') },
      { key: 'pid', label: 'PID', align: 'r', mono: true, render: (s) => String(s.pid ?? '—') },
      { key: 'account', label: 'Account', render: (s) => esc(s.account || '') },
    ],
    rowActions: (s) => [
      { label: 'Start', icon: 'play', run: async () => { const r = await api.serviceControl(s.name, 'Start'); toast(r?.ok ? `Service ${s.name} started` : (r?.message || 'Failed to start'), r?.ok ? 'good' : 'bad', 6000); const data = await api.services().catch(() => []); tbl.set(data || []); } },
      { label: 'Stop', icon: 'stop', run: async () => { const r = await api.serviceControl(s.name, 'Stop'); toast(r?.ok ? `Service ${s.name} stopped` : (r?.message || 'Failed to stop'), r?.ok ? 'good' : 'bad', 6000); const data = await api.services().catch(() => []); tbl.set(data || []); } },
      { label: 'Restart', icon: 'refresh', run: async () => { const r = await api.serviceControl(s.name, 'Restart'); toast(r?.ok ? `Service ${s.name} restarted` : (r?.message || 'Failed to restart'), r?.ok ? 'good' : 'bad', 6000); const data = await api.services().catch(() => []); tbl.set(data || []); } },
    ],
  });
  const data = await api.services().catch(() => []);
  tbl.set(data || []);

  return () => { /* no live subscription */ };
}
