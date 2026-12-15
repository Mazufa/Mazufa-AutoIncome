//! Offline profitability core. Never launches workloads or transfers funds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Module { GpuMining, CpuMining, AiCompute, DistributedCompute, Bandwidth, Storage }
#[derive(Debug, Clone, Copy)]
pub struct Estimate { pub revenue_eur_hour: f64, pub watts: f64, pub electricity_eur_kwh: f64, pub fees_eur_hour: f64, pub age_seconds: u64 }
pub fn net(e: Estimate) -> Option<f64> {
    let values = [e.revenue_eur_hour,e.watts,e.electricity_eur_kwh,e.fees_eur_hour];
    if e.age_seconds > 300 || values.iter().any(|v| !v.is_finite() || *v < 0.0) { return None; }
    let n = e.revenue_eur_hour - e.watts / 1000.0 * e.electricity_eur_kwh - e.fees_eur_hour;
    n.is_finite().then_some(n)
}
#[derive(Debug, PartialEq, Eq)]
pub enum Decision { Unavailable, ObserveOnly, Unprofitable, Candidate }
pub fn evaluate(module: Module, estimate: Estimate) -> Decision {
    match net(estimate) {
        None => Decision::Unavailable,
        Some(_) if matches!(module, Module::Storage | Module::Bandwidth) => Decision::ObserveOnly,
        Some(n) if n <= 0.0 => Decision::Unprofitable,
        Some(_) => Decision::Candidate,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Estimate { Estimate { revenue_eur_hour: 0.2, watts: 858.0, electricity_eur_kwh: 0.08, fees_eur_hour: 0.01, age_seconds: 0 } }
    #[test] fn arithmetic() { assert!((net(sample()).unwrap()-0.12136).abs()<1e-9); }
    #[test] fn stale() { assert_eq!(net(Estimate { age_seconds: 301, ..sample() }),None); }
    #[test] fn invalid() { assert_eq!(net(Estimate { watts: f64::NAN, ..sample() }),None); }
    #[test] fn storage_observe() { assert_eq!(evaluate(Module::Storage,sample()),Decision::ObserveOnly); }
    #[test] fn loss() { assert_eq!(evaluate(Module::GpuMining,Estimate { revenue_eur_hour: 0.0, ..sample() }),Decision::Unprofitable); }
}
