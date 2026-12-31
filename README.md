# ytclient

YouTube-клиент на Android со встроенным обходом DPI (byedpi).

## Структура

- `crates/core` — Rust-ядро: Piped API, конфиг прокси, стратегии обхода
- `scripts/build_byedpi.sh` — кросс-компиляция byedpi под Android через NDK
- `docs/architecture.md` — архитектура приложения

## Сборка ядра (хост)

```sh
cd ytclient && cargo test
```

## Сборка byedpi под Android

```sh
NDK=/path/to/android-ndk ./scripts/build_byedpi.sh
```

## Дорожная карта

1. Rust-ядро (API-клиент, конфиг, стратегии) — в работе
2. Android-обёртка: UI на Compose, запуск byedpi как дочернего процесса
3. Автотест стратегий при первом запуске, шаринг профилей провайдеров

