//! `pneuma-time-scale`: the `scale` job's driver, every measure at each
//! size inside one deadline, then `timings.json`
//! (`docs/contracts/synth.md`, section 9.5). See
//! [`pneuma_synth::timing::scale`].

fn main() -> std::process::ExitCode {
    pneuma_synth::timing::scale::main()
}
