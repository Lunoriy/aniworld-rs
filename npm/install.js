'use strict';

// Download the release archive and put the binary in vendor/.
// Set ANIWORLD_BINARY_URL to install from another place.
// Set ANIWORLD_SKIP_DOWNLOAD=1 to skip the download.

const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const https = require('node:https');
const http = require('node:http');
const { execFileSync } = require('node:child_process');

const { version } = require('./package.json');
const vendor = path.join(__dirname, 'vendor');
const target = path.join(vendor, 'aniworld');
const asset = `aniworld-rs-${version}-linux-x86_64.tar.gz`;
const url = process.env.ANIWORLD_BINARY_URL
  || `https://github.com/Lunoriy/aniworld-rs/releases/download/v${version}/${asset}`;

if (process.env.ANIWORLD_SKIP_DOWNLOAD === '1') {
  console.log('aniworld: download skipped');
  process.exit(0);
}

if (process.platform !== 'linux' || process.arch !== 'x64') {
  console.error(`aniworld: no prebuilt binary for ${process.platform}-${process.arch}. Build from source instead.`);
  process.exit(0);
}

function get(link, redirects = 0) {
  return new Promise((resolve, reject) => {
    if (redirects > 6) { reject(new Error('too many redirects')); return; }
    const client = link.startsWith('http:') ? http : https;
    client.get(link, { headers: { 'user-agent': 'aniworld-rs-npm' } }, (response) => {
      if ([301, 302, 303, 307, 308].includes(response.statusCode)) {
        response.resume();
        resolve(get(response.headers.location, redirects + 1));
        return;
      }
      if (response.statusCode !== 200) {
        response.resume();
        reject(new Error(`${response.statusCode} for ${link}`));
        return;
      }
      resolve(response);
    }).on('error', reject);
  });
}

async function download() {
  const response = await get(url);
  const archive = path.join(os.tmpdir(), `aniworld-rs-${version}.tar.gz`);
  await new Promise((resolve, reject) => {
    const out = fs.createWriteStream(archive);
    response.pipe(out);
    out.on('finish', resolve);
    out.on('error', reject);
    response.on('error', reject);
  });

  fs.rmSync(vendor, { recursive: true, force: true });
  fs.mkdirSync(vendor, { recursive: true });
  execFileSync('tar', ['-xzf', archive, '-C', vendor, '--strip-components=1', 'aniworld-rs-' + version + '-linux-x86_64/aniworld']);
  fs.rmSync(archive, { force: true });
  fs.chmodSync(target, 0o755);
  execFileSync(target, ['--version'], { stdio: 'ignore' });
  console.log('aniworld: installed ' + target);
}

download().catch((error) => {
  console.error('aniworld: download failed: ' + error.message);
  console.error('aniworld: install from source or set ANIWORLD_BINARY_URL');
  process.exit(1);
});
