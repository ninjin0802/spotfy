// Mac のアプリとの連絡口。polyfill.js・bridge.js より先に、open.spotify.com のメインフレームにだけ入れる。
// 設定（__macSettings）と端末名（__macDeviceName）は、アプリがこの前に埋め込む
(function () {
  if (window.__native) return;
  // polyfill.js が fetch を包む前に、元の fetch を控えておく
  var fetch0 = window.fetch.bind(window);
  var settings = Object.assign({}, window.__macSettings || {});
  var send = function (msg) { window.webkit.messageHandlers.spotfy.postMessage(JSON.stringify(msg)); };
  // Android と同じく、再生の操作は polyfill.js の偽の mediaSession を通す（WebKit のものは使わない）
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
    getSetting: function (name, fallback) {
      if (name === 'deviceName') return window.__macDeviceName || fallback;
      return name in settings ? settings[name] : fallback;
    }
  };
  // 読み直すたびにアプリへ知らせる（アプリは待っている呼び出しを失敗で返す）
  send({ type: 'page' });
})();
