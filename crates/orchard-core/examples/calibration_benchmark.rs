fn main() {
    let report = orchard_core::benchmark::calibration_report();
    println!(
        "{}",
        serde_json::to_string_pretty(&report).expect("serialize report")
    );
    if !report.threshold_passed {
        std::process::exit(1);
    }
}
