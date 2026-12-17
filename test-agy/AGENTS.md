# Инструкция для ИИ-агента: `test-agy` и бинарный патч CLI

## 1. Что это

`test-agy/` проверяет, что бинарный патч
`source/patcher/agy/patcher.py` + `source/patcher/utils/literal.py`
находится во **всех официальных билдах** последнего релиза
`google-antigravity/antigravity-cli` (linux/mac/windows × x64/arm64).

Метод перенесён из `ag-unblock-rs` (kilobyt1/ag-unblock-rs): вместо набора
архитектурно-зависимых machine-code гейтов (`CLI_GATE_X64`, `CLI_GATE_ARM64*`)
патчер заменяет 10-байтовый литерал protobuf `ineligible` → `inexigible`.
Длины равны, смещения и размер файла не меняются, патч работает на любой ОС
и архитектуре. Google может переименовать литерал — тест ловит этот момент.

Файлы:
- `test_cli_releases.py` — сам тест (только stdlib).
- `__init__.py` — пустой, для `unittest discover`.

## 2. Как запускать

```bash
python test-agy/test_cli_releases.py
python test-agy/test_cli_releases.py LiteralPatchTests
python -m unittest discover -s test-agy -v
```

Переменные окружения:
- `AGY_RELEASE_TAG` — проверить конкретный тег вместо `latest` (например `1.6.0`).
- `AGY_TEST_CACHE` — каталог кэша архивов (без него каждый прогон качает ~800 МБ).
- `GITHUB_TOKEN` — при rate limit GitHub API.

Скачанные бинари/кэш **не коммитить**. Оригиналы скачанных файлов тест не трогает —
патч проверяется на временных копиях.

## 3. Как устроен патч

- `literal.OLD = b"ineligible"`, `literal.NEW = b"inexigible"` — оба по 10 байт.
- `count_subslice(data, needle)` / `offsets_of(data, needle)` — поиск всех
  неперекрывающихся вхождений; `replace_subslice(data, old, new)` — замена всех
  вхождений (используется и для отката `NEW → OLD`).
- `status_of_data(data)` / `get_status(path)`:
  - `patched` — есть `inexigible`, нет `ineligible`;
  - `unpatched` — есть `ineligible` (в том числе вместе с `inexigible`, тогда
    патчатся оставшиеся вхождения);
  - `unknown` — ни одного литерала (неподдерживаемая версия), патч отказывается писать.
- `LiteralGate` (`orig`/`fix`/`desc`) совместим с `apply_patches_to_data()`
  из `utils/atomic.py`: валидация проверяет смещения, границы и неизменность размера.
- Бэкап `<path>.agybak` создаётся только из 100% чистого файла (`NEW` отсутствует),
  чтобы не затереть оригинал. Откат возможен и без бэкапа — побайтово `NEW → OLD`.

## 4. Тест упал с `ineligible literal not found` — что делать

Это значит, что в новой сборкеliterал переименован. Алгоритм:

1. Скачай проблемный бинарь из релиза, распакуй (`antigravity` / `antigravity.exe`).
2. Найди в нём строки вида `ineligible`, `ineligibleTiers`, `ineligibleReason` —
  чтобы понять новый токен, который гейт использует вместо `ineligible`.
3. Убедись, что замена нового токена на такой же по длине не ломает размер файла.
4. Обнови `OLD`/`NEW` в `source/patcher/utils/literal.py`, сохранив совместимость
   со старым литералом (поддержи несколько вариантов, если нужно).
5. Прогони тест по всем билдам с `AGY_TEST_CACHE`; обнови `README.md`.

## 5. Ловушки

- Не меняй длину литералов: `apply_patches_to_data()` откажет в патче, если
  `len(fix) != len(orig)` — это защита от сдвига всех последующих смещений.
- `test-agy` — только stdlib; `capstone`/другие пакеты можно ставить локально
  для исследования, но не в зависимости проекта.
- Комментарии в коде — на русском (конвенция репозитория).

## 6. Другие гейты репозитория

| Папка | Что проверяет | Патчер |
|---|---|---|
| `test-agy` | Бинарь CLI (`antigravity` / `agy`) | `source/patcher/agy/patcher.py` |
| `test-vscode` | `extension.js` расширения VS Code | `source/patcher/vscode/patcher.py` |
| `test-ide` | `main.js` Antigravity IDE (Standalone) | `source/patcher/ide/patcher.py` |
| `test-manager` | `language_server` Antigravity App | `source/patcher/manager/patcher.py` |

Все тесты — только stdlib (плюс сам патчер), скачанные архивы в git не коммитятся.
Новые папки тестов должны содержать `AGENTS.md`, `__init__.py` и тест-скрипт.
