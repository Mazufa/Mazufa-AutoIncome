use std::time::Duration;
/// Bounded retry delay model; does not launch processes.
pub fn retry_delay(failures: u32) -> Option<Duration> {
    if !(1..=5).contains(&failures) { return None; }
    Some(Duration::from_secs(5 * 2_u64.pow(failures - 1)))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_retries() {
        assert_eq!(retry_delay(0), None);
        assert_eq!(retry_delay(1), Some(Duration::from_secs(5)));
        assert_eq!(retry_delay(5), Some(Duration::from_secs(80)));
        assert_eq!(retry_delay(6), None);
    }
}
