//! Star stacking from the command line (the same engine as the "Star stacking" tab).
//!
//!   panostack [options] LIGHT_FRAMES_OR_FOLDER...
//!
//! The same as `panocli stack`; run `panostack --help` for the options.

fn main() {
    // Leave part of the CPU to the rest of the system (85 % of the cores).
    let _ = rayon::ThreadPoolBuilder::new().num_threads(panostitch::sys::work_threads()).build_global();
    std::process::exit(panostitch::cli::stack_main(std::env::args().skip(1).collect()));
}
