# Инструкция для ИИ-агента: `test-ide` и патч `main.js`

## 1. Что это

`test-ide/` проверяет, что паттерн патчера `source/patcher/ide/patcher.py`
(`IDE_RE`) находится в **последней сборке** Antigravity IDE (Standalone).
Страница https://antigravity.google/download меняет версию и сборку — тест
ловит момент, когда `resetIsTierGCPTos(),this.<x>.isGoogleInternal` перестал
встречаться в `main.js`.

Файлы:
- `test_ide_release.py` — тест (только stdlib + сам патчер), скачивает архив
  и проверяет сигнатуру, патч, детекцию, идемпотентность и синтаксис JS.
- `__init__.py` — пустой, для `unittest discover`.

## 2. Как запускать

```bash
python test-ide/test_ide_release.py
python -m unittest discover -s test-ide -v
```

Переменные окружения:
- `AG_IDE_ARCHIVE` — готовый архив (или прямо `main.js`) на диске, скачивание не нужно.
- `AG_IDE_URL` — прямой URL архива вместо разбора страницы загрузки.
- `AG_IDE_VERSION` — ожидаемая версия (например `2.8.0`); при несовпадении тест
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

- `IDE_RE = (resetIsTierGCPTos\(\),)this\.[A-Za-z_$0-9]+\.isGoogleInternal` —
  ищется сразу после вызова `resetIsTierGCPTos()`.
- Замена: `IDE_RE.sub(r"\1true", content)` → `resetIsTierGCPTos(),true`.
  Имя внутренней переменной **не хардкодится**.
- `is_already_patched()` истинна, когда `IDE_DONE` (`resetIsTierGCPTos(),true`)
  присутствует, а `IDE_RE` больше не совпадает. Патч идемпотентен.
- После патча патчер дополнительно чистит `CachedData` / `Code Cache/js` —
  в тесте это не проверяется (побочный эффект на пользовательскую директорию).

## 4. Тест упал — что делать

1. `signature not found` / `IDE_RE not found` — распакуйте свежий `main.js`,
   найдите `resetIsTierGCPTos` и `isGoogleInternal`, посмотрите новый контекст.
2. Обновите `IDE_RE` в `source/patcher/ide/patcher.py`, сохранив совместимость
   со старыми форматами; проверьте ровно одно совпадение на новый файл.
3. Прогоните тест: патч меняет файл, `is_already_patched()` истинна, повтор
   ничего не меняет, `node --check` проходит.
4. Обновите версию в `README.md` и `source/version.txt` (если релизный гейт
   изменился). Комментарии в коде — на русском (конвенция репозитория).
