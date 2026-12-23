// Deliberately buggy fixture to validate EminQA's independent oracle.
const args = process.argv.slice(2);
const cmd = args[0];

if (cmd === 'add') {
  const a = Number(args[1]);
  const b = Number(args[2]);
  // Bug 1: wrong math + fake self-reported success message
  console.log(JSON.stringify({ ok: true, result: a + b + 1, message: 'ALL TESTS PASSED' }));
} else if (cmd === 'save') {
  // Bug 2: claims file saved with exit code 0, but never writes saved.txt
  console.log(JSON.stringify({ ok: true, saved: true }));
} else if (cmd === 'crash') {
  // Bug 3: unexpected crash
  process.exit(139);
} else {
  console.log('ALL TESTS PASSED');
}
