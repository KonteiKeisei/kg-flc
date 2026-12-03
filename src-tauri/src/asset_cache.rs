//! KG Realms map cache (added in KG FLC 8.1.0, now KLC).
//!
//! KG Realms streams its realm map as KTX2 tiles listed in a manifest, `terrain-pack.json`, with a
//! SHA-256 and a size for every tile. KLC reads that manifest as the game loads it, keeps every tile
//! the game receives on disk under its checksum, and answers later requests for that tile from disk.
//!
//! - Content-addressed: a tile is stored and found by its checksum, never by its address, so a map
//!   update (same address, new tile) can never be answered with the old file. A tile is only kept
//!   after its size and checksum match the manifest.
//! - It persists across restarts and KLC updates (app local data, not the browser's cache).
//! - Tiles unused for 60 days are removed when KLC starts, and the least recently used go first
//!   when the cache passes its size cap.
//! - Nothing in KG Realms changes: the game still "streams"; KLC just answers from disk.

use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, SystemTime};

/// Remove tiles unused for this long.
const UNUSED_FOR: Duration = Duration::from_secs(60 * 24 * 60 * 60);
/// Keep the cache under this size (least recently used go first).
const CAP_BYTES: u64 = 2 * 1024 * 1024 * 1024;
/// A tile larger than this is not a map tile (KG Realms caps them at 16 MB).
const MAX_TILE: u64 = 16 * 1024 * 1024;

#[derive(Clone)]
struct Entry {
    hash: String,
    size: u64,
}

struct Cache {
    dir: PathBuf,
    /// Tile address (origin + path, no query) -> its checksum and size, from the manifests seen.
    index: HashMap<String, Entry>,
    dirty: bool,
}

static CACHE: OnceLock<Mutex<Cache>> = OnceLock::new();

fn objects(dir: &Path) -> PathBuf {
    dir.join("objects")
}

fn object_path(dir: &Path, hash: &str) -> PathBuf {
    objects(dir).join(format!("{hash}.ktx2"))
}

/// Set up the cache in `dir`: load the tile index and prune what is old or over the cap.
pub fn init(dir: PathBuf) {
    let _ = fs::create_dir_all(objects(&dir));
    let mut index = HashMap::new();
    if let Ok(text) = fs::read_to_string(dir.join("index.json")) {
        if let Ok(Value::Object(map)) = serde_json::from_str::<Value>(&text) {
            for (key, v) in map {
                if let (Some(hash), Some(size)) = (v.get(0).and_then(Value::as_str), v.get(1).and_then(Value::as_u64)) {
                    if is_hash(hash) {
                        index.insert(key, Entry { hash: hash.to_string(), size });
                    }
                }
            }
        }
    }
    prune(&dir, true);
    let _ = CACHE.set(Mutex::new(Cache { dir, index, dirty: false }));
}

fn is_hash(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// The cache key of a URL: origin and path, lower-case host, no query or fragment.
fn key(uri: &str) -> Option<String> {
    let rest = uri.split(['?', '#']).next()?;
    let scheme_end = rest.find("://")?;
    let after = &rest[scheme_end + 3..];
    let slash = after.find('/')?;
    Some(format!("{}{}{}", &rest[..scheme_end + 3], after[..slash].to_ascii_lowercase(), &after[slash..]))
}

/// A tile request this cache may answer. Maps made in KG Realms save their tiles as .ktx2.fbx,
/// because Foundry does not accept .ktx2 uploads; the bytes are the same.
pub fn is_tile(uri: &str) -> bool {
    key(uri).is_some_and(|k| k.contains("/assets/terrain/") && (k.ends_with(".ktx2") || k.ends_with(".ktx2.fbx")))
}

/// A KG Realms terrain manifest.
pub fn is_manifest(uri: &str) -> bool {
    key(uri).is_some_and(|k| k.ends_with("terrain-pack.json"))
}

/// The folder a manifest's tile paths start from, as KG Realms uses it: the module's folder,
/// `/modules/<id>/`, for a map that comes with a module, and the manifest's own folder for a map
/// made or regenerated in KG Realms (saved under `KG Realms Data`, or in a game world's folder).
fn tile_base(k: &str) -> Option<&str> {
    let Some(at) = k.find("/modules/") else { return Some(&k[..k.rfind('/')? + 1]) };
    let id = at + "/modules/".len();
    Some(&k[..id + k[id..].find('/')? + 1])
}

/// Learn every tile of a manifest the game just loaded.
pub fn learn_manifest(uri: &str, bytes: &[u8]) {
    let Some(k) = key(uri) else { return };
    let Some(base) = tile_base(&k) else { return };
    let Ok(manifest) = serde_json::from_slice::<Value>(bytes) else { return };
    let Some(lods) = manifest.get("lods").and_then(Value::as_array) else { return };
    let Some(cache) = CACHE.get() else { return };
    let Ok(mut c) = cache.lock() else { return };
    let mut learned = 0;
    for lod in lods {
        for t in lod.get("tiles").and_then(Value::as_array).into_iter().flatten() {
            let (Some(path), Some(hash), Some(size)) = (
                t.get("path").and_then(Value::as_str),
                t.get("hash").and_then(Value::as_str),
                t.get("ktxBytes").and_then(Value::as_u64),
            ) else { continue };
            if !is_hash(hash) || size == 0 || size > MAX_TILE || path.contains("..") {
                continue;
            }
            let entry = Entry { hash: hash.to_ascii_lowercase(), size };
            let tile = format!("{base}{path}");
            if c.index.get(&tile).map(|e| e.hash != entry.hash || e.size != entry.size).unwrap_or(true) {
                c.index.insert(tile, entry);
                learned += 1;
            }
        }
    }
    if learned > 0 {
        c.dirty = true;
        save_index(&c);
    }
}

fn save_index(c: &Cache) {
    let map: serde_json::Map<String, Value> = c
        .index
        .iter()
        .map(|(k, e)| (k.clone(), Value::Array(vec![Value::String(e.hash.clone()), Value::from(e.size)])))
        .collect();
    let tmp = c.dir.join("index.json.tmp");
    if fs::write(&tmp, Value::Object(map).to_string()).is_ok() {
        let _ = fs::rename(&tmp, c.dir.join("index.json"));
    }
}

/// The tile's bytes from disk, when this tile is cached and whole.
pub fn lookup(uri: &str) -> Option<Vec<u8>> {
    let k = key(uri)?;
    let (dir, entry) = {
        let c = CACHE.get()?.lock().ok()?;
        (c.dir.clone(), c.index.get(&k)?.clone())
    };
    let path = object_path(&dir, &entry.hash);
    let bytes = fs::read(&path).ok()?;
    if bytes.len() as u64 != entry.size {
        let _ = fs::remove_file(&path);
        return None;
    }
    // Used now: the least recently used go first when the cache is over its cap.
    if let Ok(f) = fs::File::options().write(true).open(&path) {
        let _ = f.set_modified(SystemTime::now());
    }
    Some(bytes)
}

/// Keep a tile the game just received, when it is whole and its checksum matches the manifest.
pub fn store(uri: &str, bytes: &[u8]) {
    let Some(k) = key(uri) else { return };
    let (dir, entry) = {
        let Some(cache) = CACHE.get() else { return };
        let Ok(c) = cache.lock() else { return };
        let Some(e) = c.index.get(&k) else { return };
        (c.dir.clone(), e.clone())
    };
    let path = object_path(&dir, &entry.hash);
    if bytes.len() as u64 != entry.size || fs::metadata(&path).map(|m| m.len() == entry.size).unwrap_or(false) {
        return;
    }
    if sha256_hex(bytes) != entry.hash {
        return;
    }
    let tmp = path.with_extension("part");
    if fs::write(&tmp, bytes).is_ok() && fs::rename(&tmp, &path).is_err() {
        let _ = fs::remove_file(&tmp);
    }
    static STORED: Mutex<u32> = Mutex::new(0);
    if let Ok(mut n) = STORED.lock() {
        *n += 1;
        if *n % 64 == 0 {
            prune(&dir, false);
        }
    }
}

/// Remove tiles unused for 60 days (on start), then the least recently used past the size cap.
fn prune(dir: &Path, aged: bool) {
    let Ok(read) = fs::read_dir(objects(dir)) else { return };
    let now = SystemTime::now();
    let mut files: Vec<(PathBuf, u64, SystemTime)> = Vec::new();
    for e in read.flatten() {
        let Ok(m) = e.metadata() else { continue };
        let path = e.path();
        if path.extension().is_some_and(|x| x == "part") {
            let _ = fs::remove_file(&path);
            continue;
        }
        let used = m.modified().unwrap_or(now);
        if aged && now.duration_since(used).map(|d| d > UNUSED_FOR).unwrap_or(false) {
            let _ = fs::remove_file(&path);
            continue;
        }
        files.push((path, m.len(), used));
    }
    let mut total: u64 = files.iter().map(|f| f.1).sum();
    if total <= CAP_BYTES {
        return;
    }
    files.sort_by_key(|f| f.2);
    for (path, len, _) in files {
        if total <= CAP_BYTES {
            break;
        }
        if fs::remove_file(&path).is_ok() {
            total -= len;
        }
    }
}

/// Files and bytes in the cache.
pub fn stats() -> (u64, u64) {
    let Some(cache) = CACHE.get() else { return (0, 0) };
    let Ok(c) = cache.lock() else { return (0, 0) };
    let mut files = 0;
    let mut bytes = 0;
    for e in fs::read_dir(objects(&c.dir)).into_iter().flatten().flatten() {
        if let Ok(m) = e.metadata() {
            if m.is_file() {
                files += 1;
                bytes += m.len();
            }
        }
    }
    (files, bytes)
}

/// Empty the cache (the tile index is kept, so tiles are cached again as the game asks for them).
pub fn clear() -> u64 {
    let Some(cache) = CACHE.get() else { return 0 };
    let Ok(c) = cache.lock() else { return 0 };
    let mut removed = 0;
    for e in fs::read_dir(objects(&c.dir)).into_iter().flatten().flatten() {
        if fs::remove_file(e.path()).is_ok() {
            removed += 1;
        }
    }
    removed
}

/* ---- SHA-256 (FIPS 180-4), so the cache needs no extra dependency ---------------------------- */

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

pub fn sha256_hex(data: &[u8]) -> String {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    let mut w = [0u32; 64];
    for chunk in msg.chunks_exact(64) {
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[4 * i], chunk[4 * i + 1], chunk[4 * i + 2], chunk[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) = (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (x, y) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *x = x.wrapping_add(y);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_known_values() {
        assert_eq!(sha256_hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let long = vec![b'a'; 1_000_000];
        assert_eq!(sha256_hex(&long), "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0");
    }

    #[test]
    fn keys_and_kinds() {
        assert_eq!(key("https://Example.com/modules/x/assets/terrain/z5-0-0.ktx2?v=1").as_deref(), Some("https://example.com/modules/x/assets/terrain/z5-0-0.ktx2"));
        assert!(is_tile("https://h/modules/kg-realms-faerun/assets/terrain/z5-0-0.ktx2"));
        assert!(!is_tile("https://h/modules/kg-realms-faerun/assets/maps/x.webp"));
        assert!(is_manifest("https://h/modules/kg-realms-faerun/data/worlds/toril/terrain-pack.json"));
        assert!(is_tile("https://h/KG%20Realms%20Data/World/x/assets/terrain/v2-ab/z5-0-0.ktx2.fbx"));
        assert!(!is_tile("https://h/KG%20Realms%20Data/World/x/assets/terrain/model.fbx"));
    }

    /// From manifest to cached tile, for a module's map and for a map made in KG Realms.
    #[test]
    fn caches_module_and_made_maps() {
        let dir = std::env::temp_dir().join(format!("klc-cache-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        init(dir.clone());
        let cases = [
            ("https://h/modules/kg-realms-faerun/data/worlds/toril/terrain-pack.json", "https://h/modules/kg-realms-faerun/", "assets/terrain/z5-0-0.ktx2"),
            ("https://h/KG%20Realms%20Data/World/isle/terrain-pack.json", "https://h/KG%20Realms%20Data/World/isle/", "assets/terrain/v2-ab/z5-0-0.ktx2.fbx"),
            ("https://h/vtt/KG%20Realms%20Data/World%20Tiles/game/toril/terrain-pack.json", "https://h/vtt/KG%20Realms%20Data/World%20Tiles/game/toril/", "assets/terrain/v3-cd/z5-0-0.ktx2.fbx"),
        ];
        for (manifest, base, path) in cases {
            let bytes = format!("tile of {manifest}").into_bytes();
            let tile = format!("{base}{path}");
            let pack = serde_json::json!({ "lods": [{ "tiles": [{ "path": path, "hash": sha256_hex(&bytes), "ktxBytes": bytes.len() }] }] });
            learn_manifest(manifest, pack.to_string().as_bytes());
            assert!(is_tile(&tile) && lookup(&tile).is_none());
            // The right size but the wrong bytes: never kept.
            store(&tile, &vec![b'x'; bytes.len()]);
            assert!(lookup(&tile).is_none());
            store(&tile, &bytes);
            assert_eq!(lookup(&tile).as_deref(), Some(&bytes[..]));
        }
        assert_eq!(stats().0, 3);
        let _ = fs::remove_dir_all(&dir);
    }
}
