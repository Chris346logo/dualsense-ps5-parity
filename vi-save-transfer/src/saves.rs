//! The save formats and the two conversions.
//!
//! - LARP (Xbox) slot: `<saves>\SARCnnnn~<fnv64 of the name>\v<N>\` holding
//!   `0` (a 0x170-byte `ASAV` header, then the LZ4-compressed `JSAV` body),
//!   `1` (the container's checksums) and `manifest`.
//! - Decrypted PS5 save (as GarlicTransfer writes it): a folder such as
//!   `sdimg_SAVEDATASARC0002\` holding `SARC0002` (the plain `JSAV` body),
//!   `chives.dat` (`SLAYER1` record wrapping the game's own `ASAV` file),
//!   `chives.json` and `sce_sys\` (`param.sfo`, `keystone`, `icon0.png`).
//!
//! The header checksum, the container checksums and the LZ4 packing are the
//! ones the earlier `ps5-to-larp.js` converter used, which the game accepts.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub type Result<T> = std::result::Result<T, String>;

const HEADER: usize = 0x170;
const TEMPLATE_HEADER: &[u8] = include_bytes!("../assets/template_header.bin");
const TEMPLATE_FILE1: &[u8] = include_bytes!("../assets/template_1.bin");

// ---------------------------------------------------------------- checksums

/// The game's seeded one-at-a-time hash over signed bytes (game fn 0x4dd1900).
pub fn joaat(data: &[u8], seed: u32) -> u32 {
    let mut h = seed;
    for &b in data {
        h = h.wrapping_add(b as i8 as i32 as u32);
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
    }
    h = h.wrapping_mul(9);
    h ^= h >> 11;
    h.wrapping_add(h << 15)
}

fn header_checksum(hdr: &[u8]) -> u32 {
    let mut b = hdr[..HEADER].to_vec();
    b[0x160..0x164].fill(0);
    joaat(&b, 0x4bf6_72ed)
}

/// FNV-1a 64 of a slot name: the hex after `~` in a LARP slot folder.
fn fnv(name: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in name.bytes() {
        h = (h ^ b as u64).wrapping_mul(0x100_0000_01b3);
    }
    format!("{h:016x}")
}

fn u32_at(b: &[u8], o: usize) -> u32 {
    u32::from_le_bytes(b[o..o + 4].try_into().unwrap())
}
fn put_u32(b: &mut [u8], o: usize, v: u32) {
    b[o..o + 4].copy_from_slice(&v.to_le_bytes());
}

fn utf16_name(b: &[u8]) -> String {
    let units: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|&u| u != 0).collect();
    String::from_utf16_lossy(&units)
}

/// Writes the display name (0x28, UTF-16, 0x100 bytes), the slot name
/// (0x128, 0x28 bytes) and the time (0x20) into an `ASAV` header.
fn name_header(hdr: &mut [u8], display: &str, slot: &str, now: u32) {
    hdr[0x28..0x128].fill(0);
    let wide: Vec<u8> = display.encode_utf16().flat_map(u16::to_le_bytes).take(0xfe).collect();
    hdr[0x28..0x28 + wide.len()].copy_from_slice(&wide);
    hdr[0x128..0x150].fill(0);
    let s = slot.as_bytes();
    hdr[0x128..0x128 + s.len().min(0x27)].copy_from_slice(&s[..s.len().min(0x27)]);
    put_u32(hdr, 0x20, now);
}

fn slot_name(id: u32) -> String {
    format!("SARC{id:04}")
}

/// `SARCnnnn` at the end of a name (`SARC0002`, `SAVEDATASARC0002`,
/// `sdimg_SAVEDATASARC0002`, `SARC0002~f3a9...`).
pub fn sarc_id(name: &str) -> Option<u32> {
    let at = name.rfind("SARC")?;
    let digits = name.get(at + 4..at + 8)?;
    if digits.bytes().all(|c| c.is_ascii_digit()) {
        digits.parse().ok()
    } else {
        None
    }
}

/// The preferred number when it is free, else the lowest free one.
pub fn allocate(preferred: Option<u32>, used: &mut HashSet<u32>) -> Result<u32> {
    let id = match preferred {
        Some(p) if !used.contains(&p) => p,
        _ => (0..10_000).find(|n| !used.contains(n)).ok_or("no free save number left (0000-9999)")?,
    };
    used.insert(id);
    Ok(id)
}

fn modified(p: &Path) -> Option<SystemTime> {
    fs::metadata(p).ok()?.modified().ok()
}

// ---------------------------------------------------------------- LARP side

#[derive(Clone)]
pub struct LarpSlot {
    pub id: u32,
    pub file0: PathBuf,
    pub display: String,
    pub size: u64,
    pub modified: Option<SystemTime>,
    /// The game's own encryption (header +0x10 = 0x180): not readable here.
    pub encrypted: bool,
}

/// The folder holding the `SARCnnnn~...` slots: the folder itself, or the
/// first such folder below it (a CNF folder or its `data` folder works).
pub fn resolve_larp_saves(dir: &Path) -> Option<PathBuf> {
    fn holds_slots(d: &Path) -> bool {
        fs::read_dir(d).map(|it| it.flatten().any(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            e.path().is_dir() && (n.starts_with("SARC") || n.starts_with("Player~") || n.starts_with("SettingsProfileSettings~")) && n.contains('~')
        })).unwrap_or(false)
    }
    fn walk(d: &Path, depth: u32) -> Option<PathBuf> {
        if holds_slots(d) {
            return Some(d.to_path_buf());
        }
        if depth == 0 {
            return None;
        }
        let mut subs: Vec<PathBuf> = fs::read_dir(d).ok()?.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
        subs.sort();
        // `data\7952987A\saves\...` first.
        subs.sort_by_key(|p| {
            let n = p.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
            !(n == "data" || n == "saves" || n == "7952987a" || n.starts_with("0009") || n.starts_with("00000000-"))
        });
        subs.iter().find_map(|s| walk(s, depth - 1))
    }
    walk(dir, 6)
}

/// The newest version folder of a slot that holds `0` and `1`.
fn newest_version(slot_dir: &Path) -> Option<PathBuf> {
    let mut best: Option<(u64, PathBuf)> = None;
    for e in fs::read_dir(slot_dir).ok()?.flatten() {
        let n = e.file_name().to_string_lossy().into_owned();
        let Some(v) = n.strip_prefix('v').and_then(|v| v.parse::<u64>().ok()) else { continue };
        let p = e.path();
        if p.join("0").is_file() && p.join("1").is_file() && best.as_ref().is_none_or(|(b, _)| v > *b) {
            best = Some((v, p));
        }
    }
    best.map(|(_, p)| p)
}

pub fn scan_larp(dir: &Path) -> Vec<LarpSlot> {
    let mut out = Vec::new();
    let Ok(it) = fs::read_dir(dir) else { return out };
    for e in it.flatten() {
        let n = e.file_name().to_string_lossy().into_owned();
        if !n.starts_with("SARC") || !n.contains('~') {
            continue;
        }
        let Some(id) = sarc_id(n.split('~').next().unwrap_or("")) else { continue };
        let Some(v) = newest_version(&e.path()) else { continue };
        let file0 = v.join("0");
        let Ok(mut f) = fs::File::open(&file0) else { continue };
        let mut hdr = vec![0u8; HEADER];
        if std::io::Read::read_exact(&mut f, &mut hdr).is_err() || &hdr[..4] != b"ASAV" {
            continue;
        }
        let display = utf16_name(&hdr[0x28..0x128]);
        out.push(LarpSlot {
            id,
            size: fs::metadata(&file0).map(|m| m.len()).unwrap_or(0),
            modified: modified(&file0),
            display: if display.is_empty() { slot_name(id) } else { display },
            encrypted: u32_at(&hdr, 0x10) != 0,
            file0,
        });
    }
    out.sort_by_key(|s| s.id);
    out
}

pub fn larp_ids(dir: &Path) -> HashSet<u32> {
    fs::read_dir(dir)
        .map(|it| it.flatten().filter_map(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            if n.starts_with("SARC") && n.contains('~') { sarc_id(n.split('~').next()?) } else { None }
        }).collect())
        .unwrap_or_default()
}

/// An existing LARP save's header and `1` file, so new slots match the build;
/// else the bundled ones.
fn larp_template(dirs: &[&Path]) -> (Vec<u8>, Vec<u8>) {
    for d in dirs {
        let Ok(it) = fs::read_dir(d) else { continue };
        let mut slots: Vec<PathBuf> = it.flatten().map(|e| e.path()).filter(|p| {
            p.file_name().map(|n| n.to_string_lossy().starts_with("SARC")).unwrap_or(false)
        }).collect();
        slots.sort();
        for s in slots {
            let Some(v) = newest_version(&s) else { continue };
            if let (Ok(f0), Ok(f1)) = (fs::read(v.join("0")), fs::read(v.join("1"))) {
                if f0.len() >= HEADER && &f0[..4] == b"ASAV" && f1.len() >= 0x124 {
                    return (f0[..HEADER].to_vec(), f1);
                }
            }
        }
    }
    (TEMPLATE_HEADER[..HEADER].to_vec(), TEMPLATE_FILE1.to_vec())
}

/// Header + LZ4 body (file `0`) and its checksum file (`1`), as the js
/// converter built them.
fn pack(mut hdr: Vec<u8>, mut f1: Vec<u8>, body: &[u8]) -> Result<(Vec<u8>, Vec<u8>)> {
    let comp = lz4_flex::block::compress(body);
    if lz4_flex::block::decompress(&comp, body.len()).map_err(|e| e.to_string())? != body {
        return Err("LZ4 round trip failed".into());
    }
    let total = (HEADER + comp.len()) as u32;
    put_u32(&mut hdr, 0x10, 0);
    put_u32(&mut hdr, 0x18, total);
    put_u32(&mut hdr, 0x1c, (body.len() + HEADER) as u32);
    put_u32(&mut hdr, 0x168, total);
    let sum = header_checksum(&hdr);
    put_u32(&mut hdr, 0x160, sum);
    let mut f0 = hdr.clone();
    f0.extend_from_slice(&comp);

    f1[0x10..0x18].copy_from_slice(&hdr[0x20..0x28]);
    put_u32(&mut f1, 0x18, u32_at(&hdr, 0x154));
    put_u32(&mut f1, 0x1c, total);
    put_u32(&mut f1, 0x20, (body.len() + HEADER) as u32);
    f1[0x24..0x124].copy_from_slice(&hdr[0x28..0x128]);
    put_u32(&mut f1, 4, f0.len() as u32);
    put_u32(&mut f1, 8, joaat(&f0, 0));
    let mut h = joaat(&f1[0x10..0x18], 0);
    h = joaat(&f1[0x24..0x124], h);
    h = joaat(&f1[0x18..0x1c], h);
    h = joaat(&f1[0x1c..0x20], h);
    h = joaat(&f1[0x20..0x24], h);
    h = joaat(&f1[0x8..0xc], h);
    put_u32(&mut f1, 0xc, h);
    Ok((f0, f1))
}

// ---------------------------------------------------------------- PS5 side

#[derive(Clone)]
pub struct Ps5Save {
    pub id: Option<u32>,
    pub folder: PathBuf,
    pub body: PathBuf,
    pub display: String,
    pub size: u64,
    pub modified: Option<SystemTime>,
}

fn is_jsav(p: &Path) -> bool {
    let mut b = [0u8; 4];
    fs::File::open(p).and_then(|mut f| std::io::Read::read_exact(&mut f, &mut b)).is_ok() && &b == b"JSAV"
}

/// The `JSAV` file in a save folder (or one folder below it).
fn find_body(folder: &Path) -> Option<PathBuf> {
    let mut files = Vec::new();
    let mut dirs = Vec::new();
    for e in fs::read_dir(folder).ok()?.flatten() {
        let p = e.path();
        if p.is_file() { files.push(p) } else if p.is_dir() { dirs.push(p) }
    }
    files.sort();
    dirs.sort();
    files.into_iter().find(|p| is_jsav(p)).or_else(|| {
        dirs.iter().filter(|d| d.file_name().map(|n| n != "sce_sys").unwrap_or(true)).find_map(|d| {
            fs::read_dir(d).ok()?.flatten().map(|e| e.path()).find(|p| p.is_file() && is_jsav(p))
        })
    })
}

/// The save's name from `chives.dat` (its `ASAV` header), else `param.sfo`'s
/// subtitle.
fn ps5_display(folder: &Path) -> Option<String> {
    if let Ok(raw) = fs::read(folder.join("chives.dat")) {
        if let Some(at) = raw.windows(4).position(|w| w == b"ASAV") {
            if raw.len() >= at + HEADER {
                let n = utf16_name(&raw[at + 0x28..at + 0x128]);
                if !n.is_empty() {
                    return Some(n);
                }
            }
        }
    }
    let sfo = fs::read(folder.join("sce_sys").join("param.sfo")).ok()?;
    sfo_get(&sfo, "SUBTITLE").filter(|s| !s.is_empty())
}

pub fn scan_ps5(dir: &Path) -> Vec<Ps5Save> {
    // The folder itself when it is one save (its JSAV file directly in it),
    // else each folder in it.
    let own = fs::read_dir(dir).ok().and_then(|it| {
        let mut files: Vec<PathBuf> = it.flatten().map(|e| e.path()).filter(|p| p.is_file()).collect();
        files.sort();
        files.into_iter().find(|p| is_jsav(p))
    });
    let mut folders: Vec<(PathBuf, Option<PathBuf>)> = Vec::new();
    if let Some(b) = own {
        folders.push((dir.to_path_buf(), Some(b)));
    } else if let Ok(it) = fs::read_dir(dir) {
        let mut subs: Vec<PathBuf> = it.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
        subs.sort();
        folders.extend(subs.into_iter().map(|p| (p, None)));
    }
    let mut out: Vec<Ps5Save> = Vec::new();
    for (f, body) in folders {
        if f.file_name().map(|n| n == "sce_sys").unwrap_or(false) {
            continue;
        }
        let Some(body) = body.or_else(|| find_body(&f)) else { continue };
        if out.iter().any(|s| s.body == body) {
            continue;
        }
        let name = |p: &Path| p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let id = sarc_id(&name(&body)).or_else(|| sarc_id(&name(&f)));
        out.push(Ps5Save {
            id,
            display: ps5_display(&f).unwrap_or_else(|| name(&f)),
            size: fs::metadata(&body).map(|m| m.len()).unwrap_or(0),
            modified: modified(&body),
            folder: f,
            body,
        });
    }
    out.sort_by_key(|s| (s.id.unwrap_or(u32::MAX), s.folder.clone()));
    out
}

/// Save numbers taken by PS5 save folders (`...SARCnnnn`) in these folders.
pub fn ps5_ids(dir: &Path) -> HashSet<u32> {
    let mut ids: HashSet<u32> = scan_ps5(dir).iter().filter_map(|s| s.id).collect();
    if let Ok(it) = fs::read_dir(dir) {
        ids.extend(it.flatten().filter_map(|e| sarc_id(&e.file_name().to_string_lossy())));
    }
    ids
}

// ---------------------------------------------------------------- param.sfo

/// One `param.sfo` entry: key, format, entry offset, value offset, slot size.
type SfoEntry = (String, u16, usize, usize, usize);

fn sfo_entries(sfo: &[u8]) -> Option<Vec<SfoEntry>> {
    if sfo.len() < 20 || &sfo[..4] != b"\0PSF" {
        return None;
    }
    let keys = u32_at(sfo, 8) as usize;
    let data = u32_at(sfo, 12) as usize;
    let n = u32_at(sfo, 16) as usize;
    let mut out = Vec::new();
    for i in 0..n {
        let e = 20 + 16 * i;
        let ko = u16::from_le_bytes([sfo[e], sfo[e + 1]]) as usize;
        let fmt = u16::from_le_bytes([sfo[e + 2], sfo[e + 3]]);
        let len = u32_at(sfo, e + 4) as usize;
        let max = u32_at(sfo, e + 8) as usize;
        let off = u32_at(sfo, e + 12) as usize;
        let k = &sfo[keys + ko..];
        let k = String::from_utf8_lossy(&k[..k.iter().position(|&c| c == 0)?]).into_owned();
        if data + off + max.max(len) > sfo.len() {
            return None;
        }
        out.push((k, fmt, e, data + off, max));
    }
    Some(out)
}

fn sfo_get(sfo: &[u8], key: &str) -> Option<String> {
    let (_, _, e, at, _) = sfo_entries(sfo)?.into_iter().find(|x| x.0 == key)?;
    let len = u32_at(sfo, e + 4) as usize;
    let v = &sfo[at..at + len];
    Some(String::from_utf8_lossy(&v[..v.iter().position(|&c| c == 0).unwrap_or(v.len())]).into_owned())
}

/// Sets a text value in its fixed-size slot.
fn sfo_set(sfo: &mut [u8], key: &str, value: &str) -> Result<()> {
    let (_, fmt, e, at, max) = sfo_entries(sfo).ok_or("param.sfo is not readable")?.into_iter().find(|x| x.0 == key).ok_or(format!("param.sfo has no {key}"))?;
    if fmt != 0x204 {
        return Err(format!("param.sfo {key} is not text"));
    }
    let mut v = value.as_bytes().to_vec();
    while v.len() > max - 1 {
        // Cut on a character boundary.
        v.pop();
        while !v.is_empty() && std::str::from_utf8(&v).is_err() {
            v.pop();
        }
    }
    sfo[at..at + max].fill(0);
    sfo[at..at + v.len()].copy_from_slice(&v);
    put_u32(sfo, e + 4, (v.len() + 1) as u32);
    Ok(())
}

// ---------------------------------------------------------------- conversions

fn now() -> u32 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_secs() as u32).unwrap_or(0)
}

/// PS5 save -> new LARP slot `SARC<id>` in `out`. `templates`: LARP save
/// folders to take the header from.
pub fn ps5_to_larp(save: &Ps5Save, out: &Path, templates: &[&Path], id: u32) -> Result<PathBuf> {
    let body = fs::read(&save.body).map_err(|e| format!("cannot read {}: {e}", save.body.display()))?;
    if body.len() < 4 || &body[..4] != b"JSAV" {
        return Err(format!("{} is not a JSAV save", save.body.display()));
    }
    let name = slot_name(id);
    let slot_dir = out.join(format!("{name}~{}", fnv(&name)));
    if slot_dir.exists() {
        return Err(format!("slot {name} already exists in the output folder"));
    }
    let (mut hdr, f1) = larp_template(templates);
    name_header(&mut hdr, &save.display, &name, now());
    // The save's own values at 0x154..0x160, from the PS5 header.
    if let Ok(raw) = fs::read(save.folder.join("chives.dat")) {
        if let Some(at) = raw.windows(4).position(|w| w == b"ASAV") {
            if raw.len() >= at + HEADER {
                hdr[0x154..0x160].copy_from_slice(&raw[at + 0x154..at + 0x160]);
            }
        }
    }
    let (f0, f1) = pack(hdr, f1, &body)?;
    if u32_at(&f1, 8) != joaat(&f0, 0) {
        return Err("self-check failed".into());
    }
    let v = slot_dir.join("v1");
    fs::create_dir_all(&v).map_err(|e| format!("cannot create {}: {e}", v.display()))?;
    let mut manifest = Vec::new();
    for s in [name.as_str(), name.as_str(), "Save Game Data", "Save Game Header"] {
        manifest.extend_from_slice(&(s.len() as u32).to_le_bytes());
        manifest.extend_from_slice(s.as_bytes());
    }
    let write = |p: PathBuf, b: &[u8]| fs::write(&p, b).map_err(|e| format!("cannot write {}: {e}", p.display()));
    write(v.join("0"), &f0)?;
    write(v.join("1"), &f1)?;
    write(v.join("manifest"), &manifest)?;
    Ok(slot_dir)
}

/// The `JSAV` body of a LARP slot whose data is stored without the game's
/// encryption.
fn larp_body(slot: &LarpSlot) -> Result<(Vec<u8>, Vec<u8>)> {
    let f0 = fs::read(&slot.file0).map_err(|e| format!("cannot read {}: {e}", slot.file0.display()))?;
    if f0.len() < HEADER || &f0[..4] != b"ASAV" {
        return Err("not a LARP save".into());
    }
    if u32_at(&f0, 0x10) != 0 {
        return Err("this save is encrypted by the game; it can't be converted yet".into());
    }
    let total = (u32_at(&f0, 0x18) as usize).min(f0.len());
    let size = (u32_at(&f0, 0x1c) as usize).checked_sub(HEADER).ok_or("bad header")?;
    let body = lz4_flex::block::decompress(&f0[HEADER..total], size).map_err(|e| format!("cannot unpack the save: {e}"))?;
    if body.len() < 4 || &body[..4] != b"JSAV" {
        return Err("the unpacked save is not JSAV".into());
    }
    Ok((f0[..HEADER].to_vec(), body))
}

/// LARP slot -> new decrypted PS5 save folder `sdimg_SAVEDATASARC<id>` in
/// `out`, laid out as GarlicTransfer's decrypted saves, with `template` (a
/// decrypted PS5 save) giving `sce_sys` and the PS5 header.
pub fn larp_to_ps5(slot: &LarpSlot, out: &Path, template: &Ps5Save, id: u32) -> Result<PathBuf> {
    let (larp_hdr, body) = larp_body(slot)?;
    let name = slot_name(id);
    let dir_name = format!("SAVEDATA{name}");
    let folder = out.join(format!("sdimg_{dir_name}"));
    if folder.exists() {
        return Err(format!("{} already exists in the output folder", folder.display()));
    }
    let t = &template.folder;
    let read = |p: PathBuf| fs::read(&p).map_err(|e| format!("template: cannot read {}: {e}", p.display()));
    let mut sfo = read(t.join("sce_sys").join("param.sfo"))?;
    let keystone = read(t.join("sce_sys").join("keystone"))?;
    let icon = fs::read(t.join("sce_sys").join("icon0.png")).ok();
    let chives_t = read(t.join("chives.dat"))?;
    let json_t = fs::read_to_string(t.join("chives.json")).map_err(|e| format!("template: cannot read chives.json: {e}"))?;

    sfo_set(&mut sfo, "SAVEDATA_DIRECTORY", &dir_name)?;
    sfo_set(&mut sfo, "SUBTITLE", &slot.display)?;

    // The PS5 header from the template, named and packed for this save.
    let at = chives_t.windows(4).position(|w| w == b"ASAV").ok_or("template chives.dat has no ASAV header")?;
    if chives_t.len() < at + HEADER {
        return Err("template chives.dat is too short".into());
    }
    let mut hdr = chives_t[at..at + HEADER].to_vec();
    name_header(&mut hdr, &slot.display, &name, now());
    hdr[0x154..0x160].copy_from_slice(&larp_hdr[0x154..0x160]);
    let comp = lz4_flex::block::compress(&body);
    let total = (HEADER + comp.len()) as u32;
    put_u32(&mut hdr, 0x10, 0);
    put_u32(&mut hdr, 0x18, total);
    put_u32(&mut hdr, 0x1c, (body.len() + HEADER) as u32);
    put_u32(&mut hdr, 0x168, total);
    let sum = header_checksum(&hdr);
    put_u32(&mut hdr, 0x160, sum);
    let mut record = hdr;
    record.extend_from_slice(&comp);
    let mut chives = b"SLAYER1\0".to_vec();
    chives.extend_from_slice(&1u32.to_le_bytes());
    chives.extend_from_slice(&(name.len() as u32).to_le_bytes());
    chives.extend_from_slice(name.as_bytes());
    chives.extend_from_slice(&(record.len() as u64).to_le_bytes());
    chives.extend_from_slice(&record);

    // chives.json: this save's folder names.
    let mut json: serde_json::Value = serde_json::from_str(&json_t).map_err(|e| format!("template chives.json: {e}"))?;
    let old_dir = json.get("save_directory").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let old_name = old_dir.strip_prefix("SAVEDATA").unwrap_or("").to_string();
    json["save_directory"] = dir_name.clone().into();
    json["encrypted_name"] = format!("sdimg_{dir_name}").into();
    if let Some(own) = json.get_mut("ownership").and_then(|v| v.as_array_mut()) {
        for o in own {
            if !old_name.is_empty() && o.get("path").and_then(|p| p.as_str()) == Some(old_name.as_str()) {
                o["path"] = name.clone().into();
            }
        }
    }
    let json = serde_json::to_string_pretty(&json).map_err(|e| e.to_string())?;

    let sys = folder.join("sce_sys");
    fs::create_dir_all(&sys).map_err(|e| format!("cannot create {}: {e}", sys.display()))?;
    let write = |p: PathBuf, b: &[u8]| fs::write(&p, b).map_err(|e| format!("cannot write {}: {e}", p.display()));
    write(folder.join(&name), &body)?;
    write(folder.join("chives.dat"), &chives)?;
    write(folder.join("chives.json"), json.as_bytes())?;
    write(sys.join("param.sfo"), &sfo)?;
    write(sys.join("keystone"), &keystone)?;
    if let Some(icon) = icon {
        write(sys.join("icon0.png"), &icon)?;
    }
    Ok(folder)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids() {
        assert_eq!(sarc_id("sdimg_SAVEDATASARC0002"), Some(2));
        assert_eq!(sarc_id("SARC0015"), Some(15));
        assert_eq!(sarc_id("Player"), None);
        let mut used: HashSet<u32> = [0, 1, 2].into();
        assert_eq!(allocate(Some(2), &mut used).unwrap(), 3);
        assert_eq!(allocate(Some(7), &mut used).unwrap(), 7);
        assert_eq!(allocate(None, &mut used).unwrap(), 4);
    }

    /// Round trip on real saves, when they are staged here:
    /// `SAVETOOL_PS5=<decrypted PS5 saves> SAVETOOL_LARP=<LARP slots> cargo test -- --nocapture`.
    #[test]
    fn round_trip() {
        let (Ok(ps5), Ok(larp)) = (std::env::var("SAVETOOL_PS5"), std::env::var("SAVETOOL_LARP")) else { return };
        let tmp = std::env::temp_dir().join("savetool-test");
        let _ = fs::remove_dir_all(&tmp);
        let (to_larp, to_ps5) = (tmp.join("larp"), tmp.join("ps5"));
        fs::create_dir_all(&to_larp).unwrap();
        fs::create_dir_all(&to_ps5).unwrap();
        let ps5_saves = scan_ps5(Path::new(&ps5));
        assert!(!ps5_saves.is_empty());
        let s = &ps5_saves[0];
        println!("PS5 save {:?} {:?} {}", s.id, s.display, s.body.display());
        let mut used = larp_ids(Path::new(&larp));
        let id = allocate(s.id, &mut used).unwrap();
        let slot = ps5_to_larp(s, &to_larp, &[Path::new(&larp)], id).unwrap();
        println!("-> {}", slot.display());
        // The slot reads back: header checksum, container checksums, body.
        let f0 = fs::read(slot.join("v1/0")).unwrap();
        let f1 = fs::read(slot.join("v1/1")).unwrap();
        assert_eq!(u32_at(&f0, 0x160), header_checksum(&f0));
        assert_eq!(u32_at(&f1, 8), joaat(&f0, 0));
        assert_eq!(u32_at(&f1, 4) as usize, f0.len());
        let back = scan_larp(&to_larp);
        assert_eq!(back.len(), 1);
        assert!(!back[0].encrypted);
        assert_eq!(back[0].display, s.display);
        let (_, body) = larp_body(&back[0]).unwrap();
        assert_eq!(body, fs::read(&s.body).unwrap());
        // And on to PS5.
        let mut used = ps5_ids(Path::new(&ps5));
        let id2 = allocate(Some(back[0].id), &mut used).unwrap();
        assert!(!ps5_ids(Path::new(&ps5)).contains(&id2));
        let folder = larp_to_ps5(&back[0], &to_ps5, s, id2).unwrap();
        println!("-> {}", folder.display());
        let again = scan_ps5(&to_ps5);
        assert_eq!(again.len(), 1);
        assert_eq!(again[0].id, Some(id2));
        assert_eq!(again[0].display, s.display);
        assert_eq!(fs::read(&again[0].body).unwrap(), fs::read(&s.body).unwrap());
        let sfo = fs::read(folder.join("sce_sys/param.sfo")).unwrap();
        assert_eq!(sfo_get(&sfo, "SAVEDATA_DIRECTORY").unwrap(), format!("SAVEDATASARC{id2:04}"));
        assert_eq!(sfo_get(&sfo, "SUBTITLE").unwrap(), s.display);
        assert_eq!(sfo.len(), fs::read(s.folder.join("sce_sys/param.sfo")).unwrap().len());
        let chives = fs::read(folder.join("chives.dat")).unwrap();
        assert_eq!(&chives[..8], b"SLAYER1\0");
        assert_eq!(u64::from_le_bytes(chives[24..32].try_into().unwrap()) as usize, chives.len() - 32);
        assert_eq!(u32_at(&chives[32..], 0x160), header_checksum(&chives[32..]));
        let json = fs::read_to_string(folder.join("chives.json")).unwrap();
        println!("{json}");
        assert!(json.contains(&format!("\"SARC{id2:04}\"")));
        // Converting the PS5 output back gives the same body again.
        let mut used = HashSet::new();
        let id3 = allocate(again[0].id, &mut used).unwrap();
        let slot3 = ps5_to_larp(&again[0], &tmp.join("larp2"), &[Path::new(&larp)], id3).unwrap();
        let (_, body3) = larp_body(&scan_larp(slot3.parent().unwrap())[0]).unwrap();
        assert_eq!(body3, fs::read(&s.body).unwrap());
        // The game-made slots are listed as encrypted.
        let real = scan_larp(Path::new(&larp));
        for r in &real {
            println!("LARP {:04} {:?} encrypted={}", r.id, r.display, r.encrypted);
        }
    }

    #[test]
    fn fnv_matches_slot_folders() {
        assert_eq!(fnv("SARC0001"), "f3a9b5e1a0576e49");
        assert_eq!(fnv("SARC0015"), "f3ad35e1a05a7da0");
    }
}
