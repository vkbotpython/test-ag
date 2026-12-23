# Инструкция для ИИ-агента: `test-agy` и бинарный патч CLI

## 1. Что это

`test-agy/` проверяет, что бинарный патч
`src/agy/patcher.rs` + `src/utils/literal.rs` находится во **всех официальных билдах**
последнего релиза `google-antigravity/antigravity-cli` (linux/mac/windows × x64/arm64).

Метод перенесён из `ag-unblock-rs` (kilobyt1/ag-unblock-rs): вместо набора
архитектурно-зависимых machine-code гейтов (`CLI_GATE_X64`, `CLI_GATE_ARM64*`)
патчер заменяет 10-байтовый литерал protobuf `ineligible` → `inexigible`.
Длины равны, смещения и размер файла не меняются, патч работает на любой ОС
и архитектуре. Google может переименовать литерал — тест ловит этот момент.

Файлы:
- `test-agy/cli_releases.rs` — Rust integration test (`[[test]] name = "agy_compat"`
  в `Cargo.toml`), использует `test-support/mod.rs`.
- `test-agy/AGENTS.md` — эта инструкция.

## 2. Как запускать

```bash
# только офлайн-тесты литерала (без сети)
cargo test --test agy_compat -- --skip cli_release_compatibility

# полный тест с загрузкой всех релизов CLI (~800 МБ)
cargo test --test agy_compat

# отдельный тест
cargo test --test agy_compat status_detection
```

Переменные окружения:
- `AGY_RELEASE_TAG` — проверить конкретный тег вместо `latest` (например `1.6.0`).
- `AGY_TEST_CACHE` — каталог кэша архивов (без него каждый прогон качает ~800 МБ).
- `GITHUB_TOKEN` — при rate limit GitHub API.

Скачанные бинари/кэш **не коммитить**. Оригиналы скачанных файлов тест не трогает —
патч проверяется на временных копиях.

## 3. Как устроен патч

- `literal::OLD = b"ineligible"`, `literal::NEW = b"inexigible"` — оба по 10 байт.
- `count_subslice(data, needle)` / `offsets_of(data, needle)` — поиск всех
  неперекрывающихся вхождений; `replace_subslice(&mut data, old, new)` возвращает
  `Result<usize, String>` и используется для патча и отката `NEW → OLD`.
- `status_of_data(data)` / `get_status(path)`:
  - `patched` — есть `inexigible`, нет `ineligible`;
  - `unpatched` — есть `ineligible` (в том числе вместе с `inexigible`, тогда
    патчатся оставшиеся вхождения);
  - `unknown` — ни одного литерала (неподдерживаемая версия), патч отказывается писать.
- `LiteralGate { orig, fix, desc }` (`literal::GATE`) совместим с
  `apply_patches_to_data(&mut data, &[(offset, &GATE)])` из `src/utils/atomic.rs`:
  валидация проверяет смещения, границы и неизменность размера.
- Бэкап `<path>.agybak` создаётся только из 100% чистого файла (`NEW` отсутствует),
  чтобы не затереть оригинал. Откат возможен и без бэкапа — побайтово `NEW → OLD`.

## 4. Тест упал с `ineligible literal not found` — что делать

Это значит, что в новой сборке литерал переименован. Алгоритм:

1. Скачай проблемный бинарь из релиза, распакуй (`antigravity` / `antigravity.exe`).
2. Найди в нём строки вида `ineligible`, `ineligibleTiers`, `ineligibleReason` —
   чтобы понять новый токен, который гейт использует вместо `ineligible`.
3. Убедись, что замена нового токена на такой же по длине не ломает размер файла.
4. Обнови `OLD`/`NEW` в `src/utils/literal.rs`, сохранив совместимость
   со старым литералом (поддержи несколько вариантов, если нужно).
5. Прогони тест по всем билдам с `AGY_TEST_CACHE`; обнови `README.md`.

## 5. Ловушки

- Не меняй длину литералов: `apply_patches_to_data()` откажет в патче, если
  `fix.len() != orig.len()` — это защита от сдвига всех последующих смещений.
- Тесты используют обычные Rust-крейты из `[dependencies]`/`[dev-dependencies]`;
  `capstone`/другие пакеты можно ставить локально для исследования, но не в
  зависимости проекта.
- Комментарии в коде — на русском (конвенция репозитория).

## 6. Другие гейты репозитория

| Папка | Что проверяет | Патчер |
|---|---|---|
| `test-agy` | Бинарь CLI (`antigravity` / `agy`) | `src/agy/patcher.rs` + `src/utils/literal.rs` |
| `test-vscode` | `extension.js` расширения VS Code | `src/vscode/patcher.rs` |
| `test-ide` | `main.js` Antigravity IDE (Standalone) | `src/ide/patcher.rs` |
| `test-manager` | `language_server` Antigravity App | `src/manager/patcher.rs` + `src/utils/literal.rs` |

Все тесты — Rust integration tests, скачанные архивы в git не коммитятся.
Новые папки тестов должны содержать `AGENTS.md` и `.rs`-тест, подключённый
через `[[test]]` в `Cargo.toml`.
