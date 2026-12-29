//! The pictures and sounds of The Other Roles. They lie in one file beside the DLLs, `TheOtherRoles.pack` (tools/torpack.py), not in the code:
//! 4 bytes "TORP", u32 count, per file u32 offset, u32 length, u16 length of the name and the name (`Trap.png`, `PortalAnimation/portal_01.png`), then the files.
use game::*;
use il2::prelude::*;
use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom};

type Index = HashMap<String, (u32, u32)>;
static PACK: MainCell<RefCell<Option<(std::fs::File, Index)>>> = MainCell::new(RefCell::new(None));
static MADE: MainCell<RefCell<Option<HashMap<(String, u32), Held<Sprite>>>>> = MainCell::new(RefCell::new(None));

fn index(f: &mut std::fs::File) -> std::io::Result<Index> {
    let mut b = [0u8; 8];
    f.read_exact(&mut b)?;
    if &b[..4] != b"TORP" { return Err(std::io::Error::other("not a pack")); }
    let mut all = Index::new();
    for _ in 0..u32::from_le_bytes(b[4..].try_into().unwrap()) {
        let mut h = [0u8; 10];
        f.read_exact(&mut h)?;
        let at = |i: usize| u32::from_le_bytes(h[i..i + 4].try_into().unwrap());
        let mut n = vec![0u8; u16::from_le_bytes([h[8], h[9]]) as usize];
        f.read_exact(&mut n)?;
        all.insert(String::from_utf8_lossy(&n).into_owned(), (at(0), at(4)));
    }
    Ok(all)
}
fn opened(pack: &mut Option<(std::fs::File, Index)>) -> Option<&mut (std::fs::File, Index)> {
    if pack.is_none() {
        let path = il2::host::path(il2::host::Dir::Plugins).join("TheOtherRoles.pack");
        match std::fs::File::open(&path).and_then(|mut f| index(&mut f).map(|i| (f, i))) { Ok(p) => *pack = Some(p), Err(e) => il2::warning!("TheOtherRoles.pack: {e}") }
    }
    pack.as_mut()
}
/// GetManifestResourceNames: the names that start with `folder`, sorted.
pub fn names(folder: &str) -> Vec<String> {
    let mut all: Vec<String> = opened(&mut PACK.borrow_mut()).map_or(vec![], |(_, i)| i.keys().filter(|n| n.starts_with(folder)).cloned().collect());
    all.sort();
    all
}
/// GetManifestResourceStream("TheOtherRoles.Resources." + name), with `/` between folder and file. None: there is no such file.
pub fn bytes_of(name: &str) -> Option<Vec<u8>> {
    let mut pack = PACK.borrow_mut();
    let (f, i) = opened(&mut pack)?;
    let &(at, len) = i.get(name)?;
    let mut v = vec![0u8; len as usize];
    f.seek(SeekFrom::Start(at as u64)).and_then(|_| f.read_exact(&mut v)).ok()?;
    if name.starts_with("HorseHats") { v.reverse(); }
    Some(v)
}
/// `TheOtherRoles.Resources.PortalAnimation.portal_01.png` in .NET is `PortalAnimation/portal_01.png` in the pack.
fn in_pack(resource: &str) -> Option<String> {
    let want = resource.strip_prefix("TheOtherRoles.Resources.")?;
    let mut pack = PACK.borrow_mut();
    let (_, i) = opened(&mut pack)?;
    if i.contains_key(want) { return Some(want.into()); }
    i.keys().find(|k| k.len() == want.len() && k.replace('/', ".") == want).cloned()
}
// For the other mods, with the name of .NET
il2::own_fn! { fn loadSpriteFromResources = call tor::Helpers::M_loadSpriteFromResources; (path: Str, pixelsPerUnit: f32, cache: bool) -> Sprite {
    let path = path.to_string();
    let Some(name) = in_pack(&path) else { il2::warning!("Error loading sprite from path: {path}"); return Sprite::NULL; };
    if cache { load(&name, pixelsPerUnit) } else { bytes_of(&name).map_or(Sprite::NULL, |b| game::sprite(&b, pixelsPerUnit)) }
} }
/// Helpers.loadSpriteFromResources: one sprite per file and size, however often it is asked for.
pub fn load(name: &str, pixels_per_unit: f32) -> Sprite {
    let mut made = MADE.borrow_mut();
    let made = made.get_or_insert_default();
    let key = (name.to_string(), pixels_per_unit.to_bits());
    if let Some(s) = made.get(&key) { if s.get().alive() { return s.get(); } }
    let Some(b) = bytes_of(name) else { il2::warning!("Error loading sprite from path: {name}"); return Sprite::NULL; };
    let s = game::sprite(&b, pixels_per_unit);
    made.entry(key).or_insert_with(|| Held::new(Sprite::NULL)).set(s);
    s
}
