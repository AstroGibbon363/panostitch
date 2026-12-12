//! PanoStitch on the command line: panoramas, stacking, combining, post-processing
//! and timelapses without a window. Run `panocli --help`.

fn main() {
    // Leave part of the CPU to the rest of the system (85 % of the cores).
    let _ = rayon::ThreadPoolBuilder::new().num_threads(panostitch::sys::work_threads()).build_global();
    std::process::exit(panostitch::cli::main(std::env::args().skip(1).collect()));
}
