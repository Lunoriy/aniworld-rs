#!/usr/bin/env node
'use strict';

const fs = require('node:fs');
const path = require('node:path');
const { spawn } = require('node:child_process');

const name = process.platform === 'win32' ? 'aniworld.exe' : 'aniworld';
const binary = path.join(__dirname, '..', 'vendor', name);

if (!fs.existsSync(binary)) {
  console.error('aniworld: the binary is missing. Run: npm rebuild @lunoriy/aniworld-rs');
  process.exit(1);
}

const child = spawn(binary, process.argv.slice(2), { stdio: 'inherit' });

for (const signal of ['SIGINT', 'SIGTERM']) {
  process.on(signal, () => child.kill(signal));
}

child.on('exit', (code, signal) => {
  if (signal) {
    process.kill(process.pid, signal);
    return;
  }
  process.exit(code ?? 1);
});
