'use strict';

// Download the release archive for this platform and put the binary in vendor/.
// Set ANIWORLD_BINARY_URL to install from another place.
// Set ANIWORLD_SKIP_DOWNLOAD=1 to skip the download.

const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const crypto = require('node:crypto');
const { execFileSync } = require('node:child_process');

const { version } = require('./package.json');

const targets = {
  linux: {
    asset: (v) => `aniworld-rs-${v}-linux-x86_64.tar.gz`,
    binary: 'aniworld',
  },
  win32: {
    asset: (v) => `aniworld-rs-${v}-windows-x86_64.zip`,
    binary: 'aniworld.exe',
  },
};

const target = targets[process.platform];
if (!target) {
  console.error(`aniworld: no prebuilt binary for ${process.platform} ${process.arch}`);
  console.error('aniworld: build it from source or set ANIWORLD_BINARY_URL');
  process.exit(1);
}

const vendor = path.join(__dirname, 'vendor');
const binary = path.join(vendor, target.binary);
const asset = target.asset(version);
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

function quotePowerShell(value) {
  return `'${value.replace(/'/g, "''")}'`;
}

function extract(archive, dir) {
  if (process.platform === 'win32') {
    // Expand-Archive is part of Windows PowerShell, so nothing else is needed.
    execFileSync('powershell.exe', [
      '-NoProfile',
      '-NonInteractive',
      '-Command',
      `Expand-Archive -LiteralPath ${quotePowerShell(archive)} -DestinationPath ${quotePowerShell(dir)} -Force`,
    ], { stdio: 'inherit' });
    // The zip holds <name>/aniworld.exe.
    const inner = fs.readdirSync(dir)
      .map((name) => path.join(dir, name))
      .find((entry) => fs.statSync(entry).isDirectory());
    if (!inner) throw new Error(`unexpected archive layout in ${asset}`);
    fs.copyFileSync(path.join(inner, target.binary), path.join(dir, target.binary));
    fs.rmSync(inner, { recursive: true, force: true });
    return;
  }
  // The tarball holds <name>/aniworld; the name changes with the version.
  execFileSync('tar', ['-xzf', archive, '-C', dir, '--strip-components=1', '--wildcards', `*/${target.binary}`]);
}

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
  extract(file, vendor);
  fs.rmSync(dir, { recursive: true, force: true });
  if (process.platform !== 'win32') fs.chmodSync(binary, 0o755);
  execFileSync(binary, ['--version'], { stdio: 'ignore' });
  console.log('aniworld: installed ' + binary);
}

download().catch((error) => {
  console.error('aniworld: download failed: ' + error.message);
  console.error('aniworld: install from source or set ANIWORLD_BINARY_URL');
  process.exit(1);
});
