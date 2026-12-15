use mazufa_autoincome::{evaluate,net,Estimate,Module};
fn main() {
    println!("Mazufa AutoIncome: OFFLINE DEMO; no workloads started");
    let e = Estimate { revenue_eur_hour: 0.2, watts: 858.0, electricity_eur_kwh: 0.08, fees_eur_hour: 0.01, age_seconds: 0 };
    println!("Illustrative hourly net EUR: {:?}; decision: {:?}",net(e),evaluate(Module::GpuMining,e));
}
