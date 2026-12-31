//! Стратегии обхода DPI: перебираются автотестом до первой рабочей.
//!
//! Внимание: маппинг флагов сверять с актуальным `byedpi --help`.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DesyncMode {
    /// Разрез ClientHello на заданных позициях.
    Split,
    /// Отправка частей вразнобой.
    Disorder,
    /// Фейковые пакеты перед настоящим ClientHello.
    Fake,
    /// Данные во внеполосном сегменте TCP.
    Oob,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StrategyProfile {
    pub name: String,
    pub mode: DesyncMode,
    pub split_positions: Vec<u16>,
    pub ttl: Option<u8>,
    pub fake_packets: bool,
}

impl StrategyProfile {
    /// Аргументы CLI byedpi для этой стратегии.
    pub fn byedpi_args(&self) -> Vec<String> {
        let mut args = Vec::new();
        match self.mode {
            DesyncMode::Split => args.push("--split".to_owned()),
            DesyncMode::Disorder => args.push("--disorder".to_owned()),
            DesyncMode::Fake => args.push("--fake".to_owned()),
            DesyncMode::Oob => args.push("--oob".to_owned()),
        }
        if !self.split_positions.is_empty() {
            let pos: Vec<String> = self.split_positions.iter().map(|p| p.to_string()).collect();
            args.push(pos.join(","));
        }
        if let Some(ttl) = self.ttl {
            args.push("--ttl".to_owned());
            args.push(ttl.to_string());
        }
        args
    }
}

fn profile(name: &str, mode: DesyncMode, positions: Vec<u16>) -> StrategyProfile {
    StrategyProfile {
        name: name.to_owned(),
        mode,
        split_positions: positions,
        ttl: Some(8),
        fake_packets: true,
    }
}

/// Пресеты для автотеста: перебираются по порядку до первого рабочего.
pub fn default_profiles() -> Vec<StrategyProfile> {
    use DesyncMode::*;
    vec![
        profile("split-3", Split, vec![3]),
        profile("split-10", Split, vec![10]),
        profile("disorder", Disorder, vec![1, 3]),
        profile("fake-ttl", Fake, vec![1]),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn args_include_split_positions() {
        let p = profile("split-3", DesyncMode::Split, vec![3]);
        let args = p.byedpi_args();
        assert!(args.contains(&"--split".to_owned()));
        assert!(args.contains(&"3".to_owned()));
    }
}

