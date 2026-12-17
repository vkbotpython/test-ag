# Инструкция для ИИ-агента: `test-ide` и патч `main.js`

## 1. Что это

`test-ide/` проверяет, что паттерн патчера `source/patcher/ide/patcher.py`
(`IDE_RE`) находится в **последней сборке** Antigravity IDE (Standalone).
Страница https://antigravity.google/download меняет версию и сборку — тест
ловит момент, когда `resetIsTierGCPTos(),this.<x>.isGoogleInternal` перестал
встречаться в `main.js`.

Формат патча перенесён из `ag-unblock-rs`: вместо простой замены на `true`
оригинальное выражение сохраняется в комментарии `/*ag-unblock:...*/`, что
позволяет откатить патч на месте даже без бэкапа.

Файлы:
- `test_ide_release.py` — тест (только stdlib + сам патчер), скачивает архив
  и проверяет сигнатуру, патч, детекцию, идемпотентность, откат и синтаксис JS.
- `__init__.py` — пустой, для `unittest discover`.

## 2. Как запускать

```bash
python test-ide/test_ide_release.py
python test-ide/test_ide_release.py IdeSyntheticTests ArchiveCacheTests
python -m unittest discover -s test-ide -v
```

Переменные окружения:
- `AG_IDE_ARCHIVE` — готовый архив (или прямо `main.js`) на диске, скачивание не нужно.
- `AG_IDE_URL` — прямой URL архива вместо разбора страницы загрузки.
- `AG_IDE_VERSION` — ожидаемая версия ( например `2.10.0`); при несовпадении тест
  пропускается с подсказкой задать `AG_IDE_URL`.
- `AG_IDE_PLATFORM` — платформа со страницы загрузки (по умолчанию `linux-x64`;
  также `linux-arm`, `darwin-arm`, `darwin-x64`, `windows-x64`, `windows-arm64`).
- `AG_IDE_CACHE` — каталог кэша архивов (без него каждый прогон качает ~195 МБ).

Ключ кэша включает хеш полного URL: x64 и ARM64 имеют одинаковое имя архива,
поэтому версия и имя файла сами по себе недостаточны.

Архивы со страницы загрузки — это tar.gz/dmg/exe; распаковка тестом поддерживается
только для tar.gz (linux). Для macOS/Windows передайте готовый `main.js` через
`AG_IDE_ARCHIVE`. Скачанные файлы **не коммитить**; оригиналы не модифицируются —
патч проверяется в памяти.

## 3. Как устроен патч

- `IDE_RE = (\.resetIsTierGCPTos\(\),)(this\.[A-Za-z_$0-9]+\.isGoogleInternal)\)`
  — ищет полное выражение вместе с закрывающей скобкой; имя внутренней
  переменной **не хардкодится**.
- Замена: `\1true/*ag-unblock:\2*/)` →
  `resetIsTierGCPTos(),true/*ag-unblock:this.X.isGoogleInternal*/)`.
- `is_already_patched()` истинна, когда есть маркер `ag-unblock` (или старый
  `resetIsTierGCPTos(),true`) и `IDE_RE` больше не совпадает. Патч идемпотентен.
- `revert_in_place()` по `IDE_REVERT_RE` возвращает исходное выражение —
  откат работает без `.bak`. Старый формат (без комментария) откатывается
  только через бэкап.
- Перед записью `do_patch()` запускает `node --check` на временной копии,
  если `node` доступен; при синтаксической ошибке файл не трогается.
- После патча/отката чистятся `CachedData` / `Code Cache/js` IDE.

## 4. Тест упал — что делать

1. `IDE_RE not found` — распакуйте свежий `main.js`, найдите
   `resetIsTierGCPTos` и `isGoogleInternal`, посмотрите новый контекст.
2. Обновите `IDE_RE` и `IDE_REVERT_RE` в `source/patcher/ide/patcher.py`,
   сохранив совместимость со старыми форматами; проверьте ровно одно совпадение.
3. Прогоните тест: патч меняет файл, `is_already_patched()` истинна, повтор
   ничего не меняет, `revert_in_place()` возвращает исходник, `node --check`
   проходит.
4. Обновите версию в `README.md` и `source/version.txt` (если релизный гейт
   изменился). Комментарии в коде — на русском (конвенция репозитория).

## 5. Другие гейты репозитория

| Папка | Что проверяет | Патчер |
|---|---|---|
| `test-agy` | Бинарь CLI (`antigravity` / `agy`) | `source/patcher/agy/patcher.py` |
| `test-vscode` | `extension.js` расширения VS Code | `source/patcher/vscode/patcher.py` |
| `test-ide` | `main.js` Antigravity IDE (Standalone) | `source/patcher/ide/patcher.py` |
| `test-manager` | `language_server` Antigravity App | `source/patcher/manager/patcher.py` |

Все тесты — только stdlib (плюс сам патчер), скачанные архивы в git не коммитятся.
Новые папки тестов должны содержать `AGENTS.md`, `__init__.py` и тест-скрипт.
