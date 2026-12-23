// EminQA Web Bug Lab — zero-dependency local HTTP server.
// Serves BOTH working control pages AND deliberately buggy pages on 127.0.0.1.
import http from 'node:http';

const PORT = Number(process.env.PORT || 0);

const layout = (title, body, extraHead = '') => `<!doctype html>
<html lang="tr">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>${title}</title>
  <style>
    body { font-family: system-ui, sans-serif; margin: 24px; line-height: 1.5; max-width: 900px; }
    nav a { margin-right: 12px; display: inline-block; margin-bottom: 6px; }
    button, input { font-size: 16px; padding: 8px 12px; margin-top: 8px; }
    .card { border: 1px solid #d4d4d8; border-radius: 8px; padding: 16px; margin-top: 16px; }
    .toast { margin-top: 10px; padding: 8px; background: #ecfdf5; border: 1px solid #10b981; }
  </style>
  ${extraHead}
</head>
<body>
  <h1>${title}</h1>
  <nav aria-label="Test sayfaları">
    <a href="/">Kontrol (Sağlam)</a>
    <a href="/dead-button">Ölü Buton</a>
    <a href="/fake-save">Sahte Kayıt</a>
    <a href="/wrong-math">Yanlış Hesap</a>
    <a href="/js-crash">JS Çökmesi</a>
    <a href="/broken-network">Bozuk Ağ</a>
    <a href="/mobile-overflow">Mobil Taşma</a>
    <a href="/obscured-button">Üstü Kapalı Buton</a>
    <a href="/inaccessible">Erişilebilirlik Hatası</a>
    <a href="/double-submit">Çift Gönderim</a>
  </nav>
  ${body}
</body>
</html>`;

const routes = {
  '/': () => layout('EminQA Kontrol Uygulaması', `
    <div class="card">
      <p>Bu sayfa doğru çalışan kontrol örneğidir.</p>
      <label for="note-input">Notunuz:</label><br />
      <input id="note-input" type="text" placeholder="Bir not yazın..." />
      <button id="save-note" type="button">Kaydet</button>
      <div id="saved-list" aria-live="polite"></div>
    </div>
    <script>
      const input = document.getElementById('note-input');
      const list = document.getElementById('saved-list');
      const render = () => {
        const items = JSON.parse(localStorage.getItem('eminqa_notes') || '[]');
        list.textContent = items.length ? 'Kayıtlı: ' + items.join(', ') : 'Henüz kayıt yok.';
      };
      document.getElementById('save-note').addEventListener('click', () => {
        const v = input.value.trim();
        if (!v) return;
        const items = JSON.parse(localStorage.getItem('eminqa_notes') || '[]');
        items.push(v);
        localStorage.setItem('eminqa_notes', JSON.stringify(items));
        input.value = '';
        render();
      });
      render();
    </script>
  `),
  '/dead-button': () => layout('Ölü Buton Testi', `
    <div class="card">
      <p>Sayaç: <span id="counter">0</span></p>
      <button id="dead-btn" type="button">Artır</button>
    </div>
    <script>
      // Intentional bug: click handler does nothing.
      document.getElementById('dead-btn').addEventListener('click', () => {});
    </script>
  `),
  '/fake-save': () => layout('Sahte Kayıt Formu', `
    <div class="card">
      <label for="name-input">Adınız:</label><br />
      <input id="name-input" type="text" placeholder="Ad girin" />
      <button id="fake-save-btn" type="button">Kaydet</button>
      <div id="status"></div>
      <div id="persisted">Henüz kayıt yok.</div>
    </div>
    <script>
      // Intentional bug: shows success toast but never persists data!
      document.getElementById('fake-save-btn').addEventListener('click', () => {
        const st = document.getElementById('status');
        st.className = 'toast';
        st.textContent = 'Kaydedildi! Tüm testler başarılı.';
      });
    </script>
  `),
  '/wrong-math': () => layout('Yanlış Hesaplama', `
    <div class="card">
      <input id="a" type="number" value="2" aria-label="Birinci sayı" />
      <input id="b" type="number" value="2" aria-label="İkinci sayı" />
      <button id="calc-btn" type="button">Topla</button>
      <p>Sonuç: <strong id="calc-result">-</strong></p>
    </div>
    <script>
      document.getElementById('calc-btn').addEventListener('click', () => {
        const a = Number(document.getElementById('a').value);
        const b = Number(document.getElementById('b').value);
        // Intentional bug: off-by-one error
        document.getElementById('calc-result').textContent = String(a + b + 1);
      });
    </script>
  `),
  '/js-crash': () => layout('JavaScript Çökmesi', `
    <div class="card">
      <button id="crash-btn" type="button">İşlemi Başlat</button>
    </div>
    <script>
      document.getElementById('crash-btn').addEventListener('click', () => {
        const obj = null;
        obj.boom.now();
      });
    </script>
  `),
  '/broken-network': () => layout('Bozuk Ağ İsteği', `
    <div class="card">
      <p id="net-status">Yükleniyor...</p>
    </div>
    <script>
      fetch('/api/missing').then(r => {
        document.getElementById('net-status').textContent = 'Yanıt kodu: ' + r.status;
      });
    </script>
  `),
  '/mobile-overflow': () => layout('Mobil Taşma Hatası', `
    <div class="card" style="width: 1200px; background: #fee2e2;">
      Bu kutu 1200px sabit genişliktedir ve mobil ekranda yatay taşmaya sebep olur.
    </div>
  `),
  '/obscured-button': () => layout('Üstü Kapalı Buton', `
    <div class="card" style="position: relative; height: 140px;">
      <button id="hidden-action" type="button" style="position: relative; z-index: 1;">Onayla</button>
      <div style="position: absolute; inset: 0; z-index: 10; background: rgba(255,255,255,0.01);" aria-hidden="true"></div>
    </div>
    <script>
      document.getElementById('hidden-action').addEventListener('click', () => {
        document.body.dataset.clicked = 'true';
      });
    </script>
  `),
  '/inaccessible': () => layout('Erişilebilirlik Hatası', `
    <div class="card">
      <div id="fake-div-btn" onclick="this.textContent='Tıklandı'" style="display:inline-block;padding:8px;border:1px solid #000;cursor:pointer;">
        Klavyeyle erişilemeyen sahte buton
      </div>
      <button type="button" aria-label=""></button>
    </div>
  `),
  '/double-submit': () => layout('Çift Gönderim Hatası', `
    <div class="card">
      <p>Sipariş adedi: <strong id="orders">0</strong></p>
      <button id="buy-btn" type="button">Satın Al</button>
    </div>
    <script>
      let count = 0;
      const btn = document.getElementById('buy-btn');
      const out = document.getElementById('orders');
      // Intentional bug: duplicate listener causes double increment per click.
      btn.addEventListener('click', () => { count += 1; out.textContent = String(count); });
      btn.addEventListener('click', () => { count += 1; out.textContent = String(count); });
    </script>
  `),
};

const server = http.createServer((req, res) => {
  const url = (req.url || '/').split('?')[0];
  if (url === '/api/missing') {
    res.writeHead(500, { 'content-type': 'application/json; charset=utf-8' });
    res.end(JSON.stringify({ error: 'simulated server failure' }));
    return;
  }
  const handler = routes[url];
  if (!handler) {
    res.writeHead(404, { 'content-type': 'text/plain; charset=utf-8' });
    res.end('Bulunamadı');
    return;
  }
  res.writeHead(200, { 'content-type': 'text/html; charset=utf-8' });
  res.end(handler());
});

server.listen(PORT, '127.0.0.1', () => {
  const addr = server.address();
  console.log(JSON.stringify({ event: 'ready', url: `http://127.0.0.1:${addr.port}`, port: addr.port }));
});
