// Mac のアプリとの連絡口。polyfill.js・bridge.js より先に、open.spotify.com のメインフレームにだけ入れる。
// 設定（__macSettings）と端末名（__macDeviceName）は、アプリがこの前に埋め込む
(function () {
  if (window.__native) return;
  // polyfill.js が fetch を包む前に、元の fetch を控えておく
  var fetch0 = window.fetch.bind(window);
  var settings = Object.assign({}, window.__macSettings || {});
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
  var send = function (msg) {
    if (ms && msg && msg.type === 'meta') showMeta(msg);
    window.webkit.messageHandlers.spotfy.postMessage(JSON.stringify(msg));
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
    applySetting: function (name, value) { settings[name] = value; },
    // 読み直したページは起動したときの値で始まるので、準備ができたら今の値を全部入れ直す
    applySettings: function (all) { for (var k in all) settings[k] = all[k]; },
    getSetting: function (name, fallback) {
      if (name === 'deviceName') return window.__macDeviceName || fallback;
      return name in settings ? settings[name] : fallback;
    }
  };
  // 読み直すたびにアプリへ知らせる（アプリは待っている呼び出しを失敗で返す）
  send({ type: 'page' });
})();
