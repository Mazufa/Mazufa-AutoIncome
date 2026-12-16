//! Offline controller core.
//!
//! Evaluates synthetic/provider telemetry and models safe scheduling.
//! It does not spawn workloads, access provider accounts, or transfer funds.
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Module { GpuMining, CpuMining, AiCompute, DistributedCompute, Bandwidth, Storage }
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Estimate { pub revenue_eur_hour: f64, pub watts: f64, pub electricity_eur_kwh: f64, pub fees_eur_hour: f64, pub age_seconds: u64 }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision { Unavailable, ObserveOnly, Unprofitable, BelowMargin, Candidate }

pub fn net(e: Estimate) -> Option<f64> {
    let values = [e.revenue_eur_hour, e.watts, e.electricity_eur_kwh, e.fees_eur_hour];
    if e.age_seconds > 300 || values.iter().any(|v| !v.is_finite() || *v < 0.0) { return None; }
    let result = e.revenue_eur_hour - e.watts / 1000.0 * e.electricity_eur_kwh - e.fees_eur_hour;
    result.is_finite().then_some(result)
}
pub fn evaluate(module: Module, estimate: Estimate) -> Decision {
    match net(estimate) {
        None => Decision::Unavailable,
        Some(_) if matches!(module, Module::Storage | Module::Bandwidth) => Decision::ObserveOnly,
        Some(value) if value <= 0.0 => Decision::Unprofitable,
        Some(_) => Decision::Candidate,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RuntimeConfig {
    pub dry_run: bool, pub telemetry_max_age_seconds: u64, pub minimum_net_eur_hour: f64,
    pub max_temperature_celsius: f64, pub resume_temperature_celsius: f64, pub max_concurrent_modules: usize,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigError { ZeroTelemetryAge, InvalidMinimumMargin, InvalidTemperatureHysteresis, ZeroConcurrency, LiveModeNotSupported }
impl Default for RuntimeConfig {
    fn default() -> Self {
        Self { dry_run: true, telemetry_max_age_seconds: 300, minimum_net_eur_hour: 0.01,
            max_temperature_celsius: 80.0, resume_temperature_celsius: 70.0, max_concurrent_modules: 1 }
    }
}
impl RuntimeConfig {
    pub fn validate(self) -> Result<Self, ConfigError> {
        if self.telemetry_max_age_seconds == 0 { return Err(ConfigError::ZeroTelemetryAge); }
        if !self.minimum_net_eur_hour.is_finite() || self.minimum_net_eur_hour < 0.0 { return Err(ConfigError::InvalidMinimumMargin); }
        if !self.max_temperature_celsius.is_finite() || !self.resume_temperature_celsius.is_finite()
            || self.max_temperature_celsius <= -50.0 || self.max_temperature_celsius > 150.0
            || self.resume_temperature_celsius <= -50.0 || self.resume_temperature_celsius >= self.max_temperature_celsius {
            return Err(ConfigError::InvalidTemperatureHysteresis);
        }
        if self.max_concurrent_modules == 0 { return Err(ConfigError::ZeroConcurrency); }
        if !self.dry_run { return Err(ConfigError::LiveModeNotSupported); }
        Ok(self)
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceError { AlreadyRunning, CapacityReached }
/// In-memory reservation model; does not start or stop operating-system processes.
#[derive(Debug, Clone)]
pub struct ResourceArbiter { capacity: usize, active: BTreeSet<Module> }
impl ResourceArbiter {
    pub fn new(capacity: usize) -> Option<Self> { (capacity > 0).then_some(Self { capacity, active: BTreeSet::new() }) }
    pub fn acquire(&mut self, module: Module) -> Result<(), ResourceError> {
        if self.active.contains(&module) { return Err(ResourceError::AlreadyRunning); }
        if self.active.len() >= self.capacity { return Err(ResourceError::CapacityReached); }
        self.active.insert(module); Ok(())
    }
    pub fn release(&mut self, module: Module) -> bool { self.active.remove(&module) }
    pub fn active_count(&self) -> usize { self.active.len() }
    pub fn is_active(&self, module: Module) -> bool { self.active.contains(&module) }
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThermalSnapshot { pub temperature_celsius: f64 }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThermalState { Normal, Paused, Invalid }
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThermalGuard { pause_at: f64, resume_at: f64, paused: bool }
impl ThermalGuard {
    pub fn new(pause_at: f64, resume_at: f64) -> Option<Self> {
        if !pause_at.is_finite() || !resume_at.is_finite() || resume_at >= pause_at { return None; }
        Some(Self { pause_at, resume_at, paused: false })
    }
    pub fn update(&mut self, snapshot: ThermalSnapshot) -> ThermalState {
        let t = snapshot.temperature_celsius;
        if !t.is_finite() || !(-50.0..=150.0).contains(&t) { self.paused = true; return ThermalState::Invalid; }
        if self.paused { if t <= self.resume_at { self.paused = false; } }
        else if t >= self.pause_at { self.paused = true; }
        if self.paused { ThermalState::Paused } else { ThermalState::Normal }
    }
}
pub fn evaluate_with_policy(module: Module, estimate: Estimate, config: RuntimeConfig) -> Decision {
    let config = match config.validate() { Ok(value) => value, Err(_) => return Decision::Unavailable };
    if estimate.age_seconds > config.telemetry_max_age_seconds { return Decision::Unavailable; }
    match evaluate(module, estimate) {
        Decision::Candidate if net(estimate).is_some_and(|value| value < config.minimum_net_eur_hour) => Decision::BelowMargin,
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Estimate { Estimate { revenue_eur_hour: 0.2, watts: 858.0, electricity_eur_kwh: 0.08, fees_eur_hour: 0.01, age_seconds: 0 } }
    #[test] fn arithmetic_includes_electricity_and_fees() { assert!((net(sample()).unwrap() - 0.12136).abs() < 1e-9); }
    #[test] fn stale_data_is_rejected() { assert_eq!(net(Estimate { age_seconds: 301, ..sample() }), None); }
    #[test] fn maximum_age_boundary_is_accepted() { assert!(net(Estimate { age_seconds: 300, ..sample() }).is_some()); }
    #[test] fn nan_is_rejected() { assert_eq!(net(Estimate { watts: f64::NAN, ..sample() }), None); }
    #[test] fn infinity_is_rejected() { assert_eq!(net(Estimate { revenue_eur_hour: f64::INFINITY, ..sample() }), None); }
    #[test] fn negative_inputs_are_rejected() { assert_eq!(net(Estimate { watts: -1.0, ..sample() }), None); }
    #[test] fn bandwidth_is_observation_only() { assert_eq!(evaluate(Module::Bandwidth, sample()), Decision::ObserveOnly); }
    #[test] fn storage_is_observation_only() { assert_eq!(evaluate(Module::Storage, sample()), Decision::ObserveOnly); }
    #[test] fn loss_is_unprofitable() { assert_eq!(evaluate(Module::GpuMining, Estimate { revenue_eur_hour: 0.0, ..sample() }), Decision::Unprofitable); }
    #[test] fn default_config_is_safe() { assert!(RuntimeConfig::default().dry_run); assert!(RuntimeConfig::default().validate().is_ok()); }
    #[test] fn zero_telemetry_age_is_invalid() { assert_eq!(RuntimeConfig { telemetry_max_age_seconds: 0, ..RuntimeConfig::default() }.validate(), Err(ConfigError::ZeroTelemetryAge)); }
    #[test] fn negative_margin_is_invalid() { assert_eq!(RuntimeConfig { minimum_net_eur_hour: -1.0, ..RuntimeConfig::default() }.validate(), Err(ConfigError::InvalidMinimumMargin)); }
    #[test] fn live_mode_is_rejected() { assert_eq!(RuntimeConfig { dry_run: false, ..RuntimeConfig::default() }.validate(), Err(ConfigError::LiveModeNotSupported)); }
    #[test] fn zero_capacity_is_rejected() { assert!(ResourceArbiter::new(0).is_none()); }
    #[test] fn arbiter_enforces_capacity_and_release() {
        let mut a = ResourceArbiter::new(1).unwrap(); assert_eq!(a.acquire(Module::GpuMining), Ok(()));
        assert_eq!(a.acquire(Module::CpuMining), Err(ResourceError::CapacityReached)); assert!(a.release(Module::GpuMining));
        assert_eq!(a.acquire(Module::CpuMining), Ok(()));
    }
    #[test] fn arbiter_rejects_duplicate_reservation() {
        let mut a = ResourceArbiter::new(2).unwrap(); a.acquire(Module::GpuMining).unwrap();
        assert_eq!(a.acquire(Module::GpuMining), Err(ResourceError::AlreadyRunning));
    }
    #[test] fn thermal_guard_pauses_and_resumes_with_hysteresis() {
        let mut g = ThermalGuard::new(80.0, 70.0).unwrap();
        assert_eq!(g.update(ThermalSnapshot { temperature_celsius: 80.0 }), ThermalState::Paused);
        assert_eq!(g.update(ThermalSnapshot { temperature_celsius: 75.0 }), ThermalState::Paused);
        assert_eq!(g.update(ThermalSnapshot { temperature_celsius: 70.0 }), ThermalState::Normal);
    }
    #[test] fn invalid_temperature_fails_safe() {
        let mut g = ThermalGuard::new(80.0, 70.0).unwrap();
        assert_eq!(g.update(ThermalSnapshot { temperature_celsius: f64::NAN }), ThermalState::Invalid);
        assert_eq!(g.update(ThermalSnapshot { temperature_celsius: 75.0 }), ThermalState::Paused);
    }
    #[test] fn policy_rejects_low_margin() {
        let config = RuntimeConfig { minimum_net_eur_hour: 0.2, ..RuntimeConfig::default() };
        assert_eq!(evaluate_with_policy(Module::GpuMining, sample(), config), Decision::BelowMargin);
    }
    #[test] fn policy_rejects_stale_telemetry_using_configured_age() {
        let config = RuntimeConfig { telemetry_max_age_seconds: 10, ..RuntimeConfig::default() };
        assert_eq!(evaluate_with_policy(Module::GpuMining, Estimate { age_seconds: 11, ..sample() }, config), Decision::Unavailable);
    }
}

pub mod scheduler;
pub mod database;

pub mod report;

pub mod ledger;
pub mod recovery;
