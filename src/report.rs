use crate::{Decision, Module};
/// Plain text observation report; never treats candidates as realized revenue.
pub fn observation_report(rows: &[(Module, Decision)]) -> String {
    let mut report = String::from("Mazufa AutoIncome — dry-run observations\nRealized revenue: unavailable\n");
    for (module, decision) in rows {
        report.push_str(&format!("{module:?}: {decision:?}\n"));
    }
    report
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn report_distinguishes_candidates_from_revenue() {
        let report = observation_report(&[(Module::GpuMining, Decision::Candidate)]);
        assert!(report.contains("Realized revenue: unavailable"));
        assert!(report.contains("GpuMining: Candidate"));
    }
}
