// Mac の連絡口（mac/src/shim.js）を、Android と共有の polyfill.js と一緒に偽物のページで動かして確かめる
import assert from 'node:assert/strict';
import fs from 'node:fs';
import vm from 'node:vm';

const root = new URL('../../', import.meta.url);
const SHIM = fs.readFileSync(new URL('mac/src/shim.js', root), 'utf8');
const POLYFILL = fs.readFileSync(new URL('app/src/main/assets/polyfill.js', root), 'utf8');

// WebKit の再生要素の音量（0〜1 の外は投げる）
const mediaElement = () => class HTMLMediaElement {
  #v = 1;
  get volume() { return this.#v; }
  set volume(v) { v = Number(v); if (!Number.isFinite(v)) throw new TypeError('bad volume'); if (v < 0 || v > 1) throw new RangeError('IndexSizeError'); this.#v = v; }
  paused = true; muted = false; events = []; duration = 30; ended = false;
  #on = {};
  addEventListener(k, f) { (this.#on[k] ||= []).push(f); }
  dispatchEvent(e) { (this.#on[e.type] || []).forEach((f) => f.call(this, e)); return true; }
  static all = [];
  constructor() { HTMLMediaElement.all.push(this); }
  pause() { this.paused = true; }
  // Spotify のドメインでは、ほかの要素が鳴っているあいだの、音ありの play() を断る。play のあとに pause を知らせ、Web Player は一時停止と受け取る。
  // もう鳴っている要素への play() は断らない（本物で確かめた）
  async play() {
    if (!this.paused) return this;
    this.paused = false; this.events.push('play');
    await new Promise((r) => setTimeout(r, 5));
    if (!this.muted && this.#v > 0 && HTMLMediaElement.all.some((e) => e !== this && !e.paused && !e.muted)) {
      this.paused = true; this.events.push('pause');
      throw Object.assign(new Error('refused'), { name: 'NotAllowedError' });
    }
    this.events.push('playing');
    return this;
  }
};

function page({ fetchImpl, settings } = {}) {
  const posted = [], fetched = [];
  const handlers = {}, positions = [], set = [];
  const nativeSession = { native: true, handlers, positions, set, metadata: null, playbackState: 'none',
    setActionHandler(a, h) { handlers[a] = h; set.push(a); },
    setPositionState(st) { if (!(st.duration >= 0) || st.position > st.duration) throw new TypeError('bad position'); positions.push({ ...st }); } };
  const calls = [], added = [];
  const navigator = {};
  Object.defineProperty(navigator, 'mediaSession', { get: () => nativeSession, configurable: true });
  const HTMLMediaElement = mediaElement();
  // 実際に鳴る音量（shim が包む前の読み方）
  const real = Object.getOwnPropertyDescriptor(HTMLMediaElement.prototype, 'volume').get;
  const window = {
    document: { createElement: (tag) => ({ tag }), documentElement: { appendChild: (e) => added.push(e) } },
    HTMLMediaElement, setTimeout, Event: class { constructor(type) { this.type = type; } }, navigator, Response, Headers, Request, console, JSON, Promise, URL,
    webkit: { messageHandlers: { spotfy: { postMessage: (m) => posted.push(JSON.parse(m)) } } },
    fetch: (url, init) => { fetched.push({ url: String(url), init }); return fetchImpl ? fetchImpl(url, init) : Promise.resolve(new Response('{"ok":1}', { status: 200, headers: { 'content-type': 'application/json' } })); },
    WebSocket: class { addEventListener() {} },
    MediaMetadata: class { constructor(init) { Object.assign(this, init); } },
    __mMedia: (...a) => calls.push(a),
    __macSettings: { adblock: 'false', ...settings },
    __macDeviceName: 'テストの Mac',
  };
  window.window = window;
  vm.createContext(window);
  vm.runInContext(SHIM, window, { filename: 'shim.js' });
  const shimNative = window.__native;
  vm.runInContext(POLYFILL, window, { filename: 'polyfill.js' });
  return { window, posted, fetched, shimNative, nativeSession, calls, added, audio: () => new HTMLMediaElement(), real: (el) => real.call(el) };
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
  // コントロールセンターとメディアキーは WebKit の本物の mediaSession が受け持つ。曲の情報を渡し、操作は __mMedia へ
  async webkit_session_gets_meta() {
    const p = page();
    p.window.__native.send({ type: 'meta', title: 'T', artist: 'A', album: 'B', art: 'https://i.scdn.co/image/x', playing: true, pos: 30000, dur: 200000 });
    const s = p.nativeSession;
    assert.equal(s.metadata.title, 'T');
    assert.equal(s.metadata.artist, 'A');
    assert.equal(s.metadata.album, 'B');
    assert.equal(JSON.stringify(s.metadata.artwork), '[{"src":"https://i.scdn.co/image/x"}]');
    assert.equal(s.playbackState, 'playing');
    assert.deepEqual(s.positions.at(-1), { duration: 200, position: 30, playbackRate: 1 });
    assert.deepEqual(p.posted.at(-1).type, 'meta');
  },
  // 長さが分からないときや、位置が長さを超えたときも投げない
  async webkit_session_odd_positions() {
    const p = page();
    p.window.__native.send({ type: 'meta', title: 'T', artist: '', album: '', art: '', playing: false, pos: 5000, dur: 0 });
    p.window.__native.send({ type: 'meta', title: 'T', artist: '', album: '', art: '', playing: false, pos: 9000, dur: 8000 });
    assert.equal(p.nativeSession.playbackState, 'paused');
    assert.equal(JSON.stringify(p.nativeSession.metadata.artwork), '[]');
    assert.deepEqual(p.nativeSession.positions, [{ duration: 8, position: 8, playbackRate: 1 }]);
  },
  // WebKit は音が鳴り始めてから操作の受け口を作り、それより前に付けた手続きを数えない（数えないと ±15 秒のボタンになる）。曲の知らせのたびに付け直す
  async webkit_session_handlers_reapplied_on_meta() {
    const p = page();
    p.nativeSession.set.length = 0;
    p.window.__native.send({ type: 'meta', title: 'T', artist: '', album: '', art: '', playing: true, pos: 0, dur: 1000 });
    assert.deepEqual([...p.nativeSession.set].sort(), ['nexttrack', 'pause', 'play', 'previoustrack', 'seekto']);
  },
  async setting_updates_live() {
    const p = page();
    const before = p.posted.length;
    p.shimNative.applySetting('adblock', 'true');
    assert.equal(p.shimNative.getSetting('adblock', 'x'), 'true');
    p.shimNative.applySetting('crossfade', '5');
    assert.equal(p.shimNative.getSetting('crossfade', '0'), '5');
    assert.equal(p.posted.length, before, 'アプリへは送り返さない');
  },
  async settings_reapplied_after_reload() {
    const p = page();
    const before = p.posted.length;
    p.shimNative.applySettings({ adblock: 'false', crossfade: '9' });
    assert.equal(p.shimNative.getSetting('adblock', 'true'), 'false');
    assert.equal(p.shimNative.getSetting('crossfade', '0'), '9');
    assert.equal(p.posted.length, before, 'アプリへは送り返さない');
  },
  // 音量バー：実際の音量だけを変え、橋と Web Player には自分が入れた値が見える（クロスフェード・広告のミュートとぶつからない）
  async volume_scales_every_element() {
    const p = page({ settings: { volume: '0.5' } });
    const a = p.audio(), b = p.audio();
    a.volume = 0.8;
    assert.equal(a.volume, 0.8);
    assert.equal(p.real(a), 0.8 * 0.125);
    await b.play();
    assert.equal(b.volume, 1);
    assert.equal(p.real(b), 0.125, '音量を入れずに鳴らした要素にも効く');
    p.shimNative.applySetting('volume', '1');
    assert.equal(p.real(a), 0.8);
    assert.equal(p.real(b), 1);
    p.shimNative.applySettings({ volume: '0' });
    // 0 ちょうどにすると WebKit が音を出す要素として止めるので、聞こえない大きさを残す
    const silent = (el) => p.real(el) > 0 && p.real(el) <= 0.00001;
    assert.ok(silent(a));
    assert.equal(a.volume, 0.8);
    a.volume = 0.3;
    assert.ok(silent(a), 'フェードの途中でも消えたまま');
    a.volume = 0;
    assert.equal(p.real(a), 0, 'ページが入れた 0 はそのまま');
  },
  // クロスフェードで次の曲が鳴っているところへ広告が来ると、広告の play() が断られ、全体が一時停止になっていた
  async ad_starts_while_next_song_plays() {
    const p = page({ settings: { volume: '0.5' } });
    const next = p.audio(), ad = p.audio();
    await next.play();
    const started = ad.play();
    // 鳴り始める前に、橋が広告の音量を入れる
    ad.muted = false; ad.volume = 0.001;
    assert.equal(ad.volume, 0.001);
    assert.equal(p.real(ad), 0, '始まるまでは音量 0 のまま');
    await started;
    assert.deepEqual(ad.events, ['play', 'playing'], '一時停止を知らせない');
    assert.equal(p.real(ad), 0.001 * 0.125, '始まったら、ページが入れた音量に戻す');
    assert.equal(p.real(next), 0.125, '次の曲の音量は変えない');
    assert.equal(next.paused, false);
  },
  // 鳴っている要素に play() が重なっても、音を途切れさせない
  async play_again_while_playing() {
    const p = page();
    const a = p.audio(), b = p.audio();
    await a.play(); await b.play();
    const again = b.play();
    assert.equal(p.real(b), 1);
    await again.catch(() => {});
    // 音量 0 で始めている途中に重なったら、始まってから戻す
    b.pause();
    const first = b.play(), second = b.play();
    assert.equal(p.real(b), 0);
    await Promise.all([first, second]);
    assert.equal(p.real(b), 1);
  },
  // つなぎ目の位置合わせは、1 台目を聞こえないほど小さい音（0.001）で鳴らす。0 に押さえ込むと、位置が合わず時間切れになる
  async handoff_volume_is_not_zero() {
    const p = page();
    const e2 = p.audio(), main = p.audio();
    await e2.play();
    main.volume = 0; main.muted = true; // クロスフェードで下げ切ったあと
    await main.play();
    main.volume = 0.001; main.muted = false;
    assert.equal(p.real(main), 0.001);
  },
  // 広告（直接読む音声ファイル）は、次の曲と重なっているあいだ実際の音量を 0 のままにする。鳴らし始めたあとで戻すと、広告が壊れて再生が止まることがある
  async ad_over_a_song_stays_at_zero() {
    const p = page();
    const e2 = p.audio(), main = p.audio();
    e2.src = 'blob:b'; await e2.play();
    main.src = 'https://ads.example/a.mp3'; main.volume = 0.001;
    await main.play(); main.volume = 0.001;
    assert.equal(p.real(main), 0);
    assert.equal(main.volume, 0.001, 'ページには入れた値を見せる');
    main.src = 'blob:c'; main.volume = 0.5;
    assert.equal(p.real(main), 0.5, '曲に替わったら戻す');
    main.src = 'https://ads.example/b.mp3'; e2.pause(); main.volume = 0.001;
    assert.equal(p.real(main), 0.001, '重なっていない広告は今までどおり');
  },
  // 次の曲と重なった広告が、鳴り始めた直後に長さ 0 で「終わる」ことがある。Web Player がその ended を取りこぼすと、広告のまま固まる
  async broken_ad_end_is_told_again() {
    const p = page();
    const a = p.audio(); let told = 0;
    a.addEventListener('ended', () => { told++; if (told === 2) { a.ended = false; a.duration = NaN; } });
    await a.play();
    a.paused = true; a.ended = true; a.duration = 0;
    a.dispatchEvent({ type: 'ended' });
    await new Promise((r) => setTimeout(r, 1300));
    assert.equal(told, 2, 'もう一度知らせ、先へ進んだらやめる');
  },
  async normal_end_is_told_once() {
    const p = page();
    const a = p.audio(); let told = 0;
    a.addEventListener('ended', () => { told++; });
    await a.play();
    a.paused = true; a.ended = true;
    a.dispatchEvent({ type: 'ended' });
    await new Promise((r) => setTimeout(r, 700));
    assert.equal(told, 1);
  },
  // 1 つだけで鳴らすときは、今までどおり初めから音を出す
  async lone_play_is_not_quiet() {
    const p = page();
    const a = p.audio(), old = p.audio();
    await old.play(); old.pause();
    const started = a.play();
    assert.equal(p.real(a), 1);
    await started;
  },
  async volume_odd_values() {
    for (const v of [undefined, 'x', '', '7']) {
      const p = page({ settings: v === undefined ? {} : { volume: v } });
      const a = p.audio();
      await a.play();
      assert.equal(p.real(a), 1, String(v));
      assert.throws(() => { a.volume = 1.5; }, { name: 'RangeError' });
      assert.equal(a.volume, 1);
    }
  },
  // 見えないページを描かせない（描くと、その分のメモリをアプリが持つ）
  async page_is_not_painted() {
    const [style] = page().added;
    assert.equal(style?.tag, 'style');
    // アプリが隠しているあいだだけ（ログインしていないときに出すページまで消さない）
    assert.match(style.textContent, /^html\[data-mb-hidden\] body\s*\{\s*display:\s*none/);
  },
  async webkit_session_actions() {
    const p = page();
    const h = p.nativeSession.handlers;
    h.play(); h.pause(); h.nexttrack(); h.previoustrack(); h.seekto({ seekTime: 12.5 });
    assert.deepEqual(p.calls, [['play'], ['pause'], ['next'], ['prev'], ['seek', 12500]]);
  },
};

let failed = 0;
for (const [name, t] of Object.entries(tests)) {
  try { await t(); console.log('ok', name); } catch (e) { failed++; console.log('NG', name, '-', e.message); }
}
if (failed) { console.log(`${failed} 件失敗`); process.exit(1); }
console.log('全部通った');
