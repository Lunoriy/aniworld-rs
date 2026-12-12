'use strict';

// Download the release archive and put the binary in vendor/.
// Set ANIWORLD_BINARY_URL to install from another place.
// Set ANIWORLD_SKIP_DOWNLOAD=1 to skip the download.

const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const crypto = require('node:crypto');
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

async function fetchBytes(link, required) {
  const response = await fetch(link, {
    redirect: 'follow',
    signal: AbortSignal.timeout(60000),
    headers: { 'user-agent': 'aniworld-rs-npm' },
  });
  if (!response.ok) {
    if (response.status === 404 && !required) return null;
    throw new Error(`${response.status} ${response.statusText} for ${link}`);
  }
  return Buffer.from(await response.arrayBuffer());
}

const sha256 = (bytes) => crypto.createHash('sha256').update(bytes).digest('hex');

async function download() {
  const archive = await fetchBytes(url, true);
  const sidecar = await fetchBytes(`${url}.sha256`, false).catch(() => null);
  if (!sidecar) {
    console.warn('aniworld: no .sha256 next to the archive, the file is not checked');
  } else if (sidecar.toString('utf8').trim().split(/\s+/)[0].toLowerCase() !== sha256(archive)) {
    throw new Error(`checksum mismatch for ${url}`);
  }

  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'aniworld-'));
  const file = path.join(dir, asset);
  fs.writeFileSync(file, archive);
  fs.rmSync(vendor, { recursive: true, force: true });
  fs.mkdirSync(vendor, { recursive: true });
  // The archive holds <name>/aniworld; the name changes with the version.
  execFileSync('tar', ['-xzf', file, '-C', vendor, '--strip-components=1', '--wildcards', '*/aniworld']);
  fs.rmSync(dir, { recursive: true, force: true });
  fs.chmodSync(target, 0o755);
  execFileSync(target, ['--version'], { stdio: 'ignore' });
  console.log('aniworld: installed ' + target);
}

download().catch((error) => {
  console.error('aniworld: download failed: ' + error.message);
  console.error('aniworld: install from source or set ANIWORLD_BINARY_URL');
  process.exit(1);
});
