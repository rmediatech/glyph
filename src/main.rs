// ==============================================================================
// Sovereign Glyph Engine - Primary CLI Entrypoint (`glyph`)
// Radical OJP: Thin Lifecycle Shell (<= 80 lines)
// ==============================================================================

use std::process::ExitCode;

fn main() -> ExitCode {
    let timer = sovereign_telemetry::ExecutionTimer::start();
    let config = glyph::cli::Cli::parse();
    let res = glyph::cli::Cli::execute(&config);
    let (sev, code, exit_code) = match res {
        Ok(_) => (sovereign_telemetry::Severity::Info, Some(0), ExitCode::SUCCESS),
        Err(e) => {
            eprintln!("glyph error: {}", e);
            (sovereign_telemetry::Severity::Error, Some(1), ExitCode::FAILURE)
        }
    };
    if let Ok(sst) = sovereign_telemetry::TelemetryEngine::open("glyph_telemetry.db", None, 256) {
        let ev = sovereign_telemetry::TelemetryEvent::new(
            "glyph",
            "emoji.cli",
            "local",
            "glyph-cli",
            "exec",
            "glyph cli",
            sev,
            sovereign_telemetry::RetentionTier::Ephemeral,
        )
        .with_timing(code, timer.elapsed_nanos());
        sst.record(ev);
    }
    exit_code
}
