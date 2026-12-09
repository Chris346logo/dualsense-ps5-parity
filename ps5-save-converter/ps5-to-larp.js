// ps5-to-larp.js  — convert a decrypted PS5 GTA VI save into a LARP (Xbox) container.
// Usage (normally via Convert-PS5Save.cmd):  node ps5-to-larp.js <PS5 save folder>
// Needs env LARP_SAVES = the saves folder that holds your SARCnnnn~... slots.
// Self-contained: LZ4 + signed-joaat checksums verified against real Xbox saves.
'use strict';
const fs = require('fs'), path = require('path');

// ---- signed-byte seeded joaat (game fn 0x4dd1900) ----
const acc = (a, seed = 0) => { let h = seed >>> 0; for (const x of a) { const s = x >= 0x80 ? x - 256 : x; h = (h + s) >>> 0; h = (h + (h << 10)) >>> 0; h = (h ^ (h >>> 6)) >>> 0; } return h; };
const fin = h => { h = Math.imul(h, 9) >>> 0; h = (h ^ (h >>> 11)) >>> 0; h = (h + (h << 15)) >>> 0; return h >>> 0; };
const sj = (a, seed = 0) => fin(acc(a, seed));

// ---- LZ4 block codec ----
function lz4Decompress(src, outSize) {
  const out = Buffer.alloc(outSize); let i = 0, o = 0;
  while (i < src.length) {
    const tok = src[i++]; let lit = tok >> 4;
    if (lit === 15) { let b; do { b = src[i++]; lit += b; } while (b === 255); }
    src.copy(out, o, i, i + lit); i += lit; o += lit;
    if (i >= src.length) break;
    const off = src[i] | (src[i + 1] << 8); i += 2;
    let ml = tok & 15; if (ml === 15) { let b; do { b = src[i++]; ml += b; } while (b === 255); }
    ml += 4; if (off === 0 || off > o) throw new Error('bad lz4 offset');
    for (let k = 0; k < ml; k++, o++) out[o] = out[o - off];
  }
  if (o !== outSize) throw new Error(`lz4 size ${o} != ${outSize}`);
  return out;
}
function lz4Compress(src) {
  const n = src.length, out = []; const HASH = 1 << 16, table = new Int32Array(HASH).fill(-1);
  const h4 = p => (Math.imul(src.readUInt32LE(p), 2654435761) >>> 16) & (HASH - 1);
  const pushLen = v => { while (v >= 255) { out.push(255); v -= 255; } out.push(v); };
  let anchor = 0, p = 0; const lastMatch = n - 12, endLit = n - 5;
  const emit = (litEnd, off, ml) => {
    const lit = litEnd - anchor;
    out.push((Math.min(lit, 15) << 4) | (ml === null ? 0 : Math.min(ml - 4, 15)));
    if (lit >= 15) pushLen(lit - 15);
    for (let k = anchor; k < litEnd; k++) out.push(src[k]);
    if (ml !== null) { out.push(off & 255, off >> 8); if (ml - 4 >= 15) pushLen(ml - 4 - 15); }
  };
  while (p < lastMatch) {
    const h = h4(p), c = table[h]; table[h] = p;
    if (c >= 0 && p - c <= 65535 && src.readUInt32LE(c) === src.readUInt32LE(p)) {
      let ml = 4; while (p + ml < endLit && src[c + ml] === src[p + ml]) ml++;
      emit(p, p - c, ml); p += ml; anchor = p;
      if (p - 2 > 0 && p - 2 < lastMatch) table[h4(p - 2)] = p - 2;
    } else p++;
  }
  emit(n, 0, null); return Buffer.from(out);
}
const headerChecksum = hdr => { const b = Buffer.from(hdr.subarray(0, 0x170)); b.fill(0, 0x160, 0x164); return sj(b, 0x4bf672ed); };

// ---- build file0 + file1 ----
function pack(templateHdr, templateFile1, body) {
  const comp = lz4Compress(body);
  if (!lz4Decompress(comp, body.length).equals(body)) throw new Error('lz4 roundtrip failed');
  const hdr = Buffer.from(templateHdr); const total = 0x170 + comp.length;
  hdr.writeUInt32LE(0, 0x10); hdr.writeUInt32LE(total, 0x18); hdr.writeUInt32LE(body.length + 0x170, 0x1c); hdr.writeUInt32LE(total, 0x168);
  hdr.writeUInt32LE(headerChecksum(hdr), 0x160);
  const f0 = Buffer.concat([hdr, comp]);
  const f1 = Buffer.from(templateFile1);
  hdr.copy(f1, 0x10, 0x20, 0x28); f1.writeUInt32LE(hdr.readUInt32LE(0x154), 0x18);
  f1.writeUInt32LE(total, 0x1c); f1.writeUInt32LE(body.length + 0x170, 0x20);
  f1.fill(0, 0x24, 0x124); hdr.copy(f1, 0x24, 0x28, 0x128);
  f1.writeUInt32LE(f0.length, 4); f1.writeUInt32LE(sj(f0), 8);
  let h = sj(f1.subarray(0x10, 0x18)); h = sj(f1.subarray(0x24, 0x124), h); h = sj(f1.subarray(0x18, 0x1c), h);
  h = sj(f1.subarray(0x1c, 0x20), h); h = sj(f1.subarray(0x20, 0x24), h); h = sj(f1.subarray(0x8, 0xc), h);
  f1.writeUInt32LE(h, 0xc);
  return { f0, f1 };
}

// ---- helpers ----
const fnv = name => { let h = 0xcbf29ce484222325n; for (const b of Buffer.from(name)) h = BigInt.asUintN(64, (h ^ BigInt(b)) * 0x100000001b3n); return h.toString(16).padStart(16, '0'); };
function findFirst(dir, test) {
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, e.name);
    if (e.isFile()) { try { if (test(p)) return p; } catch {} }
  }
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) if (e.isDirectory()) {
    const r = findFirst(path.join(dir, e.name), test); if (r) return r;
  }
  return null;
}
const isJSAV = p => { const fd = fs.openSync(p, 'r'); const b = Buffer.alloc(4); fs.readSync(fd, b, 0, 4, 0); fs.closeSync(fd); return b.toString('latin1') === 'JSAV'; };
function displayFromChives(folder) {
  const ch = fs.existsSync(path.join(folder, 'chives.dat')) ? path.join(folder, 'chives.dat') : findFirst(folder, p => { const fd = fs.openSync(p, 'r'); const b = Buffer.alloc(8); fs.readSync(fd, b, 0, 8, 0); fs.closeSync(fd); return b.toString('latin1', 0, 7) === 'SLAYER1'; });
  if (!ch) return { name: null, chivesBuf: null };
  const raw = fs.readFileSync(ch); const at = raw.indexOf('ASAV', 0, 'latin1');
  if (at < 0) return { name: null, chivesBuf: null };
  let end = at + 0x28; while (end + 1 < raw.length && !(raw[end] === 0 && raw[end + 1] === 0)) end += 2;
  return { name: raw.toString('utf16le', at + 0x28, end) || null, chivesBuf: raw, asavAt: at };
}
// template: prefer a real existing Xbox save in LARP_SAVES (matches current build); else bundled.
function pickTemplate(savesRoot) {
  if (savesRoot && fs.existsSync(savesRoot)) {
    for (const e of fs.readdirSync(savesRoot)) {
      if (!/^SARC\d{4}~/.test(e)) continue;
      const cdir = path.join(savesRoot, e);
      const vers = fs.readdirSync(cdir).filter(v => /^v\d+$/.test(v)).sort((a, b) => +b.slice(1) - +a.slice(1));
      for (const v of vers) {
        const f0 = path.join(cdir, v, '0'), f1 = path.join(cdir, v, '1');
        if (fs.existsSync(f0) && fs.existsSync(f1)) {
          const hdr = fs.readFileSync(f0).subarray(0, 0x170);
          if (hdr.length === 0x170 && hdr.toString('latin1', 0, 4) === 'ASAV') return { hdr: Buffer.from(hdr), file1: fs.readFileSync(f1), from: `existing save ${e}` };
        }
      }
    }
  }
  const d = path.join(__dirname, 'template');
  return { hdr: fs.readFileSync(path.join(d, 'header.bin')).subarray(0, 0x170), file1: fs.readFileSync(path.join(d, '1')), from: 'bundled template' };
}
function nextFreeSlot(savesRoot) {
  const used = new Set();
  if (savesRoot && fs.existsSync(savesRoot)) for (const e of fs.readdirSync(savesRoot)) { const m = /^SARC(\d{4})~/.exec(e); if (m) used.add(+m[1]); }
  let n = 0; while (used.has(n)) n++; return 'SARC' + String(n).padStart(4, '0');
}

// ---- main ----
const folder = process.argv[2];
const savesRoot = process.env.LARP_SAVES;
if (!folder) { console.error('Give a PS5 save folder.'); process.exit(1); }
if (!savesRoot) { console.error('LARP_SAVES is not set (the .cmd sets it).'); process.exit(1); }
const bodyPath = fs.existsSync(folder) && fs.statSync(folder).isFile() ? folder : findFirst(folder, isJSAV);
if (!bodyPath) { console.error('No JSAV save file found in', folder); process.exit(1); }
const body = fs.readFileSync(bodyPath);
if (body.toString('latin1', 0, 4) !== 'JSAV') { console.error('Found file is not JSAV:', bodyPath); process.exit(1); }

const srcFolder = fs.statSync(folder).isFile() ? path.dirname(folder) : folder;
const disp = displayFromChives(srcFolder);
const display = disp.name || path.basename(bodyPath);
const tpl = pickTemplate(savesRoot);
const name = nextFreeSlot(savesRoot);

// names + timestamp + slot info into the header
const hdr = Buffer.from(tpl.hdr);
hdr.fill(0, 0x28, 0x128); Buffer.from(display, 'utf16le').copy(hdr, 0x28, 0, 0xfe);
hdr.fill(0, 0x128, 0x150); Buffer.from(name, 'latin1').copy(hdr, 0x128, 0, 0x27);
hdr.writeUInt32LE(Math.floor(Date.now() / 1000), 0x20);
if (disp.chivesBuf && disp.asavAt >= 0 && disp.chivesBuf.length >= disp.asavAt + 0x170) disp.chivesBuf.subarray(disp.asavAt, disp.asavAt + 0x170).copy(hdr, 0x154, 0x154, 0x160);

const { f0, f1 } = pack(hdr, tpl.file1, body);
if (f1.readUInt32LE(8) !== sj(f0)) throw new Error('self-check failed');

const dir = path.join(savesRoot, `${name}~${fnv(name)}`, 'v1');
if (fs.existsSync(path.dirname(dir))) { console.error('Slot already exists:', path.dirname(dir)); process.exit(1); }
fs.mkdirSync(dir, { recursive: true });
const ls = s => { const b = Buffer.from(s); const l = Buffer.alloc(4); l.writeUInt32LE(b.length); return Buffer.concat([l, b]); };
fs.writeFileSync(path.join(dir, '0'), f0);
fs.writeFileSync(path.join(dir, '1'), f1);
fs.writeFileSync(path.join(dir, 'manifest'), Buffer.concat([name, name, 'Save Game Data', 'Save Game Header'].map(ls)));
console.log(`\nOK  "${display}"  ->  slot ${name}`);
console.log(`    template: ${tpl.from}`);
console.log(`    wrote: ${dir}`);
console.log(`    data ${f0.length} bytes (from ${path.basename(bodyPath)}, unpacked ${body.length})\n`);
