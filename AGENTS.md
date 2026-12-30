# Open AG Patcher: разработка

Один пакет Cargo, Rust stable (edition 2024), лицензия GPL-3.0-only. Команды выполняй из корня репозитория. Комментарии к новой логике и документацию пиши по-русски, идентификаторы Rust — по-английски.

## Где искать код

| Задача | Точка входа и дополнительные правила |
|---|---|
| Запуск, команды, библиотека, работа с файлами | `src/main.rs`, `src/cli.rs`, `src/lib.rs` · [правила для Rust](src/AGENTS.md) |
| Окно, события, настройки | `src/gui/app.rs`, `src/gui/ui/mod.rs` · [правила GUI](src/gui/AGENTS.md) |
| Переводы, логи, отчёты | `src/gui/i18n.rs`, `src/log_text.rs` · [правила локализации](src/gui/i18n/AGENTS.md) |
| Интеграционные тесты, архивы и кэш | `[[test]]` в `Cargo.toml` · [общие правила тестов](test-support/AGENTS.md) |

Для изменяемого файла учитывай `AGENTS.md` от корня до его каталога. Для конкретной цели сверяйся также с её тестами:

| Модуль | Что проверяют тесты | Цель Cargo | Инструкция |
|---|---|---|---|
| `src/agy/` | Бинарный файл `antigravity` / `agy` | `agy_compat` | [CLI](test-agy/AGENTS.md) |
| `src/ide/` | `main.js` | `ide_compat` | [IDE](test-ide/AGENTS.md) |
| `src/manager/` | `language_server` и версия из `app.asar` | `manager_compat` | [Manager](test-manager/AGENTS.md) |
| `src/vscode/` | `extension.js` | `vscode_compat` | [VS Code](test-vscode/AGENTS.md) |

## Проверки по объёму изменений

- Только документация: проверь пути, ссылки, имена команд и `git diff --check`. Для уже добавленных в индекс файлов используй `git diff --cached --check`.
- Rust: запусти подходящие тесты ниже. Первая команда работает без GPUI, вторая включает окно в сборку и проверяет дополнительные модули. Обе запускают тесты библиотеки, бинарника и локальные интеграционные тесты.

```sh
cargo test --locked --no-default-features --tests -- --skip release_compatibility
cargo test --locked --tests -- --skip release_compatibility
```

- Изменения зависимостей, фич или `cfg`: дополнительно выполни `cargo check --locked --all-targets` и `cargo check --locked --no-default-features --all-targets`. Системные пакеты для Linux перечислены в шаге `Install GPUI system dependencies` в [GitHub Actions](.github/workflows/build-rust.yml).
- Обычный `cargo test` запускает и загрузки внешних релизов. Фильтр после `--` исключает эти тесты. `--offline` ограничивает только Cargo и требует заполненного кэша зависимостей. В отчёте разделяй локальные проверки, проверки релизов и ручной запуск интерфейса.

## Сборка и границы изменений

- `gui` включена по умолчанию. Сохраняй сборку без неё для CLI и Termux. При изменении сборки сравни [GitHub Actions](.github/workflows/build-rust.yml) и [GitLab CI](.gitlab-ci.yml): Windows и Linux x64/arm64, macOS universal2, Termux arm64. В GitHub Actions на Linux есть дополнительные проверки CLI.
- `build.bat`, `build.ps1`, `build.sh` по умолчанию собирают release и копируют результат в `dist/`. Сохраняй имена артефактов и окончания строк из `.gitattributes`. На Windows `build.rs` встраивает `assets/icon.ico` и версию из Cargo.
- Версию приложения меняй в рамках выпуска: согласуй `Cargo.toml`, запись пакета в `Cargo.lock` и `VERSION` в `src/constants.rs`. Пороги совместимости `MIN_*` относятся к сторонним приложениям. Сверяй их с кодом при обновлении [README](README.md).
- Перед правками проверь `git status --short`. Оставляй чужие изменения на месте. Не включай в коммит `target/`, `dist/`, кэши, скачанные приложения, резервные копии и локальные настройки. Для проверок используй временные данные; запуск с повышением прав и изменение реальных установок требуют отдельного согласования.
