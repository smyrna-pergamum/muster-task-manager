// Backend bridge. Inside the desktop app every call goes to Rust via Tauri IPC.
// In a plain browser (npm run dev) a clearly labelled demo dataset is used instead.
import { demo } from './demo.js';
import { dialog, toast, esc } from './ui.js';

export const isTauri = typeof window !== 'undefined' && !!window.__TAURI_INTERNALS__;
let _invoke;
async function invoke(cmd, args) {
  if (!_invoke) _invoke = (await import('@tauri-apps/api/core')).invoke;
  return _invoke(cmd, args);
}
const call = (cmd, args = {}) => (isTauri ? invoke(cmd, args) : demo.call(cmd, args));

export const api = {
  info: () => call('app_info'),
  live: () => call('snapshot'),
  snapshot: () => call('snapshot'),
  setInterval: (ms) => call('set_interval', { ms }),
  processDetail: (pid) => call('process_detail', { pid }),
  endProcess: (pid, startTime, tree, force) => call('end_process', { pid, startTime, tree, force }),
  setPriority: (pid, level) => call('set_priority', { pid, level }),
  startupItems: () => call('startup_items'),
  users: () => call('users'),
  services: () => call('services'),
  serviceControl: (name, action) => call('service_control', { name, action }),
  openLocation: (path) => call('open_location', { path }),
  saveFile: (name, content) => call('save_file', { name, content }),
  relaunchElevated: () => call('relaunch_elevated'),
};

export async function askElevation() {
  const ok = await dialog({
    title: 'Administrator rights required',
    body: '<p>This operation changes system-wide process or service state. Muster Task Manager is currently running with standard privileges.</p><p>Restart the app as administrator? Windows will show a UAC consent prompt — nothing is elevated silently.</p>',
    confirm: 'Restart as administrator',
  });
  if (!ok) return;
  try { await api.relaunchElevated(); } catch (e) { toast(String(e), 'warn'); }
}

export async function exportFile(name, content) {
  if (isTauri) {
    const p = await api.saveFile(name, content);
    toast(`Saved to ${p}`, 'good', 6000);
  } else {
    const a = document.createElement('a');
    a.href = URL.createObjectURL(new Blob([content], { type: 'text/plain' }));
    a.download = name; a.click(); URL.revokeObjectURL(a.href);
  }
}
window.addEventListener('pb:export', (e) => exportFile(e.detail.name, e.detail.content));
