//! The outlines of players and vents.
use tor_rules::prelude::*;

static IDS: MainCell<Cell<Option<[i32; 3]>>> = MainCell::new(Cell::new(None));
/// _Outline, _OutlineColor, _AddColor
pub fn ids() -> [i32; 3] {
    IDS.get().unwrap_or_else(|| {
        let ids = ["_Outline", "_OutlineColor", "_AddColor"].map(Shader::PropertyToID);
        IDS.set(Some(ids));
        ids
    })
}
/// An outline in this colour or none. Written only when it changes.
pub fn outline(m: Material, with: Option<Color>) {
    let [on, color, _] = ids();
    let want = if with.is_some() { 1.0 } else { 0.0 };
    if m.GetFloat_Int32(on) != want { m.SetFloat_Int32_Single(on, want); }
    if let Some(c) = with { if m.GetColor_Int32(color) != c { m.SetColor_Int32_Color(color, c); } }
}
/// target.cosmetics?.currentBodySprite?.BodySprite
pub fn body(p: PlayerControl) -> Option<SpriteRenderer> {
    let c = p.live()?.cosmetics();
    if c.is_null() || c.currentBodySprite().is_null() { return None; }
    c.currentBodySprite().BodySprite().live()
}
