//! Конфигурация локального прокси (byedpi).

use crate::strategy::{default_profiles, StrategyProfile};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProxyConfig {
    pub listen_ip: String,
    pub listen_port: u16,
    pub strategy: StrategyProfile,
}

impl Default for ProxyConfig {
    fn default() -> Self {
        Self {
            listen_ip: "127.0.0.1".to_owned(),
            listen_port: 1080,
            strategy: default_profiles()[0].clone(),
        }
    }
}

impl ProxyConfig {
    /// Полный набор аргументов CLI для запуска byedpi.
    pub fn byedpi_args(&self) -> Vec<String> {
        let mut args = vec![
            "-i".to_owned(),
            self.listen_ip.clone(),
            "-p".to_owned(),
            self.listen_port.to_string(),
        ];
        args.extend(self.strategy.byedpi_args());
        args
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_roundtrip() {
        let cfg = ProxyConfig::default();
        let json = serde_json::to_string(&cfg).unwrap();
        let back: ProxyConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(back.listen_port, 1080);
        assert_eq!(back.strategy.name, cfg.strategy.name);
    }
}

