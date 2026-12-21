// Mac の連絡口（mac/src/shim.js）を、Android と共有の polyfill.js と一緒に偽物のページで動かして確かめる
import assert from 'node:assert/strict';
import fs from 'node:fs';
import vm from 'node:vm';

const root = new URL('../../', import.meta.url);
const SHIM = fs.readFileSync(new URL('mac/src/shim.js', root), 'utf8');
const POLYFILL = fs.readFileSync(new URL('app/src/main/assets/polyfill.js', root), 'utf8');

function page({ fetchImpl } = {}) {
  const posted = [], fetched = [];
  const nativeSession = { native: true };
  const navigator = {};
  Object.defineProperty(navigator, 'mediaSession', { get: () => nativeSession, configurable: true });
  const window = {
    navigator, Response, Headers, Request, console, JSON, Promise, URL,
    webkit: { messageHandlers: { spotfy: { postMessage: (m) => posted.push(JSON.parse(m)) } } },
    fetch: (url, init) => { fetched.push({ url: String(url), init }); return fetchImpl ? fetchImpl(url, init) : Promise.resolve(new Response('{"ok":1}', { status: 200, headers: { 'content-type': 'application/json' } })); },
    WebSocket: class { addEventListener() {} },
    __macSettings: { adblock: 'false' },
    __macDeviceName: 'テストの Mac',
  };
  window.window = window;
  vm.createContext(window);
  vm.runInContext(SHIM, window, { filename: 'shim.js' });
  const shimNative = window.__native;
  vm.runInContext(POLYFILL, window, { filename: 'polyfill.js' });
  return { window, posted, fetched, shimNative, nativeSession };
}

const URL_DEV = 'https://gew4-spclient.spotify.com/connect-state/v1/devices/hobs_abc';
const tests = {
  async relay_roundtrip() {
    const p = page();
    const r = await p.window.fetch(URL_DEV, { method: 'PUT', body: '{}', headers: { authorization: 'Bearer t' } });
    assert.equal(r.status, 200);
    assert.equal(await r.text(), '{"ok":1}');
    assert.equal(p.fetched.length, 1);
    assert.equal(p.fetched[0].init.credentials, 'omit');
    assert.equal(p.fetched[0].init.method, 'PUT');
  },
  async relay_failure() {
    const p = page({ fetchImpl: () => Promise.reject(new Error('net')) });
    await assert.rejects(p.window.fetch(URL_DEV, { method: 'PUT', body: '{}' }), { name: 'TypeError', message: 'Failed to fetch' });
  },
  async device_name() {
    const p = page();
    await p.window.fetch(URL_DEV, { method: 'PUT', body: '{"device":{"name":"Web Player (Safari)"}}' });
    assert.match(p.fetched[0].init.body, /"name":"テストの Mac"/);
  },
  async polyfill_keeps_mac_native() {
    const p = page();
    assert.equal(p.window.__native, p.shimNative);
    p.window.__native.send({ type: 'x', v: 1 });
    assert.deepEqual(p.posted.at(-1), { type: 'x', v: 1 });
  },
  async settings() {
    const p = page();
    assert.equal(p.window.__native.getSetting('adblock', 'true'), 'false');
    assert.equal(p.window.__native.getSetting('gapless', 'true'), 'true');
    assert.equal(p.window.__native.getSetting('deviceName', ''), 'テストの Mac');
    p.window.__native.setSetting('crossfade', '6');
    assert.equal(p.window.__native.getSetting('crossfade', '0'), '6');
    assert.deepEqual(p.posted.at(-1), { type: 'setting', name: 'crossfade', value: '6' });
    p.window.__native.setPlaying(true);
    assert.deepEqual(p.posted.at(-1), { type: 'playing', value: true });
  },
  // ページを読み直すたびに知らせる（待っている呼び出しを、アプリが失敗で返せるように）
  async page_hello() {
    const p = page();
    assert.deepEqual(p.posted[0], { type: 'page' });
  },
  // Android と同じく、再生の操作は polyfill の偽の mediaSession を通す（WebKit のものは使わない）
  async media_session_is_polyfilled() {
    const p = page();
    assert.notEqual(p.window.navigator.mediaSession, p.nativeSession);
    assert.equal(typeof p.window.__mediaAction, 'function');
  },
};

let failed = 0;
for (const [name, t] of Object.entries(tests)) {
  try { await t(); console.log('ok', name); } catch (e) { failed++; console.log('NG', name, '-', e.message); }
}
if (failed) { console.log(`${failed} 件失敗`); process.exit(1); }
console.log('全部通った');
