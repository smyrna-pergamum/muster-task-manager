// Backend bridge. Inside the desktop app every call goes to Rust via Tauri IPC.
// In a plain browser (npm run dev) a clearly labelled demo dataset is used instead.
import { demo } from './demo.js';
import { dialog, toast } from './ui.js';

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
  if (isTauri && (await call('app_info').catch(() => ({})))?.platform !== 'windows') {
    toast('Start Muster with sudo (Linux) or from an administrator account (macOS) to manage other users’ processes and services.', 'warn', 8000);
    return;
  }
  const ok = await dialog({
    title: 'Administrator rights required',
    body: '<p>This operation changes system-wide process or service state. Muster Task Manager is currently running with standard privileges.</p><p>Restart the app as administrator? Windows will show a UAC consent prompt — nothing is elevated silently.</p>',
    confirm: 'Restart as administrator',
  });
  if (!ok) return;
  try { await api.relaunchElevated(); } catch (e) { toast(String(e), 'warn'); }
}

/**
 * Run a state-changing command and report the outcome as a toast.
 * Backend errors arrive as rejected promises (plain strings); an
 * "ELEVATION_REQUIRED:" prefix offers the administrator relaunch.
 * Returns the ActionResult, or null when the call failed.
 */
export async function runAction(fn, okText = 'Done') {
  try {
    const r = await fn();
    if (r && r.ok === false) { toast(r.message || 'The operation failed', 'bad', 8000); return r; }
    toast((r && r.message) || okText, 'good', 6000);
    return r ?? { ok: true };
  } catch (e) {
    const msg = String(e?.message ?? e);
    if (msg.startsWith('ELEVATION_REQUIRED:')) {
      toast(msg.replace('ELEVATION_REQUIRED:', '').trim() || 'Administrator rights required', 'bad', 8000);
      askElevation();
    } else {
      toast(msg, 'bad', 8000);
    }
    return null;
  }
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
