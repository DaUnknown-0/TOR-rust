//! Effects.Lerp of the game, without a coroutine: `f` gets 0 at once, then every frame how far it is, and 1 at the end.
use game::*;
use il2::prelude::*;

struct Run { owner: Held<UObject>, at: f32, duration: f32, f: Box<dyn FnMut(f32)> }
static RUNS: MainCell<RefCell<Vec<Run>>> = MainCell::new(RefCell::new(Vec::new()));

/// `owner.StartCoroutine(Effects.Lerp(duration, f))`: ends with its owner.
pub fn lerp(owner: impl Is<UObject>, duration: f32, mut f: impl FnMut(f32) + 'static) {
    if duration <= 0.0 { return f(1.0); }
    f(0.0);
    let o = Held::new(UObject::NULL);
    o.set(owner.up());
    RUNS.borrow_mut().push(Run { owner: o, at: 0.0, duration, f: Box::new(f) });
}
every_frame! { TICK; while { !RUNS.borrow().is_empty() } {
    let dt = engine::delta_time();
    // taken out while they run: one may start another
    let mut runs = RUNS.take();
    runs.retain_mut(|r| {
        if !r.owner.get().alive() { return false; }
        r.at += dt;
        let done = r.at >= r.duration;
        // a mistake ends this one alone, like an exception ends a coroutine
        guard(|| (r.f)(if done { 1.0 } else { r.at / r.duration })).is_ok() && !done
    });
    runs.append(&mut RUNS.borrow_mut());
    *RUNS.borrow_mut() = runs;
} }
