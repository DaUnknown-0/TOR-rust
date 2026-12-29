//! The Other Roles 4.8.0 in Rust. The original is by TheOtherRolesAU (GPL-3), this port keeps its behaviour, its messages and its texts.
/// The first mod of all: from here on every other mod finds the members of The Other Roles in Rust.
pub fn load() {
    il2::own::switch_on();
    tor_data::begin();
    tor_rules::info::start();
    tor_options::start();
    tor_net::start();
    tor_play::start();
    tor_buttons::start();
    il2::hook::install_all();
    tor_modes::start();
    // the Mod Manager looks for newer versions of the port, the original has its own way
    il2::host::register_always_on(il2::math::Color::rgb(1.0, 0.21, 0.12), "DaUnknown-0", "TOR-rust", il2::version(include_str!("../../version.txt")));
    il2::log::info("Loading TOR completed!");
}
