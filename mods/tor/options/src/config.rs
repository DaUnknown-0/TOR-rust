//! The config file of The Other Roles. Its entries are real ones of BepInEx: the mods read and write them as well.
use tor_rules::prelude::*;
use il2::thunk;
use std::collections::HashMap;

fn plugin() -> TheOtherRolesPlugin { d::TheOtherRolesPlugin::Instance.get() }
/// Config.Bind(section, key, number)
pub fn int(section: &str, key: &str, default: i32) -> Managed { thunk!("call|TorRust.Box|BindInt|System.Object,string,string,int" => Managed, &plugin().0 => &Managed, Str::new(section) => Str, Str::new(key) => Str, default => i32) }
pub fn text(section: &str, key: &str, default: &str) -> Managed { thunk!("call|TorRust.Box|BindText|System.Object,string,string,string" => Managed, &plugin().0 => &Managed, Str::new(section) => Str, Str::new(key) => Str, Str::new(default) => Str) }
pub fn flag(section: &str, key: &str, default: bool) -> Managed { thunk!("call|TorRust.Box|BindFlag|System.Object,string,string,bool" => Managed, &plugin().0 => &Managed, Str::new(section) => Str, Str::new(key) => Str, default => bool) }
pub fn port(section: &str, key: &str, default: i32) -> Managed { thunk!("call|TorRust.Box|BindPort|System.Object,string,string,int" => Managed, &plugin().0 => &Managed, Str::new(section) => Str, Str::new(key) => Str, default => i32) }

pub fn int_of(e: &Managed) -> i32 { thunk!("get|BepInEx.Configuration.ConfigEntry{int}|Value" => i32, e => &Managed) }
pub fn set_int(e: &Managed, v: i32) { thunk!("set|BepInEx.Configuration.ConfigEntry{int}|Value" => (), e => &Managed, v => i32) }
pub fn text_of(e: &Managed) -> Str { thunk!("get|BepInEx.Configuration.ConfigEntry{string}|Value" => Str, e => &Managed) }
pub fn set_text(e: &Managed, v: &str) { thunk!("set|BepInEx.Configuration.ConfigEntry{string}|Value" => (), e => &Managed, Str::new(v) => Str) }
pub fn flag_of(e: &Managed) -> bool { thunk!("get|BepInEx.Configuration.ConfigEntry{bool}|Value" => bool, e => &Managed) }
pub fn set_flag(e: &Managed, v: bool) { thunk!("set|BepInEx.Configuration.ConfigEntry{bool}|Value" => (), e => &Managed, v => bool) }
pub fn port_of(e: &Managed) -> u16 { thunk!("get|BepInEx.Configuration.ConfigEntry{ushort}|Value" => u16, e => &Managed) }

/// `f` with one write of the file at its end instead of one after every value.
pub fn saved_once(f: impl FnOnce()) {
    let c = thunk!("get|BepInEx.Unity.IL2CPP.BasePlugin|Config" => Managed, &plugin().0 => &Managed);
    let save = thunk!("get|BepInEx.Configuration.ConfigFile|SaveOnConfigSet" => bool, &c => &Managed);
    let set = |on: bool| thunk!("set|BepInEx.Configuration.ConfigFile|SaveOnConfigSet" => (), &c => &Managed, on => bool);
    set(false);
    let r = guard(f);
    set(save);
    if save { thunk!("call|BepInEx.Configuration.ConfigFile|Save|" => (), &c => &Managed); }
    if let Err(e) = r { panic!("{e}") }
}
/// The entries of a preset that were made before: BepInEx looks for them again and again otherwise.
static MADE: MainCell<RefCell<Option<HashMap<(i32, i32), Managed>>>> = MainCell::new(RefCell::new(None));
/// The entry of the option `id` in the preset that is chosen now.
pub fn option(id: i32, default: i32) -> Managed {
    let preset = d::CustomOption::preset.get();
    if let Some(e) = MADE.borrow().as_ref().and_then(|m| m.get(&(preset, id))) { return e.clone(); }
    let e = int(&format!("Preset{preset}"), &id.to_string(), default);
    MADE.borrow_mut().get_or_insert_default().insert((preset, id), e.clone());
    e
}

const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
/// Convert.ToBase64String
pub fn base64(data: &[u8]) -> String {
    let mut s = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 { s.push(if i <= c.len() { LETTERS[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' }); }
    }
    s
}
/// Convert.FromBase64String, None for what is none
pub fn from_base64(s: &str) -> Option<Vec<u8>> {
    let t: Vec<u8> = s.bytes().filter(|b| !matches!(b, b' ' | b'\t' | b'\r' | b'\n')).collect();
    if t.len() % 4 != 0 { return None; }
    let end = t.iter().rev().take_while(|b| **b == b'=').count();
    if end > 2 { return None; }
    let mut out = Vec::with_capacity(t.len() / 4 * 3);
    let (mut n, mut bits) = (0u32, 0);
    for b in &t[..t.len() - end] {
        n = n << 6 | LETTERS.iter().position(|l| l == b)? as u32;
        bits += 6;
        if bits >= 8 { bits -= 8; out.push((n >> bits) as u8); n &= (1 << bits) - 1; }
    }
    Some(out)
}
/// Version.Parse: two to four numbers. A part that is not there counts less than 0.
pub fn version(s: &str) -> Option<[i32; 4]> {
    let mut v = [-1; 4];
    let parts: Vec<&str> = s.trim().split('.').collect();
    if !(2..=4).contains(&parts.len()) { return None; }
    for (to, p) in v.iter_mut().zip(parts) { *to = p.trim().parse().ok().filter(|n| *n >= 0)?; }
    Some(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn letters() {
        for (a, b) in [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foobar", "Zm9vYmFy")] { assert_eq!(base64(a.as_bytes()), b); assert_eq!(from_base64(b).unwrap(), a.as_bytes()); }
        let all: Vec<u8> = (0..=255).collect();
        assert_eq!(from_base64(&base64(&all)).unwrap(), all);
        for bad in ["abc", "ab=c", "a===", "ab!d"] { assert!(from_base64(bad).is_none(), "{bad}"); }
    }
    #[test]
    fn versions() {
        assert_eq!(version("4.8.0"), Some([4, 8, 0, -1]));
        assert!(version("4.8.0") < version("4.8.0.1") && version("4.5.9") < version("4.6.0"));
        assert_eq!((version("4"), version("a.b"), version("1.-2")), (None, None, None));
    }
}
