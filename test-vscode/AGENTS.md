# Инструкция для ИИ-агента: `test-vscode` и патч extension.js

## 1. Что это

`test-vscode/` проверяет, что паттерны патчера `src/vscode/patcher.rs`
находятся в **последней версии** расширения `google.google-antigravity` из
Marketplace. Google минифицирует `extension.js` и меняет имена внутренних
переменных — тест ловит момент, когда патч перестаёт применяться.

Файлы:
- `test-vscode/extension_release.rs` — Rust integration test
  (`[[test]] name = "vscode_compat"` в `Cargo.toml`), скачивает VSIX и проверяет
  обе части патча, детекцию, идемпотентность и (при наличии `node`) синтаксис.
- `test-vscode/AGENTS.md` — эта инструкция.

## 2. Запуск

```bash
cargo test --test vscode_compat
```

Переменные окружения:
- `AG_VSCODE_VERSION` — версия вместо `latest` (например `1.13.0`).
- `AG_VSCODE_CACHE` — каталог кэша VSIX между запусками.

Для `latest` VSIX скачивается заново при каждом запуске, чтобы кэш не скрывал
новый релиз. В выводе указывается фактическая версия из `extension/package.json`.

VSIX Marketplace — это gzip-обёртка вокруг zip; внутри нужен `extension/extension.js`.
Скачанные файлы **не коммитить**.

## 3. Как устроен патч

- **Старый формат** (неминифицированный `extension.js`):
  PART 1 (`apply_part1`) ищет `outputChannel.appendLine('[INSTALL] Checking Antigravity releases...')`
  и вставляет guard с `options.targetPathOverride`/`getInstalledTargetPath`.
  PART 2 (`apply_part2`) заменяет
  `const isChannelChanged = manifestFetched && lastInstalledUrl !== releaseBaseUrl;`
  на `const isChannelChanged = false;`. Оба варианта сохранены для старых установок.
- **Новый формат** (1.13.0+, минификация):
  - точка вставки — вызов `<log>.appendLine("[INSTALL] Checking Antigravity releases...")`;
    имя `<log>` берётся из самого файла (`MODERN_ANCHOR_RE`).
  - путь бинаря — объявление `let <path>=<override>!=null?<override>:Ac()`
    (`MODERN_PATHVAR_RE`), имя `<path>` подставляется в инъекцию.
  - fs-модуль — `var <fs>=(typeof require==="function"?require:function(){return{}})("fs")`
    (`MODERN_FS_RE`), fallback — `require("fs")`.
  - инъекция возвращает `{installPath:<path>,fellBackToExisting:!1}` — именно такую
    форму ожидает современный orchestrator `hd()`. Простой `return <path>` ломает
    установку: `hd()` читает `Hf.value.installPath`.
  - PART 2 ищет последнее `let <flag>=<expr>;` перед сообщением
    `Release channel change detected` и заменяет `<expr>` на `!1`, проверяя,
    что сразу после присваивания идёт `<flag>&&(`. Это strict-якорь: без него
    можно пропатчить постороннюю переменную.

Regex для старого и нового формата реализованы через `regex` (без обратных ссылок:
`[^'"]*` гарантирует отсутствие кавычек внутри строки, а для пути проверяется
совпадение имени переменной вручную). Имена минификатора (`m`, `la`, `na`, `fg`)
**не хардкодятся** — они вычитываются из файла в момент патча. Комментарии в коде —
на русском (конвенция репозитория).

## 4. Тест упал — что делать

1. Посмотреть, какая часть не найдена (`ApplyStatus::NotFound` у PART 1 или PART 2).
2. Распаковать свежий VSIX, найти `extension.js`, посмотреть контекст вокруг
   `Checking Antigravity releases` и `Release channel change detected`.
3. Обновить соответствующий regex/якорь в `src/vscode/patcher.rs`,
   сохранив старые варианты для обратной совместимости.
4. Проверить: ровно одно совпадение каждого якоря в новом файле, патч меняет
   файл, `is_already_patched()` истинна, повторный патч ничего не меняет,
   `node --check` проходит.
5. Обновить упоминание версии в `README.md` и bump `VERSION` в `src/constants.rs`
   и `Cargo.toml`.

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
