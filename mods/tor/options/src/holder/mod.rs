//! CustomOptionHolder.Load: every setting of The Other Roles.
mod table;
use crate::option;
use tor_rules::prelude::*;
use tor::CustomOption_CustomOptionType as Kind;

/// Var, id, page, colour of the name, name, choices, the option above it, header, heading
pub struct Row(&'static Var<CustomOption>, i32, Kind, Colour, &'static str, Pick, Parent, bool, &'static str);
unsafe impl Sync for Row {}
#[derive(Clone, Copy)]
enum Colour { Plain, Yellow, Red, Green, Gray, Tan, Crew, Of(&'static Var<Color>) }
#[derive(Clone, Copy)]
enum Pick { Rates, Amount, Presets, Switch(bool), /** default, smallest, largest, step */ Num(f32, f32, f32, f32), Texts(&'static [&'static str]) }
#[derive(Clone, Copy)]
enum Parent { NONE, Under(&'static Var<CustomOption>), /** shown while the option above is off */ Unless(&'static Var<CustomOption>) }

const TAN: f32 = 204.0 / 255.0;
fn make(r: &Row) {
    let Row(to, id, kind, colour, name, pick, parent, header, heading) = r;
    let paint = |c: Color| Str::new(&cs(c, name));
    let name = match *colour {
        Colour::Plain => Str::new(name), Colour::Yellow => paint(YELLOW), Colour::Red => paint(Color::new(1.0, 0.0, 0.0, 1.0)), Colour::Green => paint(Color::new(0.0, 1.0, 0.0, 1.0)),
        Colour::Gray => paint(GRAY), Colour::Tan => paint(Color::new(TAN, TAN, 0.0, 1.0)), Colour::Crew => paint(Palette::CrewmateBlue()), Colour::Of(c) => paint(c.get()),
    };
    let (above, inverted) = match parent { Parent::NONE => (CustomOption::NULL, false), Parent::Under(p) => (p.get(), false), Parent::Unless(p) => (p.get(), true) };
    let (id, kind, header, heading, none) = (*id, *kind, *header, Str::new(heading), Managed::NULL);
    to.set(match *pick {
        Pick::Switch(on) => option::create_switch(id, kind, name, on, above, header, none, heading, inverted),
        Pick::Num(default, min, max, step) => option::create_number(id, kind, name, default, min, max, step, above, header, none, heading, inverted),
        _ => {
            let list = match *pick { Pick::Rates => o::rates.get(), Pick::Amount => o::ratesModifier.get(), Pick::Presets => o::presets.get(), Pick::Texts(t) => texts(t), _ => unreachable!() };
            option::create_choice(id, kind, name, list, above, header, none, heading, inverted)
        }
    });
}
/// The map of the two modes without roles is the map of the game.
extern "C" fn map_changed(which: usize) {
    // called from outside: an error may not leave this function
    step!("map of the mode", {
        let at = if which == 0 { &o::hideNSeekMap } else { &o::propHuntMap }.pick();
        GameOptionsManager::Instance().currentNormalGameOptions().set_MapId(if at >= 3 { at + 1 } else { at } as u8);
    });
}
own_fn! { pub fn load = call tor::CustomOptionHolder::M_Load; () {
    d::CustomOption::vanillaSettings.set(crate::config::text("Preset0", "VanillaOptions", ""));
    let special = EventUtility::canBeEnabled() || EventUtility::isEnabled(); // the first week of April
    crate::config::saved_once(|| for r in &table::ROWS {
        match r.1 { 10423 if !EventUtility::canBeEnabled() => continue, 10424..=10426 if !special => continue, _ => make(r) }
    });
    for (i, x) in [&o::hideNSeekMap, &o::propHuntMap].iter().enumerate() { CustomOptionBody::of(&x.get()).onChange.set(il2::host::action(map_changed, i)); }
    let blocked = o::blockedRolePairings.get();
    for (a, b) in [(RoleId::Vampire, RoleId::Warlock), (RoleId::Spy, RoleId::Mini), (RoleId::Vulture, RoleId::Cleaner)] {
        for (x, y) in [(a, b), (b, a)] { blocked.set(&(x.0 as u8), &Array_u8::of(&[y.0 as u8])); }
    }
} }
// CustomOptionHolder.cs: a text in a colour
own_fn! { pub fn paint = call tor::CustomOptionHolder::M_cs; (c: Color, s: Str) -> Str { Str::new(&cs(c, s)) } }
own_fn! { pub fn isMapSelectionOption = call tor::CustomOptionHolder::M_isMapSelectionOption; (option: CustomOption) -> bool { option::same(&option, &o::propHuntMap) && option::same(&option, &o::hideNSeekMap) } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers_are_unique() {
        let mut ids: Vec<i32> = table::ROWS.iter().map(|r| r.1).collect();
        ids.sort();
        let n = ids.len();
        ids.dedup();
        assert_eq!((n, ids.len()), (341, 341));
        let is_default = |r: &&Row| matches!(r.5, Pick::Num(d, min, max, step) if { let mut s = min; let mut hit = false; while s <= max { hit |= s == d; s += step; } !hit });
        assert_eq!(table::ROWS.iter().filter(is_default).map(|r| r.1).collect::<Vec<_>>(), Vec::<i32>::new(), "the default is one of the choices");
    }
}
