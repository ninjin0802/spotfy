// Mac のアプリとの連絡口。polyfill.js・bridge.js より先に、open.spotify.com のメインフレームにだけ入れる。
// 設定（__macSettings）と端末名（__macDeviceName）は、アプリがこの前に埋め込む
(function () {
  if (window.__native) return;
  // アプリが WebView を隠しているあいだ（data-mb-hidden）は、ページを描かせない（描くと、その分のメモリをアプリが持つ）
  var hide = document.createElement('style');
  hide.textContent = 'html[data-mb-hidden] body { display: none !important }';
  document.documentElement.appendChild(hide);
  // polyfill.js が fetch を包む前に、元の fetch を控えておく
  var fetch0 = window.fetch.bind(window);
  var settings = Object.assign({}, window.__macSettings || {});
  // 音量バー：ページが入れた音量に、バーの分を掛けて鳴らす。ページにはページが入れた値だけを見せるので、
  // クロスフェード・つなぎ目・広告のミュート（bridge.js）はバーを知らないまま動く
  var proto = window.HTMLMediaElement && window.HTMLMediaElement.prototype;
  var vol = proto && Object.getOwnPropertyDescriptor(proto, 'volume');
  var asked = new WeakMap(), quiet = new WeakMap(), els = [], gain = 1;
  // 次の曲と重なった広告は、鳴り始めた直後に長さ 0 で「終わる」ことがある。Web Player は読み込み中だとその ended を取りこぼし、
  // 広告のまま固まる（一時停止と再生でも戻らない）。終わったまま動かなければ、もう一度知らせる
  var retell = function (el, n) {
    setTimeout(function () {
      if (!n || !el.ended || el.duration !== 0) return;
      send({ type: 'debug', event: 'media.retell', detail: 'left=' + n });
      el.dispatchEvent(new Event('ended'));
      retell(el, n - 1);
    }, 500);
  };
  var hold = function (el, v) {
    if (!asked.has(el)) {
      els.push(new WeakRef(el));
      el.addEventListener('ended', function (e) { if (e.isTrusted !== false && el.duration === 0) retell(el, 5); });
    }
    asked.set(el, v);
    vol.set.call(el, quiet.has(el) ? 0 : v * gain);
  };
  var applyVolume = function () {
    var v = parseFloat(settings.volume);
    v = isNaN(v) ? 1 : Math.min(1, Math.max(0, v));
    // 耳の感じ方に合わせて 3 乗。0 ちょうどだと WebKit が音を出す要素として止めるので、聞こえない大きさを残す
    gain = Math.max(0.00001, v * v * v);
    els = els.filter(function (r) { var el = r.deref(); if (el) hold(el, asked.get(el)); return !!el; });
  };
  if (vol) {
    Object.defineProperty(proto, 'volume', { configurable: true, enumerable: true,
      get: function () { return asked.has(this) ? asked.get(this) : vol.get.call(this); },
      // 範囲の外は元の処理に投げさせる
      set: function (v) { v = Number(v); if (v >= 0 && v <= 1) hold(this, v); else vol.set.call(this, v); } });
    // 音量を入れずに鳴らす要素にも掛ける
    var play0 = proto.play;
    // WebKit は、ほかの要素が鳴っているあいだ、音ありの play() を断って pause を知らせる（クロスフェードの途中で広告が来ると、全体が一時停止になる）。
    // そのときは音量 0 で始め、始まったら戻す
    proto.play = function () {
      var el = this;
      if (!asked.has(el)) hold(el, vol.get.call(el));
      var busy = els.some(function (r) { var o = r.deref(); return o && o !== el && !o.paused && !o.muted; });
      if (!busy || !el.paused) return play0.apply(el, arguments);
      var turn = {};
      quiet.set(el, turn);
      hold(el, asked.get(el));
      var p = play0.apply(el, arguments);
      var done = function () { if (quiet.get(el) === turn) { quiet.delete(el); hold(el, asked.get(el)); } };
      Promise.resolve(p).then(done, done);
      return p;
    };
    applyVolume();
  }
  // WebKit は鳴っているページを自分でコントロールセンターに出す（アプリからは止められない）。
  // そこで本物の mediaSession には、橋が知らせる曲の情報を入れ、操作は __mMedia（Android の通知と同じ入り口）へ渡す
  var ms = navigator.mediaSession;
  var media = function (action, pos) { if (window.__mMedia) window.__mMedia.apply(null, pos === undefined ? [action] : [action, pos]); };
  // WebKit は音が鳴り始めてから操作の受け口を作り、それより前に付けた手続きを数えない（数えないと ±15 秒のボタンになる）。曲の知らせのたびに付け直す
  var handle = function () {
    [['play', 'play'], ['pause', 'pause'], ['nexttrack', 'next'], ['previoustrack', 'prev']].forEach(function (a) {
      try { ms.setActionHandler(a[0], function () { media(a[1]); }); } catch (e) {}
    });
    try { ms.setActionHandler('seekto', function (d) { media('seek', Math.round(d.seekTime * 1000)); }); } catch (e) {}
  };
  if (ms) handle();
  var showMeta = function (m) {
    handle();
    try {
      ms.metadata = new window.MediaMetadata({ title: m.title || '', artist: m.artist || '', album: m.album || '', artwork: m.art ? [{ src: m.art }] : [] });
      ms.playbackState = m.playing ? 'playing' : 'paused';
      var dur = (m.dur || 0) / 1000;
      if (dur > 0) ms.setPositionState({ duration: dur, position: Math.min(Math.max(0, (m.pos || 0) / 1000), dur), playbackRate: 1 });
    } catch (e) {}
  };
  var trace = null;
  var send = function (msg) {
    if (ms && msg && msg.type === 'meta') showMeta(msg);
    window.webkit.messageHandlers.spotfy.postMessage(JSON.stringify(msg));
    if (trace && msg && msg.type === 'debug') trace(msg.event);
  };
  // Web Player 自身の操作は、Android と同じく polyfill.js の偽の mediaSession に受けさせる（本物と取り合わない）
  try { Object.defineProperty(navigator, 'mediaSession', { value: undefined, configurable: true }); } catch (e) {}
  window.__native = {
    // Android は WebView が付ける X-Requested-With を避けるため端末から送り直す。WKWebView は付けないので、ページの中でそのまま送る
    relay: function (id, url, method, headers, body) {
      fetch0(url, { method: method, headers: headers, body: body, credentials: 'omit' }).then(function (r) {
        return r.text().then(function (t) { window.__relayDone(id, r.status, r.headers.get('content-type'), t); });
      }).catch(function () { window.__relayDone(id, 0, null, ''); });
    },
    send: send,
    setPlaying: function (playing) { send({ type: 'playing', value: playing }); },
    setSetting: function (name, value) { settings[name] = value; send({ type: 'setting', name: name, value: value }); },
    // アプリの設定画面で変えた値を、送り返さずに受け取る
    applySetting: function (name, value) { settings[name] = value; if (vol && name === 'volume') applyVolume(); },
    // 読み直したページは起動したときの値で始まるので、準備ができたら今の値を全部入れ直す
    applySettings: function (all) { for (var k in all) settings[k] = all[k]; if (vol) applyVolume(); },
    getSetting: function (name, fallback) {
      if (name === 'deviceName') return window.__macDeviceName || fallback;
      return name in settings ? settings[name] : fallback;
    }
  };
  // 調べもの用（調べ終わったら消す）：広告の前後だけ、再生要素の動きをログに残す。URL・曲名は書かない
  if (proto) (function () {
    var ids = new WeakMap(), n = 0, ring = [], until = 0;
    var clock = function () { return new Date().toTimeString().slice(0, 8) + '.' + ('00' + Date.now() % 1000).slice(-3); };
    var f = function (x) { return isFinite(x) ? Math.round(x * 100) / 100 : '?'; };
    var note = function (el, what) {
      var end = '-'; try { if (el.buffered.length) end = f(el.buffered.end(el.buffered.length - 1)); } catch (e) {}
      var line = clock() + ' #' + ids.get(el) + ' ' + what + ' t=' + f(el.currentTime) + '/' + f(el.duration) + ' buf=' + end + ' rs=' + el.readyState + ' ns=' + el.networkState +
        ' p=' + (el.paused ? 1 : 0) + ' m=' + (el.muted ? 1 : 0) + ' v=' + f(vol.get.call(el) * 1000) + ' r=' + el.playbackRate + ' keys=' + (el.mediaKeys ? 1 : 0);
      if (Date.now() < until) return send({ type: 'debug', event: 'media', detail: line });
      ring.push(line); if (ring.length > 80) ring.shift();
    };
    // 呼んだ所は関数名だけ
    var from = function () { return String(new Error().stack || '').split('\n').slice(2, 7).map(function (l) { return l.split('@')[0].slice(0, 24) || '?'; }).join('<'); };
    var see = function (el) {
      if (ids.has(el)) return;
      ids.set(el, ++n);
      ['play', 'playing', 'pause', 'ended', 'error', 'emptied', 'loadedmetadata', 'canplay', 'waiting', 'stalled', 'suspend', 'abort', 'seeking', 'seeked', 'durationchange', 'encrypted', 'waitingforkey'].forEach(function (x) {
        el.addEventListener(x, function () { note(el, x + (x === 'error' && el.error ? '(' + el.error.code + ')' : '')); });
      });
    };
    ['play', 'pause', 'load'].forEach(function (k) {
      var was = proto[k];
      if (!was) return;
      proto[k] = function () {
        var el = this; see(el); note(el, k + '() ' + from());
        var r = was.apply(el, arguments);
        if (k === 'play') Promise.resolve(r).then(function () { note(el, 'play=ok'); }, function (e) { note(el, 'play=' + (e && e.name)); });
        return r;
      };
    });
    ['src', 'srcObject'].forEach(function (k) {
      var d = Object.getOwnPropertyDescriptor(proto, k);
      if (d && d.set) Object.defineProperty(proto, k, { configurable: true, enumerable: d.enumerable, get: d.get, set: function (v) { see(this); note(this, k + (v ? '=' : '=空') + ' ' + from()); d.set.call(this, v); } });
    });
    trace = function (event) {
      if (!/^(ad\.detected|ad\.state|seamless\.(ad|abort)|play\.resume|media\.retell|seamless\.handoff$)/.test(event)) return;
      until = Date.now() + 30000;
      ring.splice(0).forEach(function (l) { send({ type: 'debug', event: 'media.before', detail: l }); });
    };
  })();
  // 読み直すたびにアプリへ知らせる（アプリは待っている呼び出しを失敗で返す）
  send({ type: 'page' });
})();
