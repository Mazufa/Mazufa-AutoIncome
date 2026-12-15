use crate::{evaluate_with_policy, Decision, Estimate, Module, RuntimeConfig};
use std::time::Duration;
use tokio::sync::watch;
pub const MODULES: [Module; 6] = [Module::GpuMining, Module::CpuMining, Module::AiCompute, Module::DistributedCompute, Module::Bandwidth, Module::Storage];
pub trait TelemetrySource: Send + Sync {
    fn estimate(&self, module: Module) -> Option<Estimate>;
}
pub fn cycle(source: &dyn TelemetrySource, config: RuntimeConfig) -> Vec<(Module, Decision)> {
    MODULES.into_iter().map(|m| (m, source.estimate(m).map_or(Decision::Unavailable, |e| evaluate_with_policy(m,e,config)))).collect()
}
pub async fn run(source: &dyn TelemetrySource, config: RuntimeConfig, period: Duration, mut stop: watch::Receiver<bool>, output: watch::Sender<Vec<(Module, Decision)>>) -> Result<(), &'static str> {
    config.validate().map_err(|_| "invalid configuration")?;
    if period.is_zero() { return Err("zero interval"); }
    let mut timer = tokio::time::interval(period);
    timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    loop {
        if *stop.borrow() { return Ok(()); }
        tokio::select! {
            biased;
            changed = stop.changed() => { if changed.is_err() { return Ok(()); } }
            _ = timer.tick() => { output.send_replace(cycle(source, config)); }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    struct Empty;
    impl TelemetrySource for Empty { fn estimate(&self, _: Module) -> Option<Estimate> { None } }
    #[test] fn missing_data_is_unavailable() { assert_eq!(cycle(&Empty,RuntimeConfig::default()), MODULES.map(|m|(m,Decision::Unavailable)).to_vec()); }
    #[tokio::test] async fn cancelled_scheduler_returns() {
        let (_tx,rx)=watch::channel(true);
        let (out,_)=watch::channel(vec![]);
        assert!(run(&Empty,RuntimeConfig::default(),Duration::from_secs(1),rx,out).await.is_ok());
    }
}
