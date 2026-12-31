//! Запуск и управление процессом byedpi (ciadpi).

use std::io;
use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command};
use std::time::Duration;

/// Запускает byedpi и следит за готовностью порта.
pub struct ProxyManager {
    pub binary_path: String,
}

impl ProxyManager {
    pub fn new(binary_path: impl Into<String>) -> Self {
        Self {
            binary_path: binary_path.into(),
        }
    }

    /// Запускает byedpi с указанными аргументами CLI.
    pub fn spawn(&self, args: &[String]) -> io::Result<Child> {
        Command::new(&self.binary_path).args(args).spawn()
    }

    /// Подбирает свободный TCP-порт на localhost.
    pub fn free_port() -> io::Result<u16> {
        let listener = TcpListener::bind(("127.0.0.1", 0))?;
        Ok(listener.local_addr()?.port())
    }

    /// Ждёт, пока `addr:port` начнёт принимать соединения.
    pub fn wait_port(addr: &str, port: u16, timeout: Duration) -> io::Result<bool> {
        let deadline = std::time::Instant::now() + timeout;
        while std::time::Instant::now() < deadline {
            if TcpStream::connect((addr, port)).is_ok() {
                return Ok(true);
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        Ok(false)
    }
}

