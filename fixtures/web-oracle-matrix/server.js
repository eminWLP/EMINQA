// Independent, dependency-free fixtures for web persistence oracle behavior.
import http from 'node:http';

const pages = {
  '/good': `<!doctype html><html><body>
    <h1>Account note</h1><textarea aria-label="Note"></textarea><button>Store</button>
    <output id="saved"></output><a href="/fake">日本語 form</a><a href="/side-effect">side effect form</a>
    <script>
      const input = document.querySelector('textarea');
      const output = document.querySelector('output');
      const render = () => { output.textContent = localStorage.getItem('note') || ''; };
      document.querySelector('button').onclick = () => {
        localStorage.setItem('note', input.value); input.value = ''; render();
      };
      render();
    </script></body></html>`,
  '/fake': `<!doctype html><html lang="ja"><body>
    <main><h1>メモ</h1><textarea aria-label="内容"></textarea><button>送信</button><output></output></main>
    <a href="/ambiguous">別のフォーム</a>
    <script>
      const input = document.querySelector('textarea');
      const output = document.querySelector('output');
      document.querySelector('button').onclick = () => {
        output.textContent = input.value + ' を保存しました'; input.value = '';
      };
    </script></body></html>`,
  '/ambiguous': `<!doctype html><html lang="ja"><body>
    <section><h1>フォーム</h1><textarea></textarea><button>送信</button><output></output></section>
    <a href="/good">English form</a>
    <script>
      const input = document.querySelector('textarea');
      const output = document.querySelector('output');
      document.querySelector('button').onclick = () => {
        output.textContent = '保存しました'; input.value = '';
      };
    </script></body></html>`,
  '/side-effect': `<!doctype html><html><body>
    <h1>Unrelated click metric</h1><input type="text"><button>Submit</button><a href="/good">Back</a>
    <script>document.querySelector('button').onclick=()=>localStorage.setItem('click-count',String(Number(localStorage.getItem('click-count')||'0')+1));</script>
  </body></html>`,
};

const server = http.createServer((req, res) => {
  const route = new URL(req.url || '/', 'http://127.0.0.1').pathname;
  const page = pages[route === '/' ? '/good' : route];
  res.writeHead(page ? 200 : 404, { 'content-type': 'text/html; charset=utf-8' });
  res.end(page || 'Not found');
});

server.listen(0, '127.0.0.1', () => {
  console.log(JSON.stringify({ event: 'ready', url: `http://127.0.0.1:${server.address().port}` }));
});
