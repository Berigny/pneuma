//! `pneuma-time-capture-wait`: one of foundation 5.11's measures, timed in a
//! process of its own (`docs/contracts/synth.md`, section 9). See
//! [`pneuma_synth::timing`] for its arguments and its line.

fn main() -> std::process::ExitCode {
    pneuma_synth::timing::main(pneuma_synth::timing::Measure::CaptureWait)
}
