# Инструкция для ИИ-агента: `test-manager` и патч `language_server`

## 1. Что это

`test-manager/` проверяет, что бинарный патч
`src/manager/patcher.rs` + `src/utils/literal.rs` находится в свежей сборке
Antigravity App с https://antigravity.google/download.

Метод перенесён из `ag-unblock-rs`: вместо machine-code гейтов
`hasValidAuth=true` (x64/ARM64, `MANAGER_GATE_*`) патчер заменяет 10-байтовый
литерал protobuf `ineligible` → `inexigible`. Размер файла и смещения не
меняются, патч не зависит от архитектуры. Google может переименовать литерал —
тест ловит момент, когда патч перестал применяться.

Файлы:
- `test-manager/manager_release.rs` — Rust integration test
  (`[[test]] name = "manager_compat"` в `Cargo.toml`): литерал, патч, детекция,
  идемпотентность, откат, чтение версии из `app.asar`, синтетика.
- `test-manager/AGENTS.md` — эта инструкция.

## 2. Как запускать

```bash
# только офлайн-тесты литерала и кэша
cargo test --test manager_compat -- --skip manager_release_compatibility

# полный тест с загрузкой Antigravity App (~214 МБ)
cargo test --test manager_compat

# отдельный тест
cargo test --test manager_compat status_detection
```

Переменные окружения:
- `AG_MANAGER_ARCHIVE` — готовый архив (или прямо `language_server`) на диске.
- `AG_MANAGER_URL` — прямой URL архива вместо разбора страницы загрузки.
- `AG_MANAGER_VERSION` — ожидаемая версия (например `2.40.0`).
- `AG_MANAGER_PLATFORM` — платформа со страницы загрузки (по умолчанию `linux-x64`).
- `AG_MANAGER_CACHE` — каталог кэша архивов (без него каждый прогон качает ~214 МБ).

Ключ кэша включает хеш полного URL: x64 и ARM64 имеют одинаковое имя архива,
поэтому версия и имя файла сами по себе недостаточны.

Архивы App — tar.gz/deb/dmg/exe; распаковка тестом поддерживается для
tar.gz (linux) и .deb (ar с data.tar.xz или data.tar.gz). Для macOS/Windows
передайте готовый бинарь через `AG_MANAGER_ARCHIVE`. Скачанные файлы
**не коммитить**; патч применяется к временным копиям, оригиналы не трогаются.

## 3. Как устроен патч

- `literal::OLD = b"ineligible"`, `literal::NEW = b"inexigible"` — оба по 10 байт.
- `count_subslice` / `offsets_of` — поиск всех вхождений; `replace_subslice` —
  замена всех вхождений (работает и в обратную сторону для отката).
- `status_of_data(data)` / `get_status(path)`: `patched` (только NEW),
  `unpatched` (есть OLD), `unknown` (нет ни одного литерала — патч отказывается).
- `LiteralGate` совместим с `apply_patches_to_data()` из `src/utils/atomic.rs`.
- Проверка версии Antigravity (`check_antigravity_version`) осталась: версия
  читается из `package.json` внутри `app.asar`, минимум — `MIN_ANTIGRAVITY_VERSION`
  (`src/constants.rs`).
- Бэкап `<path>.agybak` создаётся только из чистого файла; откат без бэкапа —
  побайтовая замена `NEW → OLD` через атомарную запись.

## 4. Тест упал — что делать

1. `ineligible literal not found` / `status == unknown` — распакуйте свежий
   `language_server`, найдите строку `ineligible` и посмотрите новый токен.
2. Если литерал изменился, обновите `OLD`/`NEW` в `src/utils/literal.rs`,
   сохранив backward-совместимость со старыми сборками.
3. Прогоните тест по свежему бинарю и синтетическим литералам.
4. Обновите упоминание версии в `README.md`. Комментарии в коде — на русском
   (конвенция репозитория).

## 5. Другие гейты репозитория

| Папка | Что проверяет | Патчер |
|---|---|---|
| `test-agy` | Бинарь CLI (`antigravity` / `agy`) | `src/agy/patcher.rs` + `src/utils/literal.rs` |
| `test-vscode` | `extension.js` расширения VS Code | `src/vscode/patcher.rs` |
| `test-ide` | `main.js` Antigravity IDE (Standalone) | `src/ide/patcher.rs` |
| `test-manager` | `language_server` Antigravity App | `src/manager/patcher.rs` + `src/utils/literal.rs` |

Все тесты — Rust integration tests, скачанные архивы в git не коммитятся.
Новые папки тестов должны содержать `AGENTS.md` и `.rs`-тест, подключённый
через `[[test]]` в `Cargo.toml`.
