//! Автотест стратегий: перебирает профили до первого рабочего.

use std::io;
use std::time::Duration;

use crate::proxy::ProxyManager;
use crate::strategy::StrategyProfile;

/// Результат проверки одной стратегии.
#[derive(Debug, Clone)]
pub struct ProbeOutcome {
    pub profile: StrategyProfile,
    /// HTTP-статус пробного запроса, если соединение удалось.
    pub status: Option<u16>,
    /// Сообщение об ошибке, если стратегия не проверялась.
    pub error: Option<String>,
    /// Полное время проверки, мс.
    pub latency_ms: u128,
}

impl ProbeOutcome {
    /// Стратегия считается рабочей, если прокси ответил любым HTTP-статусом.
    pub fn is_working(&self) -> bool {
        self.status.is_some()
    }
}

/// Пробный HTTP-запрос через SOCKS-прокси byedpi.
pub fn probe(proxy_addr: &str, url: &str, timeout: Duration) -> Result<u16, Box<dyn std::error::Error>> {
    let proxy = ureq::Proxy::new(proxy_addr)?;
    let agent = ureq::AgentBuilder::new()
        .proxy(proxy)
        .timeout(timeout)
        .build();
    Ok(agent.get(url).call()?.status())
}

/// Проверяет профили по порядку, возвращает первый рабочий результат.
pub fn first_working(
    binary_path: &str,
    profiles: &[StrategyProfile],
    probe_url: &str,
    timeout: Duration,
) -> Option<ProbeOutcome> {
    profiles
        .iter()
        .map(|profile| probe_profile(binary_path, profile, probe_url, timeout))
        .find(|outcome| outcome.is_working())
}

fn probe_profile(binary_path: &str, profile: &StrategyProfile, probe_url: &str, timeout: Duration) -> ProbeOutcome {
    let started = std::time::Instant::now();
    let port = match ProxyManager::free_port() {
        Ok(p) => p,
        Err(e) => return outcome(profile, None, started, e.to_string()),
    };

    let mut args = vec![
        "-i".to_owned(),
        "127.0.0.1".to_owned(),
        "-p".to_owned(),
        port.to_string(),
    ];
    args.extend(profile.byedpi_args());

    let mut child = match ProxyManager::new(binary_path).spawn(&args) {
        Ok(c) => c,
        Err(e) => return outcome(profile, None, started, e.to_string()),
    };

    // Даём процессу подняться и проверяем порт.
    let up = ProxyManager::wait_port("127.0.0.1", port, timeout);
    let status = if up.unwrap_or(false) {
        probe(&proxy_addr(port), probe_url, timeout).ok()
    } else {
        None
    };

    let _ = child.kill();
    let _ = child.wait();
    outcome(profile, status, started, String::new())
}

fn proxy_addr(port: u16) -> String {
    format!("socks5://127.0.0.1:{}", port)
}

fn outcome(profile: &StrategyProfile, status: Option<u16>, started: std::time::Instant, error: String) -> ProbeOutcome {
    let error = if error.is_empty() { None } else { Some(error) };
    ProbeOutcome {
        profile: profile.clone(),
        status,
        latency_ms: started.elapsed().as_millis(),
        error,
    }
}
