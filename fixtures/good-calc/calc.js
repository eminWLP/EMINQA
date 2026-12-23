const fs = require('fs');
const args = process.argv.slice(2);
const cmd = args[0];

if (cmd === 'add') {
  const a = Number(args[1]);
  const b = Number(args[2]);
  if (Number.isNaN(a) || Number.isNaN(b)) {
    console.error('invalid number');
    process.exit(2);
  }
  console.log(JSON.stringify({ ok: true, result: a + b }));
} else if (cmd === 'save') {
  const value = args[1] || '';
  fs.writeFileSync('saved.txt', value, 'utf8');
  console.log(JSON.stringify({ ok: true, saved: true }));
} else if (cmd === 'check') {
  console.log(JSON.stringify({ ok: true, status: 'healthy' }));
} else {
  console.error('unknown command');
  process.exit(1);
}
