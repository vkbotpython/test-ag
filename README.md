<div align="center">
    <a href="https://www.youtube.com/@avencores/" target="_blank">
      <img src="https://github.com/user-attachments/assets/338bcd74-e3c3-4700-87ab-7985058bd17e" alt="YouTube" height="40">
    </a>
    <a href="https://t.me/avencoresyt" target="_blank">
      <img src="https://github.com/user-attachments/assets/939f8beb-a49a-48cf-89b9-d610ee5c4b26" alt="Telegram" height="40">
    </a>
    <a href="https://vk.ru/avencoresreuploads" target="_blank">
      <img src="https://github.com/user-attachments/assets/dc109dda-9045-4a06-95a5-3399f0e21dc4" alt="VK" height="40">
    </a>
    <a href="https://dzen.ru/avencores" target="_blank">
      <img src="https://github.com/user-attachments/assets/bd55f5cf-963c-4eb8-9029-7b80c8c11411" alt="Dzen" height="40">
    </a>
</div>

# 🔑 Open AG Patcher
<p align="center">
  <a href="https://gitlab.com/avencores/open-antigravity-patcher"><img src="https://img.shields.io/badge/rust-orange?style=for-the-badge&logo=rust&logoColor=white" alt="Rust"></a>
  <a href="https://github.com/zed-industries/gpui"><img src="https://img.shields.io/badge/UI-GPUI-38bdf8?style=for-the-badge" alt="GPUI"></a>
  <a href="./LICENSE"><img src="https://img.shields.io/badge/License-GPL--3.0-blue?style=for-the-badge" alt="GPL-3.0 License"></a>
  <a href="https://gitlab.com/avencores/open-antigravity-patcher/-/tags"><img src="https://img.shields.io/gitlab/v/tag/avencores/open-antigravity-patcher?style=for-the-badge" alt="Latest GitLab tag"></a>
  <a href="https://gitlab.com/avencores/open-antigravity-patcher/-/starrers"><img src="https://img.shields.io/gitlab/stars/avencores/open-antigravity-patcher?style=for-the-badge" alt="GitLab stars"></a>
  <a href="https://gitlab.com/avencores/open-antigravity-patcher/-/forks"><img src="https://img.shields.io/gitlab/forks/avencores/open-antigravity-patcher?style=for-the-badge" alt="GitLab forks"></a>
  <a href="https://gitlab.com/avencores/open-antigravity-patcher/-/merge_requests"><img src="https://img.shields.io/gitlab/merge-requests/open/avencores/open-antigravity-patcher?style=for-the-badge" alt="Open GitLab merge requests"></a>
  <a href="https://gitlab.com/avencores/open-antigravity-patcher/-/work_items?type=ISSUE"><img src="https://img.shields.io/gitlab/issues/open/avencores/open-antigravity-patcher?style=for-the-badge" alt="Open GitLab issues"></a>
</p>

<p align="center">
  <img src="https://i.ibb.co/mp9Gb75/image.png" alt="Интерфейс Open AG Patcher">
</p>

Опенсорс патчер для Antigravity 2.0, Antigravity IDE, Antigravity CLI и расширения Google Antigravity для VS Code: снимает регионные ограничения без VPN и смены региона аккаунта Google. Опенсурс аналог утилиты [Antigravity IDE в России без VPN и смены региона аккаунта Google](https://github.com/confeden/Antigravity).

> 🖥️ Кроссплатформенное десктопное GUI на **Rust** с интерфейсом на [GPUI](https://github.com/zed-industries/gpui) (тот же UI-фреймворк, что использует Zed).

# 🎦 Видео гайд по установке и решению проблем

![maxresdefault](https://github.com/user-attachments/assets/54c4f1bd-01f5-4ee8-92d1-f7bbb910d079)

<div align="center">

[**Смотреть на YouTube**](https://youtu.be/GyQVTxgt12E)

[**Смотреть на Rutube**](https://rutube.ru/video/aba4484f8e0b5e67e966ff8229385f83/)

[**Смотреть на Dzen**](https://dzen.ru/video/watch/6a7c430575822e0e4ba2970e)

[**Смотреть в VK Video**](https://vkvideo.ru/video-234234162_456239108)

[**Смотреть в Telegram**](https://t.me/avencoreschat/571689)

</div>

## ⚠️ Ошибка HTTP 500 Internal Server Error
Если при запросе в Antigravity IDE появляется ошибка HTTP 500 Internal Server Error, то ничего не поделать, меняйте аккаунт (желательно на регион, где Antigravity IDE официально работает или куплена платная подписка), платная утилита также её не решала.

**Пример ошибки**
```
Trajectory ID: 2669b09c-1d11-4620-9bfa-6ad1f0e26a88
Error: HTTP 500 Internal Server Error
Sherlog: 
TraceID: 0xd9ada64bcca3260c
Headers: {"Alt-Svc":["h3=\":443\"; ma=2592000,h3-29=\":443\"; ma=2592000"],"Content-Length":["109"],"Content-Type":["text/event-stream"],"Date":["Sat, 14 Mar 2026 13:51:24 GMT"],"Server":["ESF"],"Server-Timing":["gfet4t7; dur=423"],"Vary":["Origin","X-Origin","Referer"],"X-Cloudaicompanion-Trace-Id":["d9ada64bcca3260c"],"X-Content-Type-Options":["nosniff"],"X-Frame-Options":["SAMEORIGIN"],"X-Xss-Protection":["0"]}

{
  "error": {
    "code": 500,
    "message": "Internal error encountered.",
    "status": "INTERNAL"
  }
}
```

## ⚠️ Ошибка HTTP 403 Forbidden / SUBSCRIPTION_REQUIRED (#3501) / Agent execution terminated due to error
Если в Antigravity IDE или CLI (`agy`) появляется ошибка `HTTP 403 Forbidden` с причиной `SUBSCRIPTION_REQUIRED` или сообщением `You do not have a valid license of this product` или `Agent execution terminated due to error`, это не проблема локального патча и не экран `Eligibility Check`.

Эта ошибка связана с API Google и состоянием аккаунта пользователя: лицензией, доступом или проверкой прав на стороне Google. Патчер меняет только локальные файлы Antigravity/Antigravity CLI и не может выдать аккаунту лицензию или изменить ответ Google API, поэтому с этой ошибкой он не поможет.

**Решение:**
1. **Смените регион аккаунта Google** или используйте аккаунт, зарегистрированный в регионе, где Antigravity официально работает.
2. **Если смена региона не помогает**, необходимо купить официальную подписку.

**Доступные тарифные планы (Google AI):**

*   **Google AI Plus**
    *   **Цена:** 445 ₽ в месяц
    *   **Хранилище:** 400 ГБ
    *   **Возможности:** Используйте ИИ-инструменты для продуктивной работы и увеличенные в 2 раза лимиты* в Gemini.
    *   [Оформить подписку Plus](https://one.google.com/about/google-ai-plans/) | [Посмотреть преимущества тарифа](https://one.google.com/about/google-ai-plans/) *(Есть условия)*
*   **Google AI Pro**
    *   **Цена:** 1 790 ₽/мес.
    *   **Хранилище:** 5 ТБ
    *   **Возможности:** Успевайте больше с увеличенными в 4 раза лимитами* в Gemini.
    *   [Оформить подписку Pro](https://one.google.com/about/google-ai-plans/) | [Посмотреть преимущества тарифа](https://one.google.com/about/google-ai-plans/) *(Есть условия)*
*   **Google AI Ultra**
    *   **Цена:** От 6 990 ₽/мес.
    *   **Хранилище:** От 20 ТБ
    *   **Возможности:** Ускорьте рабочие процессы с увеличенными в 20 раз лимитами* в Gemini.
    *   [Оформить подписку Ultra](https://one.google.com/about/google-ai-plans/) | [Посмотреть преимущества тарифа](https://one.google.com/about/google-ai-plans/) *(Есть условия)*

**Пример ошибки:**
```json
{
  "error": {
    "code": 403,
    "details": [
      {
        "@type": "type.googleapis.com/google.rpc.ErrorInfo",
        "domain": "cloudaicompanion.googleapis.com",
        "metadata": {
          "error_number": "1001",
          "uiMessage": "true"
        },
        "reason": "SUBSCRIPTION_REQUIRED"
      }
    ],
    "message": "You do not have a valid license of this product. Please contact your administrator to request a license. If you are not an enterprise user and believe you are receiving this message as an error, please try using the latest version and logging in again. (#3501)",
    "status": "PERMISSION_DENIED"
  }
}
```

## ⚠️ Ошибка HTTP 400 Bad Request
Если вы получаете ошибку `HTTP 400 Bad Request` с сообщением `User location is not supported for the API use`, это означает, что Google определил ваше местоположение как неподдерживаемое.

**Важно:** использование VPN, прокси или других способов обхода ограничений может детектироваться Google и приводить к этой ошибке. Google активно борется с методами обхода, и если ваш IP-адрес или другие параметры сессии вызывают подозрение, доступ может быть заблокирован.

**Решение:**
1. Примените патч (**Antigravity IDE → Patch**). Патчер настроит корректный обход `isGoogleInternal` на уровне кода.
2. Если патч уже применен, попробуйте сменить аккаунт Google или использовать другой VPN.
3. Попробуйте использовать **[Xbox DNS](https://xbox-dns.ru/)**, **[dns.malw.link](https://info.dns.malw.link/)**, **[GeoHide](https://dns.geohide.ru:8443/)** (специальные DNS-серверы для обхода ограничений на ПК или роутере).

**Пример ошибки:**
```json
{
  "error": {
    "code": 400,
    "message": "User location is not supported for the API use.",
    "status": "FAILED_PRECONDITION"
  }
}
```

## ⚠️ Ошибка HTTP 429 Too Many Requests / RESOURCE_EXHAUSTED

При отправке промпта в Antigravity появляется ошибка исчерпания квоты:

```
Error: HTTP 429 Too Many Requests
{
  "error": {
    "code": 429,
    "message": "Resource has been exhausted (e.g. check quota).",
    "status": "RESOURCE_EXHAUSTED"
  }
}
```

Полный вид с Sherlog:
```
Error: HTTP 429 Too Many Requests
Sherlog:
TraceID: 0xe83b93ad455d1950
Headers: {"Alt-Svc":["h3=\":443\"; ma=2592000,h3-29=\":443\"; ma=2592000"],"Content-Length":["139"],"Content-Type":["text/event-stream"],"Date":["Sun, 06 Sep 2026 10:44:19 GMT"],"Server":["ESF"],"Server-Timing":["gfet4t7; dur=502"],"Vary":["Origin","X-Origin","Referer"],"X-Cloudaicompanion-Trace-Id":["e83b93ad455d1950"],"X-Content-Type-Options":["nosniff"],"X-Frame-Options":["SAMEORIGIN"],"X-Xss-Protection":["0"]}
```

**Решение:** сброс папки данных Antigravity (чистая конфигурация + свежие токены), затем опциональное восстановление диалогов из бэкапа. Ниже — полные гайды для Windows, macOS и Linux.

> **Antigravity vs Antigravity IDE:** папка данных называется `Antigravity` для Antigravity 2.0 и `Antigravity IDE` для Antigravity IDE. В командах ниже подставляйте своё название. Дальше для краткости используется `Antigravity`.

### Windows (полный гайд)

**1.** Полностью закройте Antigravity (трей → `Quit` / `Выход`, проверьте в Диспетчере задач, что нет процессов `Antigravity`).

**2.** Откройте `%appdata%` (`Win+R` → введите `%appdata%` → `Enter`). Видите папку `Antigravity` — переместите её в безопасное место, например на Рабочий стол:
```powershell
Move-Item "$env:APPDATA\Antigravity" "$env:USERPROFILE\Desktop\Antigravity-backup"
```

**3.** Запустите Antigravity, авторизуйтесь, отправьте тестовый промпт для проверки связи. Ошибка 429 должна уйти.

**4.** Если всё ОК — закройте Antigravity.

**5.** *(Опционально, восстановление диалогов)* Нам нужны только чаты:
- `User\globalStorage` (ваши чаты)
- `User\workspaceStorage`

Antigravity уже создал новую чистую папку `%appdata%\Antigravity` при запуске из п. 3. Удалите в ней только эти две папки и скопируйте их из бэкапа:
```powershell
Remove-Item -Recurse -Force "$env:APPDATA\Antigravity\User\globalStorage"
Remove-Item -Recurse -Force "$env:APPDATA\Antigravity\User\workspaceStorage"

Copy-Item -Recurse "$env:USERPROFILE\Desktop\Antigravity-backup\User\globalStorage" "$env:APPDATA\Antigravity\User\"
Copy-Item -Recurse "$env:USERPROFILE\Desktop\Antigravity-backup\User\workspaceStorage" "$env:APPDATA\Antigravity\User\"
```

> ⚠️ **Не копируйте** файл `settings.json` из бэкапа — иначе вернёте старую проблемную конфигурацию.

**6.** Запустите Antigravity, проверьте диалоги и отправьте промпт. Если всё работает — удалите бэкап:
```powershell
Remove-Item -Recurse -Force "$env:USERPROFILE\Desktop\Antigravity-backup"
```

### macOS (полный гайд)

**1.** Полностью закройте Antigravity (`Cmd+Q`, проверьте, что точки под иконкой в Dock нет).

**2.** Переместите папку данных в безопасное место:
```bash
mv ~/Library/Application\ Support/Antigravity ~/Desktop/Antigravity-backup
```

**3.** Запустите Antigravity, авторизуйтесь, отправьте тестовый промпт — ошибка 429 должна уйти.

**4.** Если всё ОК — закройте Antigravity (`Cmd+Q`).

**5.** *(Опционально, восстановление диалогов)* Antigravity уже создал новую чистую папку `~/Library/Application Support/Antigravity` при запуске из п. 3. Удалите в ней только хранилища чатов и скопируйте их из бэкапа:
```bash
rm -rf ~/Library/Application\ Support/Antigravity/User/globalStorage
rm -rf ~/Library/Application\ Support/Antigravity/User/workspaceStorage

cp -a ~/Desktop/Antigravity-backup/User/globalStorage ~/Library/Application\ Support/Antigravity/User/
cp -a ~/Desktop/Antigravity-backup/User/workspaceStorage ~/Library/Application\ Support/Antigravity/User/
```

> ⚠️ **Не копируйте** файл `settings.json` из бэкапа — иначе вернёте старую проблемную конфигурацию.

**6.** Запустите Antigravity, проверьте диалоги и отправьте промпт. Если всё работает — удалите бэкап:
```bash
rm -rf ~/Desktop/Antigravity-backup
```

### Linux (полный гайд)

Папка данных на Linux: `${XDG_CONFIG_HOME:-~/.config}/Antigravity` (обычно `~/.config/Antigravity`).

**1.** Полностью закройте Antigravity:
```bash
pkill -f -i antigravity; sleep 2; pgrep -a -i antigravity || echo "closed"
```

**2.** Переместите папку данных в безопасное место:
```bash
# стандартный путь
mv ~/.config/Antigravity ~/Antigravity-backup

# если задан XDG_CONFIG_HOME:
# mv "${XDG_CONFIG_HOME:-$HOME/.config}/Antigravity" ~/Antigravity-backup
ls -d ~/Antigravity-backup
```

**3.** Запустите Antigravity, авторизуйтесь, отправьте тестовый промпт — ошибка 429 должна уйти.

**4.** Если всё ОК — закройте Antigravity (п. 1).

**5.** *(Опционально, восстановление диалогов)* Antigravity уже создал новую чистую папку `~/.config/Antigravity` при запуске из п. 3. Удалите в ней только хранилища чатов и скопируйте их из бэкапа:
```bash
rm -rf ~/.config/Antigravity/User/globalStorage
rm -rf ~/.config/Antigravity/User/workspaceStorage

cp -a ~/Antigravity-backup/User/globalStorage ~/.config/Antigravity/User/
cp -a ~/Antigravity-backup/User/workspaceStorage ~/.config/Antigravity/User/
```

> ⚠️ **Не копируйте** файл `settings.json` из бэкапа — иначе вернёте старую проблемную конфигурацию.

**6.** Запустите Antigravity, проверьте диалоги и отправьте промпт. Если всё работает — удалите бэкап:
```bash
rm -rf ~/Antigravity-backup
```

### Почему это работает

При перемещении папки данных Antigravity создаёт новую конфигурацию с нуля — свежие токены, чистая квота. Старая привязка к исчерпанной квоте сбрасывается.

### Примечание для пользователей с применённым патчем

Патч модифицирует `main.js` внутри установленного приложения (на macOS — внутри `.app`-бандла) — он **не затрагивается** при перемещении папки данных, поэтому повторный патч не требуется.

Единственное, что сбрасывается — runtime workaround в `settings.json`. Если после сброса данных появятся проблемы — запустите патчер ещё раз (кнопка **Patch** на карточке Antigravity IDE). Патчер обнаружит, что `main.js` уже пропатчен, и применит только settings workaround.

## ⚠️ Ошибка лицензии Antigravity CLI (#3501)
Если в Antigravity CLI (`agy`) появляется ошибка `You do not have a valid license of this product`, это не проблема локального патча и не экран `Eligibility Check`.

Эта ошибка связана с API Google и состоянием аккаунта пользователя: лицензией, доступом или проверкой прав на стороне Google. Патчер меняет только локальные файлы Antigravity/Antigravity CLI и не может выдать аккаунту лицензию или изменить ответ Google API, поэтому с этой ошибкой он не поможет.

**Пример ошибки:**
```text
⚠ You do not have a valid license of this product. Please contact your administrator to request a license. If you are
not an enterprise user and believe you are receiving this message as an error, please try using the latest version and
logging in again. (#3501)
Error ID: b2c1d9edcaac4fd5ac5766de06c2253b
Trajectory ID: d3ee4302-4213-40f9-9ac5-42e83e38a5ce
```

## ⚠️ Ошибка патча: "✗ isGoogleInternal -> true (auth) — pattern not found"

Если при применении патча (Antigravity IDE → **Patch**) вы получаете сообщение:

```text
✗ isGoogleInternal -> true (auth) — pattern not found
```

это означает, что патчер не нашёл ожидаемый паттерн `isGoogleInternal` в файле `main.js`, который он пытается пропатчить.

**В почти 100% случаев это происходит потому, что патчер нашёл и пытается пропатчить случайный `main.js` файл, не относящийся к Antigravity IDE.**

### Решение:

1. Проверьте на карточке Antigravity IDE в патчере, какой именно путь к файлу `main.js` был определён (обычно выводится перед началом патчинга).
2. Убедитесь, что путь ведёт к реальному файлу Antigravity IDE, например:
   - Windows: `%LOCALAPPDATA%\Programs\Antigravity IDE\resources\app\out\main.js`
   - Linux: `/usr/share/antigravity-ide/resources/app/out/main.js`
   - macOS: `/Applications/Antigravity IDE.app/Contents/Resources/app/out/main.js`
3. Если путь указывает на другой файл (например, `main.js` из другого Electron-приложения или из текущей директории запуска), нажмите **Set path** на карточке Antigravity IDE и укажите корректный путь вручную.
4. Убедитесь, что в рабочей директории патчера нет постороннего файла `main.js` — если он там есть, патчер может подхватить его вместо нужного (поиск начинается с текущей директории).

> **Примечание:** Если вы запускаете патчер из папки, где лежит какой-либо другой `main.js` (например, от другого проекта), запустите его из другой директории или явно укажите путь к Antigravity IDE через аргумент командной строки (или кнопку **Set path**):
>
> ```powershell
> cargo run --release -- "C:\Users\<username>\AppData\Local\Programs\Antigravity IDE"
> ```
>
> или для собранного бинарника:
>
> ```powershell
> .\target\release\open-ag-patcher.exe "C:\Users\<username>\AppData\Local\Programs\Antigravity IDE"
> ```

## 📚 Дополнительная информация по ошибкам
Для более глубокого понимания типов HTTP-ошибок и способов их диагностики рекомендуем ознакомиться с данным руководством:
- [5xx Server Errors: The Complete Guide](https://komodor.com/learn/5xx-server-errors-the-complete-guide/) — подробный разбор серверных ошибок.

## 🌟 Возможности
- Автоматический поиск установленного Antigravity 2.0, Antigravity IDE, Antigravity CLI (`agy`) и расширения Google Antigravity для VS Code в стандартных путях и реестре Windows.
- **Проверка обновлений** — автоматическая проверка новых версий при запуске и ручная проверка кнопкой **Check updates**.
- **Патч Antigravity CLI** — снятие экрана «Eligibility Check» заменой 10-байтового литерала protobuf `ineligible` → `inexigible` в Go-бинаре `agy`/`agy.exe`. Метод из [ag-unblock-rs](https://github.com/kilobyt1/ag-unblock-rs): без архитектурных machine-code сигнатур, с резервной копией и откатом.
- **Патч Antigravity Manager (`language_server`)** — обход проверки авторизации той же заменой литерала `ineligible` → `inexigible` в бинаре бэкенда (x86-64 и ARM64, с резервной копией и откатом).
- **Патч расширения Google Antigravity для VS Code** — инъекция guard'а от повторного скачивания бинаря в `extension.js` расширения `google.google-antigravity` + отключение проверки смены release-канала (`isChannelChanged -> false`), чтобы уже скачанный/пропатченный бинарь не перезаписывался. Дополнительно патчит скачанный бинарь `~/.gemini/bin/antigravity` agy-патчем.
- Поддержка Linux: поиск по `/usr/share/antigravity-ide`, определение версии через `dpkg`, `rpm` и `package.json`.
- Поддержка macOS: поиск `.app`-бандла в `/Applications` и `~/Applications`, ad-hoc переподпись после изменения `main.js`.
- Создание резервной копии перед изменениями.
- **GUI на Rust + GPUI** — современный интерфейс с карточками целей, статусами (`FOUND` / `NOT FOUND`, `PATCHED` / `NOT PATCHED`), версией, размером, логом операций и модальными подтверждениями; операции выполняются в фоне, UI не блокируется.
- **Тёмная и светлая темы** — переключение кнопкой с иконкой солнца/луны в шапке; выбранная тема сохраняется между запусками.
- **Русский и английский языки** — переключатель **RU / EN** с флагами стран в шапке; локализованы интерфейс, модальные окна, окно «О программе», ошибки и подсказки. Выбор языка сохраняется между запусками.
- **Обновлённое окно «О программе»** — блоки описания патчей, кликабельные кнопки соцсетей с иконками (Telegram, чат, YouTube, VK, Dzen, GitLab), блок поддержки автора с номером карты Сбербанка и кнопкой копирования в буфер обмена.
- **Атомарная замена бинарей на POSIX** — `agy` и `language_server` на Linux/macOS записываются через временный файл (создаётся в той же директории через `O_EXCL`) и `rename`: запущенный процесс не блокирует патч (нет `ETXTBSY` / «Permission denied» из-за занятого бинаря), файл сохраняет права (`+x` не слетает), owner/group оригинала; временный файл удаляется при любой ошибке, а симлинки патчиться отказывается. Общая логика — `src/utils/atomic.rs`.
- Применение и откат патча через кнопки **Patch** / **Restore**.
- Поддержка путей `resources/app/out/main.js` и `resources/app/main.js`.
- **Цветной GUI и автоматическое повышение прав** (UAC на Windows, предложение `sudo` на Linux/macOS).
- Проверка минимальной версии Antigravity IDE (>= `2.1.1`) перед применением патча.
- Определение версии Antigravity IDE через реестр Windows, пакетный менеджер на Linux или `package.json` на macOS.
- Обнаружение уже применённого патча с предложением применить повторно.

## 🚀 Как использовать
1. Закройте Antigravity IDE или Antigravity 2.0.
2. Запустите патчер (на Windows он сам запросит повышение прав UAC; на Linux/macOS при необходимости запустите через `sudo`).
3. В окне GPUI найдите нужную карточку цели и нажмите **Patch** или **Restore**. Кнопка **Set path** открывает выбор пути вручную; кнопка **Check updates** проверяет обновления на SourceForge.

| Элемент интерфейса | Описание |
|---|---|
| **Antigravity IDE → Patch** | Применить патч к `main.js` для Antigravity IDE (bypass region lock) |
| **Antigravity 2.0 → Patch** | Применить патч к бинарному файлу `language_server` (Antigravity Manager) |
| **Antigravity CLI (agy) → Patch** | Применить патч к бинарю `agy`/`agy.exe` (unlock agy tool) |
| **Antigravity VS Code Extension → Patch** | Патч `extension.js` расширения `google.google-antigravity` + бинаря `~/.gemini/bin/antigravity` (требует установленный и запатченный Antigravity 2.0) |
| **Restore** на любой карточке | Восстановить оригинальный файл из бэкапа (`.bak` / `.agybak` / `.vscodebak`) или на месте для обратимых патчей |
| **Set path** | Выбрать путь к папке приложения или файлу вручную (IDE / 2.0 / CLI / VS Code JS / VS Code agy) |
| **Check updates** | Проверить наличие новых версий на SourceForge |
| **GitLab** | Открыть страницу проекта в браузере |
| **About** | Открыть окно о программе: описание патчей, кликабельные соцсети и блок доната с кнопкой копирования карты |
| **RU / EN** | Переключить язык интерфейса (с флагами России и США); выбор сохраняется в `settings.json` |
| **☀ / 🌙** | Переключить тёмную/светлую тему оформления; выбор сохраняется в `settings.json` |

Настройки языка и темы хранятся в `%APPDATA%\open-ag-patcher\settings.json` на Windows и в `~/.config/open-ag-patcher/settings.json` на Linux/macOS.

### Консольный режим и CLI

<p align="center">
  <img src="https://i.ibb.co/0RhZygFP/Windows-Terminal-O6dca2-ZYHR.png" alt="CLI-версия Open AG Patcher">
</p>

Помимо GUI доступен полноценный CLI (при недоступном GUI/OpenGL или в headless-сессии автоматически открывается интерактивное консольное меню):

```bash
open-ag-patcher status                         # найденные цели, статус патча и DNS
open-ag-patcher apply [--no-node]              # применить патчи
open-ag-patcher revert                         # откатить изменения из резервных копий
open-ag-patcher verify                         # DNS / TLS / IPv4-IPv6 / GeoIP / проверка API (401)
open-ag-patcher flow-ext                       # распаковать расширение Google Flow + инструкция
open-ag-patcher add-path "<путь>"              # сохранить пользовательский путь к цели
open-ag-patcher support                        # открыть чат поддержки
open-ag-patcher --cli                          # интерактивное консольное меню
open-ag-patcher gui                            # явно открыть GUI
```

Интерактивное меню (`--cli` / `menu`) повторяет консольный интерфейс оригинальной Python-версии: рамка-баннер, сводка по целям (`Target` / `Status` / `Patch` / `Version` / `Size`), секции **PATCH** / **RESTORE** / **TOOLS**, окно «О программе», выбор пользовательского пути, подтверждения и капча, а также дополнительные инструменты (`verify`, Google Flow, применение/откат всех целей, смена языка RU/EN, чат поддержки).

Флаги:

- `--path "<путь>"` — ограничить `status` / `apply` / `revert` строго указанным файлом или папкой (можно указывать несколько раз);
- `--lang ru|en` — язык интерфейса и вывода;
- `AG_UNBLOCK_LANG=ru|en` — переменная окружения для выбора языка;
- `--no-node` — пропустить проверку синтаксиса `main.js` через Node.js при `apply`.

Запуск из исходников:
```bash
cargo run --release
```

Запуск с указанием пути (для Antigravity IDE, Antigravity 2.0 или Antigravity CLI):
```bash
# Windows
cargo run --release -- "C:\\Users\\<username>\\AppData\\Local\\Programs\\Antigravity IDE"
cargo run --release -- "C:\\Users\\<username>\\AppData\\Local\\Programs\\Antigravity\\resources\\bin\\language_server.exe"
cargo run --release -- "C:\\Users\\<username>\\AppData\\Local\\agy\\bin\\agy.exe"

# Linux
cargo run --release -- /usr/share/antigravity-ide
cargo run --release -- /opt/Antigravity/resources/bin/language_server
cargo run --release -- /usr/local/bin/agy

# macOS
cargo run --release -- "/Applications/Antigravity IDE.app"
cargo run --release -- "/Applications/Antigravity.app"
cargo run --release -- /usr/local/bin/agy
```

Для собранного бинарника используйте `target/release/open-ag-patcher` (или `open-ag-patcher.exe` на Windows) с теми же аргументами.

Если `main.js` или `language_server` находится рядом с патчером, путь указывать не нужно — они будут найдены автоматически.

> **macOS:** если `Antigravity IDE.app` лежит в `/Applications`, запись потребует `sudo` (патчер предложит перезапуск). Для установки в `~/Applications` или пользовательскую директорию `sudo` не нужен. После успешного патча `.app` автоматически переподписывается ad-hoc подписью (`/usr/bin/codesign --force --deep --sign -`) — без этого Electron с Hardened Runtime не запустится на macOS. Снятие `com.apple.quarantine` выполняется встроенной утилитой `/usr/bin/xattr` — дополнительные пакеты не нужны.

### 🍎 Использование на macOS

Поскольку готовые бинарные сборки для macOS отсутствуют в официальных релизах (доступны только для Windows и Linux), вы можете либо запускать патчер напрямую из исходного кода, либо собрать исполняемый файл самостоятельно.

#### Вариант 1: Запуск из исходного кода (рекомендуется)
1. Установите Xcode Command Line Tools и Rust (stable, edition 2024):
   ```bash
   xcode-select --install
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```
2. Полностью закройте Antigravity 2.0 или Antigravity IDE.
3. Запустите патчер, указав путь к приложению:
   ```bash
   # Для Antigravity IDE
   cargo run --release -- "/Applications/Antigravity IDE.app"
   
   # Для Antigravity 2.0
   cargo run --release -- "/Applications/Antigravity.app"
   ```
   *Примечание: Если приложение находится в папке `/Applications`, может потребоваться `sudo` для записи.*

#### Вариант 2: Самостоятельная сборка бинарного файла
Если вам необходим готовый исполняемый файл, вы можете собрать его самостоятельно, следуя инструкции в разделе [🛠️ Сборка](#%EF%B8%8F-сборка).

После успешной сборки запуск скомпилированного файла выполняется через Терминал:
```bash
chmod +x target/release/open-ag-patcher
sudo target/release/open-ag-patcher
```
Если macOS блокирует запуск скомпилированного файла, снимите quarantine-атрибут:
```bash
xattr -dr com.apple.quarantine target/release/open-ag-patcher
```

#### Что нажать в интерфейсе
Используйте:
- **Antigravity IDE → Patch** для `Antigravity IDE.app`
- **Antigravity 2.0 → Patch** для `Antigravity.app` (бэкенд language_server)
- **Antigravity CLI (agy) → Patch** для бинаря `agy` (если установлен)
- **Antigravity VS Code Extension → Patch** для расширения `google.google-antigravity` в VS Code
- **Restore** для восстановления из бэкапа

Для `Antigravity.app` патчер обычно сам находит:
```text
/Applications/Antigravity.app
```
Если автопоиск не нашел приложение, выберите **Set path** на карточке и укажите один из путей:
```text
/Applications/Antigravity.app
/Applications/Antigravity IDE.app
```

#### Проверить подпись
После патча `.app` автоматически переподписывается ad-hoc подписью. Проверить это можно следующей командой:
```bash
codesign -dv /Applications/Antigravity.app 2>&1 | grep Signature
```
Ожидаемый результат:
```text
Signature=adhoc
```

## ❓ Что именно меняется

### Патч для Antigravity IDE

Патчер вносит изменения в `main.js` для обхода проверки `isGoogleInternal`. Изменения обратимы через резервную копию (`main.js.bak`).

### `resetIsTierGCPTos(),this.XXX.isGoogleInternal)` → `resetIsTierGCPTos(),true/*ag-unblock:this.XXX.isGoogleInternal*/)`
Заменяет проверку флага `isGoogleInternal` после вызова `resetIsTierGCPTos()` в сервисе авторизации на безусловное `true`. Оригинальное выражение сохраняется внутри комментария `/*ag-unblock:...*/`, поэтому патч обратим **на месте даже без бэкапа** (кнопка **Restore** на карточке IDE). Перед записью пропатченный JS проверяется через `node --check` (если `node` доступен). После применения/отката автоматически очищаются папки кэша VS Code (`CachedData` и `Code Cache/js`), принуждая IDE перекомпилировать пропатченный код.


### Патч для Antigravity Manager (language_server)

Antigravity Manager (`language_server` или `language_server.exe`) — бэкенд-служба, запускаемая внутри Antigravity 2.0. По умолчанию она требует валидную проверку авторизации и лицензии на стороне Google.

Патчер заменяет в скомпилированном бинаре `language_server` все вхождения 10-байтового литерала protobuf `ineligible` на `inexigible` (`src/utils/literal.rs`). Обе строки одинаковой длины, поэтому смещения и размер файла не меняются — патч не зависит от архитектуры (x86-64 / ARM64) и не требует machine-code сигнатур `hasValidAuth=true`. Если литерал не найден, патчер отказывается менять файл.

Патч обратим через **Restore** на карточке Antigravity 2.0: из бэкапа `.agybak` или на месте побайтовой заменой `inexigible → ineligible`. Запись на POSIX выполняется атомарно (временный файл + `rename`, сохранение `+x` и владельца), работающий `language_server` не блокирует патч.

### Патч для Antigravity CLI (agy)

Antigravity CLI — отдельный Go-бинарь (`agy.exe` на Windows, `agy` на Linux/macOS), который показывает косметический экран «Eligibility Check» и формирует ошибку «Account ineligible» по ответу сервера.

Патчер заменяет все вхождения 10-байтового литерала protobuf `ineligible` → `inexigible` (`src/utils/literal.rs`). Это тот же метод, что и для `language_server`: он не привязан к архитектуре (x86-64 / ARM64) и не требует machine-code сигнатур `test/cmp/jne` / `ldrb/tbnz`. Литерал находится в строке, отвечающей за eligibility; замена на равную по длине строку делает ветку отказа недостижимой без сдвига смещений.

**Безопасность патча:**
- Если литерал не найден (неизвестная/неподдерживаемая версия), патчер **отказывается патчить** и ничего не меняет — «ineligible literal not found (unsupported version?)».
- Перед записью каждый патч валидируется: смещение не отрицательное, патч не выходит за границы файла, размер не меняется, исходные байты совпадают.
- Все вхождения литерала патчатся сразу (равные по длине — смещения остаются валидными).
- Патчинг симлинков запрещён: цель обязана быть обычным файлом.
- Резервная копия `agy.exe.agybak` (на POSIX `agy.agybak`) создаётся только из чистого файла; stale-бэкап обновляется. Откат — кнопка **Restore** на карточке CLI, из бэкапа или на месте (`inexigible → ineligible`).
- На Linux/macOS запись атомарна (временный файл + `rename`, сохранение прав/владельца); на macOS бинарь переподписывается ad-hoc.

Совместимость со свежими релизами автоматически проверяется тестом `test-agy/cli_releases.rs` (`cargo test --test agy_compat`), который скачивает все архивы последнего релиза. Discovery ищет бинарь кроссплатформенно (`PATH`, scoop на Windows, `/usr/local/bin`, `/opt/antigravity/bin`, `~/.local/bin` на POSIX).

### Патч для расширения Google Antigravity (VS Code)

> **⚠️ Важно:** для корректного патча VS Code расширения (кнопка **Patch** на карточке Antigravity VS Code Extension) нужен установленный и уже запатченный Antigravity 2.0 (патч `language_server`). Сначала установите Antigravity 2.0, примените к нему патч, и только потом патчите расширение `google.google-antigravity` в VS Code.

Расширение `google.google-antigravity` для VS Code при каждом запуске проверяет версию бэкенд-бинаря и перекачивает его с release-сервера Google. Патчер вносит два изменения в `extension.js` расширения:

#### Part 1 — guard от повторного скачивания

После строки `outputChannel.appendLine('[INSTALL] Checking Antigravity releases...')` инъектируется блок, который проверяет наличие уже скачанного бинаря (по `targetPathOverride` или в `~/.gemini/bin`) и, если он найден, **немедленно возвращает путь к нему**, пропуская проверку версии и повторное скачивание:

```js
{const __primary=options.targetPathOverride||getInstalledTargetPath();
const __candidates=[__primary,
(0,path_1.join)((0,path_1.dirname)(__primary),'antigravity'+((0,path_1.extname)(__primary)||''))];
for(const __p of __candidates){if(__p&&await pathExists(__p)){
outputChannel.appendLine('[INSTALL] Existing binary found at '+__p+'. Skipping version check and re-download.');return __p;}}}
```

Поиск точки вставки выполняется гибким regex'ом, который матчит **полный вызов** `outputChannel.appendLine('...');` — с учётом разных кавычек и пробелов, но строго до закрывающей скобки вызова, чтобы инъекция попала после него, а не внутрь.

#### Part 2 — отключение проверки смены release-канала

```js
// было:
const isChannelChanged = manifestFetched && lastInstalledUrl !== releaseBaseUrl;
// стало:
const isChannelChanged = false;
```

Без этого расширение считает release-канал изменённым и принудительно перекачивает бинарь, затирая пропатченный.

> **Расширение 1.13.0+:** `extension.js` минифицирован — имена `outputChannel`, пути и флага канала (`fg`, `la`, `m`) генерируются сборщиком. Патчер больше не ищет захардкоженные идентификаторы: он находит вызов `appendLine('[INSTALL] Checking Antigravity releases...')`, объявление пути installPath (`let X=t!=null?t:Ac()`) и присваивание флага перед сообщением `Release channel change detected`, после чего подставляет найденные имена в инъекцию. Guard возвращает уже скачанный бинарь в формате `{installPath, fellBackToExisting}` (как ожидает современный `hd()`), а флаг смены канала принудительно выставляется в `false`. Старый неминифицированный формат (`lastInstalledUrl`, `manifestFetched`) продолжает поддерживаться.

#### Дополнительно — патч скачанного бинаря

Сразу после патча `extension.js` патчер предлагает применить agy-патч (см. выше) к скачанному расширением бинарю `~/.gemini/bin/antigravity` (или `~/.gemini/bin/agy`) — он содержит ту же проверку eligibility.

**Детали:**
- Резервная копия: `extension.js.vscodebak` рядом с оригиналом; stale-бэкапы автоматически обновляются.
- Обнаружение уже применённого патча по наличию инъекции и `const isChannelChanged = false;`.
- Откат: кнопка **Restore** на карточке VS Code Extension восстанавливает `extension.js` из `.vscodebak`, а также бинарь `~/.gemini/bin` из `.agybak`.
- После патча требуется перезагрузка окна VS Code (**Developer: Reload Window**).
- Поиск расширения: `~/.vscode/extensions`, `~/.vscode-insiders/extensions`, `~/.vscode-oss/extensions`, `~/.vscode-server/extensions`, `~/.vscode-server-insiders/extensions` (или каталог из env `VSCODE_EXTENSIONS`). При нескольких версиях выбирается самая свежая по mtime.

## ✅ Проверка совместимости патчей с новыми релизами

Репозиторий содержит четыре Rust integration-теста (`[[test]]` в `Cargo.toml`), которые скачивают актуальные сборки и проверяют, что сигнатуры/паттерны патчера всё ещё находятся в свежих версиях. Офлайн-часть (синтетика, литералы, discovery, кэш) запускается без сети и без загрузок:

| Тест | Что проверяет | Запуск |
|---|---|---|
| `test-agy` | Все бинари последнего релиза `google-antigravity/antigravity-cli` (linux/mac/windows × x64/arm64) | `cargo test --test agy_compat` |
| `test-vscode` | Последний VSIX `google.google-antigravity` из Marketplace: PART 1/2, детекция и идемпотентность патча, синтаксис JS через `node --check` | `cargo test --test vscode_compat` |
| `test-ide` | Последняя сборка Antigravity IDE (Standalone) с antigravity.google/download: `main.js`, патч, детекция, идемпотентность, `node --check` | `cargo test --test ide_compat` |
| `test-manager` | Последняя сборка Antigravity App с antigravity.google/download: гейт `language_server` (x64/ARM64), патч, версия из `app.asar` | `cargo test --test manager_compat` |

Офлайн-тесты без скачивания:
```bash
cargo test --test agy_compat -- --skip cli_release_compatibility
cargo test --test manager_compat -- --skip manager_release_compatibility
cargo test --test ide_compat -- --skip ide_release_compatibility
```

Тесты написаны на Rust и используют крейты из `Cargo.toml` (`ureq`, `tar`, `flate2`, `zip`, `lzma-rs`, `sha2`, `regex`, `serde_json`) и общий модуль `test-support/mod.rs`. Для экономии трафика можно задать кэш: `AGY_TEST_CACHE`, `AG_VSCODE_CACHE`, `AG_IDE_CACHE`, `AG_MANAGER_CACHE`; конкретную версию — `AGY_RELEASE_TAG`, `AG_VSCODE_VERSION`, `AG_IDE_VERSION`, `AG_MANAGER_VERSION`. Для IDE/Manager можно передать готовый архив или бинарь через `AG_IDE_ARCHIVE` / `AG_MANAGER_ARCHIVE` (например для macOS/Windows, где архивы не tar.gz). Подробности по добавлению новых гейтов — в `AGENTS.md` соответствующей папки теста.

Кэш IDE/Manager различает полный URL загрузки, поэтому архивы x64 и ARM64 не подменяют друг друга. Расширение VS Code при выборе `latest` скачивается заново; тест выводит фактическую версию из VSIX. Для повторного использования кэша расширения задайте конкретную `AG_VSCODE_VERSION`.

Проверено **29.12.2026** для патчера **1.4.0** (метод `ineligible → inexigible` из ag-unblock-rs): **Antigravity CLI 1.6.5** (все 6 архивов релиза: Linux/macOS/Windows × x64/ARM64), **Antigravity App / Manager 2.43.1** (`language_server`, Linux x64, архив `.deb`), **Antigravity IDE (Standalone) 2.10.0** (`main.js`, Linux x64/ARM64) и **расширение VS Code 1.14.0** (`extension.js`). Проверяются применение патча, распознавание результата и повторное применение; для бинарей и IDE — также побайтово точный откат, для JavaScript — `node --check`. Это проверка совместимости локальных файлов, а не доступности Google API для конкретного аккаунта.

## 🔍 Логика поиска файла

Патчер ищет `main.js` в следующем порядке:

1. Аргумент командной строки (путь к директории или напрямую к `main.js`).
2. Текущая директория (`./main.js`).
3. Автоматический поиск по стандартным путям:
   - **Windows:**
     - `%LOCALAPPDATA%\Programs\Antigravity IDE`
   - **Linux:**
     - `/usr/share/antigravity-ide`
     - `/opt/Antigravity IDE`
     - `/opt/Antigravity IDE/resources/app/out`
   - **macOS:**
     - `/Applications/Antigravity IDE.app/Contents/Resources/app`
     - `~/Applications/Antigravity IDE.app/Contents/Resources/app`
4. Реестр Windows (ключ `{AA73B3E3-C6C8-45C8-B1DC-4AE56C751432}_is1` в `HKCU` и `HKLM`: `SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\`).

Внутри найденной директории проверяются пути:
- `resources/app/out/main.js`
- `resources/app/main.js`
- `out/main.js` (macOS)
- `main.js` (если путь указан напрямую)

На macOS патчер также принимает путь к `.app`-бандлу напрямую — `Contents/Resources/app/out/main.js` ресолвится автоматически.

### Поиск Antigravity CLI (`agy`)

Бинарь `agy` (`agy.exe` на Windows) ищется location-agnostic — по `PATH` и стандартным каталогам, без хардкодных путей/версий:

1. Аргумент командной строки или кнопка **Set path** на карточке Antigravity CLI (путь к файлу `agy`/`agy.exe` или к папке).
2. `PATH` (`which::which("agy")`).
3. Стандартные каталоги:
   - **Windows:** `%LOCALAPPDATA%`, `%PROGRAMFILES%`, `%PROGRAMFILES(X86)%`, `%ProgramData%`, `%APPDATA%` (+ подпапки `Programs`), scoop (`%USERPROFILE%\scoop\apps`, `%SCOOP%\apps`). Шаблоны: `agy/bin/agy.exe`, `agy/*/bin/agy.exe` (scoop version-dirs), `agy*/agy.exe`.
   - **Linux/macOS:** `/usr/local/bin`, `/usr/bin`, `/opt/antigravity/bin`, `/opt/antigravity`, `~/.local/bin`, `~/bin`.
   - **Termux/Android:** `$PREFIX/bin` (например `/data/data/com.termux/files/usr/bin`) — добавляется только на Android (Termux), если переменная окружения `PREFIX` задана. На других Unix-системах `PREFIX` игнорируется (её иногда выставляют сборочные окружения).

Если найдено несколько копий (например, scoop с несколькими версиями), выбирается самая свежая по mtime.

### Поиск расширения Google Antigravity (VS Code)

Файл `extension.js` расширения `google.google-antigravity` ищется в следующих каталогах (первым — переопределение через env `VSCODE_EXTENSIONS`):

1. Аргумент командной строки или кнопка **Set path** на карточке VS Code Extension (путь к `extension.js`, каталогу расширения `google.google-antigravity-*` или корню `extensions`).
2. `~/.vscode/extensions`
3. `~/.vscode-insiders/extensions`
4. `~/.vscode-oss/extensions`
5. `~/.vscode-server/extensions` (remote-сервер)
6. `~/.vscode-server-insiders/extensions`

Внутри каталога расширений ищутся папки по маске `google.google-antigravity-*`; при нескольких версиях выбирается самая свежая по mtime. Ожидаемый файл — `extension.js` в корне каталога расширения.

### Поиск бинаря `~/.gemini/bin`

Бинарь, скачиваемый расширением (используется только кнопкой **Patch** на карточке Antigravity VS Code Extension), ищется в `~/.gemini/bin`: `antigravity.exe`/`agy.exe` на Windows, `antigravity`/`agy` на POSIX. Если бинаря там нет, но расширение ещё ни разу не запускалось — патчер подскажет запустить расширение в VS Code один раз, чтобы оно скачало бинарь.

## 🔎 Определение версии Antigravity IDE

| Платформа | Метод определения версии |
|---|---|
| **Windows** | Реестр: `DisplayVersion` из ключа `{AA73B3E3-...}_is1` |
| **Linux (deb)** | `dpkg-query -W antigravity-ide` |
| **Linux (rpm)** | `rpm -q --queryformat %{VERSION} antigravity-ide` |
| **Linux (portable/snap/flatpak)** | `package.json` рядом с `main.js` |
| **macOS** | `package.json` в `Antigravity IDE.app/Contents/Resources/app/` |

Если версия не определена, патчер предлагает продолжить без проверки. Если версия ниже `2.1.1` — предупреждает и также предлагает выбор.

## 🔒 Проверка уже применённого патча

Перед патчингом патчер проверяет, не был ли файл уже пропатчен:
- **IDE (`main.js`)** — по маркеру `/*ag-unblock:...*/` (и по старому `resetIsTierGCPTos(),true`);
- **бинари (`language_server`, `agy`)** — по отсутствию `ineligible` при наличии `inexigible`. Частично пропатченный файл (есть оба литерала) считается UNPATCHED — оставшиеся вхождения допатчиваются. Если ни одного литерала нет, патч отказывается писать (неизвестная версия).

## 🛡️ Повышение прав

- **Windows**: автоматический UAC-запрос через `ShellExecuteW` с параметром `runas` (отключается переменной `SKIP_ELEVATION=1`). Корректно обрабатывает пути с пробелами.
- **Linux / macOS**: запускайте патчер через `sudo`, если целевые файлы принадлежат root (например `/Applications/*.app` или системные установки). Приложение работает с домашним каталогом исходного пользователя (`SUDO_USER`/`SUDO_UID`), а не `/root`.

## 🍎 Особенности macOS

### Переподпись `.app` после патча

Любое изменение файла внутри подписанного `.app`-бандла нарушает code signature. Electron-приложения с включённым Hardened Runtime (Antigravity IDE — одно из них) после этого **не запускаются** на macOS — до того, как Gatekeeper вообще покажет пользователю диалог.

Чтобы `.app` продолжал работать, патчер после `do_patch` и `do_restore` автоматически выполняет:

```bash
codesign --force --deep --sign - /path/to/Antigravity\ IDE.app
xattr -dr com.apple.quarantine /path/to/Antigravity\ IDE.app
```

`--sign -` — ad-hoc подпись (без Developer ID). Этого достаточно для локального запуска приложения. Notarization не требуется.

Требуется установленный `codesign` — он идёт в составе **Xcode Command Line Tools**:
```bash
xcode-select --install
```

### Ошибка "Operation not permitted" при патчинге

Если вы столкнулись с ошибкой `[!] Backup error: [Errno 1] Operation not permitted: '/Applications/Antigravity IDE.app/Contents/Resources/app/out/main.js.bak'`:

1. Добавьте для терминала разрешение на полный доступ к диску: **Системные настройки → Конфиденциальность и безопасность → Полный доступ к диску** (System Settings → Privacy & Security → Full Disk Access).
2. Снимите карантин с приложения командой:
   ```bash
   sudo xattr -rd com.apple.quarantine /path/to/Antigravity\ IDE.app
   ```

### Если приложение не запускается после патча

1. Убедись, что `codesign` доступен: `which codesign`.
2. Проверь, что `.app` был переподписан: `codesign -dv /Applications/Antigravity\ IDE.app 2>&1 | grep Authority` — должен быть `Signature=adhoc`.
3. Если macOS всё равно блокирует: `Системные настройки → Конфиденциальность и безопасность` — внизу будет кнопка «Открыть всё равно».

## ⚙️ Требования

- **Rust** stable (edition 2024; рекомендуется актуальный stable, GPUI требует свежий тулчейн)
- **GUI**: [GPUI](https://github.com/zed-industries/gpui) 0.3 (`gpui` + `gpui_platform`). GUI вынесен в необязательную фичу Cargo `gui` (включена по умолчанию). Для сборок без окна (Termux/Android, headless-серверы) фичу отключают: `--no-default-features` — остаётся только консольный интерфейс.
- **Системные зависимости для сборки/запуска GPUI** (только при включённой фиче `gui`):
  - **Windows** — Visual Studio Build Tools (MSVC) + Windows SDK.
  - **Linux** — X11/Wayland/Vulkan dev-библиотеки: `libxkbcommon-dev`, `libwayland-dev`, `libx11-dev`, `libxcb1-dev`, `libvulkan-dev`, `libfontconfig1-dev`, `libfreetype6-dev`, `pkg-config`, `clang`, `libclang-dev`.
  - **macOS** — Xcode Command Line Tools (`codesign`, `lipo`).
- **Сборка без GUI (Termux/Android)** — нужен только Rust и C-тулчейн (`clang`); системные зависимости GPUI не требуются.
- **ОС**:
  - **Windows** — полная поддержка автопоиска через реестр и UAC.
  - **Linux** — автопоиск в `/usr/share/antigravity-ide`, определение версии через `dpkg`/`rpm`/`package.json`, запуск через `sudo` при необходимости.
  - **macOS** — автопоиск в `/Applications/Antigravity IDE.app` и `~/Applications/Antigravity IDE.app`, определение версии через `package.json`, ad-hoc переподпись через `codesign`.
  - **Termux/Android (aarch64)** — только CLI-режим (без GPUI-окна); автопоиск `agy` в `$PREFIX/bin`.
- **Минимальная версия Antigravity 2.0**: `2.5.0`
- **Минимальная версия Antigravity IDE**: `2.1.1`
- **Поддерживаемые версии**: `2.3.0` и выше для Antigravity 2.0, `2.1.1` и выше для IDE

## 🛠️ Сборка

Проект собирается стандартным Cargo:

1. **Установите Rust stable** (edition 2024):
   ```bash
   rustup update stable
   ```

2. **Сборка release-бинарника:**
   ```bash
   cargo build --release
   ```
   Готовый файл: `target/release/open-ag-patcher` (`open-ag-patcher.exe` на Windows). На Windows в exe автоматически встраиваются иконка и метаданные версии, а консольное окно не открывается.

3. **Запуск:**
   ```bash
   cargo run --release
   # или
   ./target/release/open-ag-patcher
   ```

4. **Кросс-платформенные артефакты (как в CI):**
   * **Windows x64 / ARM64:** `cargo build --release --target x86_64-pc-windows-msvc` / `aarch64-pc-windows-msvc`.
   * **Linux x64 / ARM64:** установите зависимости GPUI (см. «Требования») и выполните `cargo build --release`.
   * **macOS Universal2:**
     ```bash
     rustup target add aarch64-apple-darwin x86_64-apple-darwin
     cargo build --release --target aarch64-apple-darwin
     cargo build --release --target x86_64-apple-darwin
     lipo -create target/aarch64-apple-darwin/release/open-ag-patcher target/x86_64-apple-darwin/release/open-ag-patcher -output Open_AG_Patcher_macOS
     lipo Open_AG_Patcher_macOS -verify_arch x86_64 arm64
     ```
   * **Termux / Android (arm64):** CLI-only сборка без GPUI — см. подсекцию ниже.

### Termux / Android (CLI-only)

GPUI не собирается под Android, поэтому для Termux используется сборка без фичи `gui` (только консольный интерфейс). Логика патча (`ineligible` → `inexigible`) при этом не зависит от архитектуры и работает на `aarch64` наравне с десктопом.

**Вариант A — нативная сборка прямо на устройстве (Termux):**

```bash
pkg install rust clang
# из корня репозитория:
cargo build --release --no-default-features
# или через скрипт (сам подставит --no-default-features и соберёт нативно):
./build.sh --termux
```

Готовый бинарник: `target/release/open-ag-patcher` (или `dist/Open_AG_Patcher_Termux_arm64` после `./build.sh --termux`).

**Вариант B — кросс-сборка с Linux-машины через Android NDK:**

```bash
rustup target add aarch64-linux-android
# распакуйте Android NDK (например в $HOME/android-ndk-*) и укажите его:
export ANDROID_NDK_HOME="$HOME/android-ndk-r26b"   # или просто распакуйте в $HOME
# ./build.sh --termux сам найдёт NDK (ANDROID_NDK_HOME или $HOME/android-ndk-*)
# и выставит CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER, CC_..., AR_... —
# вручную экспортировать их не нужно. Если NDK не найден, скрипт остановится
# с подсказкой. Либо экспортируйте переменные вручную и соберите напрямую:
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=aarch64-linux-android24-clang
export CC_aarch64_linux_android=aarch64-linux-android24-clang
export AR_aarch64_linux_android=llvm-ar
cargo build --release --no-default-features --target aarch64-linux-android
# или: ./build.sh --termux   (сам выставит target, если host не aarch64-linux-android)
```

Артефакт: `target/aarch64-linux-android/release/open-ag-patcher` (скрипт копирует его в `dist/Open_AG_Patcher_Termux_arm64`).

> В CLI-only сборке команда `gui` (и запуск без аргументов, где GUI — значение по умолчанию) не открывает окно, а сразу запускает консольное меню с соответствующим подсказкой сообщением.

### Локальная сборка скриптами

Для быстрой сборки готового бинарника в `dist/`:

```bat
:: Windows (cmd)
build.bat
build.bat debug
build.bat --target aarch64-pc-windows-msvc
```

```powershell
# Windows (PowerShell)
.\build.ps1
.\build.ps1 -Profile debug
```

```bash
# Linux / macOS / Git Bash
chmod +x build.sh
./build.sh
./build.sh debug
./build.sh --target aarch64-unknown-linux-gnu
./build.sh --universal   # macOS universal2 (arm64 + x86_64)
./build.sh --termux      # Termux/Android arm64, CLI-only (без GPUI)
```

Скрипты проверяют наличие `cargo`, собирают выбранный профиль и копируют результат в `dist/` с именем вида `Open_AG_Patcher_Windows_x64.exe`, `Open_AG_Patcher_Linux_x64`, `Open_AG_Patcher_macOS_arm64` или `Open_AG_Patcher_Termux_arm64`. Дополнительные аргументы передаются в `cargo build`. Флаг `--termux` добавляет `--no-default-features` (сборка без GPUI) и, если хост не `aarch64-linux-android`, выставляет `--target aarch64-linux-android`; при кросс-сборке `build.sh` сам подставляет NDK-переменные линкера (`CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER`, `CC_...`, `AR_...`), находя NDK через `ANDROID_NDK_HOME` или `$HOME/android-ndk-*`, либо завершается с понятной подсказкой, если NDK не найден.

## Структура проекта

- `Cargo.toml` / `Cargo.lock` — манифест Rust-проекта, зависимости (GPUI, rustls/ureq, regex, serde и др.), фичи (`gui` — по умолчанию, включает GPUI; отключение даёт CLI-only сборку), профили сборки и `[[test]]` для четырёх compat-тестов.
- `.github/workflows/build-rust.yml` / `.gitlab-ci.yml` — CI-сборки для Windows (x64/ARM64), Linux (x64/ARM64), macOS и Termux/Android (arm64, CLI-only без GPUI).
- `.gitignore` / `.gitattributes` — игнорирование артефактов сборки, бэкапов и локальных файлов; нормализация переводов строк в скриптах.
- `build.rs` — встраивание иконки (`assets/icon.ico`, resource ID 1 — её же использует GPUI для окна) и version-info в Windows exe через `winresource`.
- `build.bat` / `build.ps1` / `build.sh` — скрипты локальной сборки (Windows cmd, PowerShell, Linux/macOS/Git Bash) с выкладкой артефакта в `dist/`.
- `LICENSE` — текст лицензии GPL-3.0.
- `src/main.rs` — точка входа: разбор аргументов, повышение прав (UAC на Windows только для GUI), запуск окна GPUI с сохранёнными границами и автоматический откат на интерактивное CLI-меню, если GUI недоступен (headless-сессия или ошибка OpenGL). На Windows собирается как GUI-приложение (`windows_subsystem = "windows"`) без окна CMD.
- `src/cli.rs` — CLI-режим и интерактивное меню: парсинг `--cli`/`--gui`, `--path`, `--lang`, `--no-node`, `AG_UNBLOCK_LANG`, команды `status`, `apply`, `revert`, `verify`, `flow-ext`, `add-path`, `support`, `help`, `version`, меню PATCH/RESTORE/TOOLS, подтверждения и captcha.
- `src/cli_ui.rs` — отрисовка консольного UI: подключение/настройка консоли на Windows (UTF-8, ANSI, attach к родительскому терминалу), цвета, рамки, баннер, панели отчётов, логи, сводка по целям, экран «О программе», промпты.
- `src/flow_ext.rs` — встроенное расширение для Google Flow (`manifest.json` + `flow-patch.js` с патчем ответов `batchexecute` в MAIN world), распаковка в `ag-unblock-flow-ext` и открытие папки.
- `src/net.rs` — сетевая диагностика для `verify`: DNS (IPv4/IPv6), TLS и сертификаты, GeoIP/Cloudflare trace, проверка loopback-редиректов и пробные запросы к gate-хостам и `oauth2.googleapis.com`; двуязычный вывод.
- `src/log_text.rs` — каталог `LogKey` и английские шаблоны логов, форматирование `{0}`-плейсхолдеров и декорирование строк.
- `src/lib.rs` — корневая библиотека: подключение модулей, `compare_versions`, `version_gte`, `is_valid_version`.
- `src/constants.rs` — версии, минимальные версии Antigravity, URL (GitLab, SourceForge, соцсети, первоисточники), GUID реестра, константы.
- `src/interaction.rs` — трейт `Interaction` (логи, подтверждения, captcha, отчёты), `LogLevel`, `OpReport` и `AutoInteraction` для тестов.
- `src/gui/` — модульный GUI-слой:
  - `app.rs` — состояние `AppView`, фоновые воркеры и события, анимации, действия патчинга/восстановления/verify/Flow, проверка обновлений, пользовательские пути, сохранение окна, копирование карты.
  - `models.rs` — модели `TargetCard`, `PathKind`, `LogContent`, `LogEntry`, `Modal`.
  - `theme.rs` — тёмная и светлая палитры (`Theme`, `ThemeKind`) и плавная интерполяция тем.
  - `settings.rs` — загрузка и сохранение `settings.json`: язык (с автоопределением системной локали), тема, границы окна и пользовательские пути.
  - `i18n.rs` — перечисление `Lang` (49 языков), `Region`, ключи `Text` и хелперы локализации.
  - `i18n/locales.rs`, `i18n/locales/*.rs` — 49 каталогов строк интерфейса.
  - `i18n/logs.rs`, `i18n/logs/*.rs` — 49 локализаций шаблонов логов.
  - `i18n/report.rs` — локализация текста отчётов операций.
  - `i18n/flags.rs`, `i18n/flags/*.png` — PNG-флаги стран для меню выбора языка (45 файлов).
  - `icons.rs` — SVG-иконки соцсетей, карты, копирования, темы, целей и встроенная иконка приложения.
  - `constants.rs` — реквизиты карты для блока доната.
  - `ui/mod.rs` — общий layout приложения, `Render for AppView` и кастомный скроллбар списка целей.
  - `ui/header.rs` — шапка с иконками-кнопками и тултипами (обновления, verify, Flow, тема, язык) и триггером меню языков.
  - `ui/lang_menu.rs` — выпадающее меню выбора языка с поиском и группировкой по регионам.
  - `ui/cards.rs` — карточки целей и их действия.
  - `ui/logs.rs` — панель вывода (кликабельные URL, копирование) и футер.
  - `ui/modals.rs` — модальные окна подтверждения, captcha, выбора пути, текстового ввода и «О программе».
  - `ui/about.rs` — окно «О программе» с описанием патчей, соцсетями, иконкой и блоком доната.
  - `ui/widgets.rs` — переиспользуемые виджеты (кнопки, иконки-кнопки, пилюли, флаги, карточки соцсетей и фич).
- `src/utils/` — системные утилиты:
  - `file.rs` — SHA-256, размеры и `format_bytes`, домашние каталоги (`SUDO_USER`), POSIX-права, бэкапы/удаление, macOS bundle/`chflags`/`xattr`/`codesign`.
  - `atomic.rs` — валидируемая запись бинарей и атомарная замена на POSIX.
  - `binary.rs` — общие операции бинарного патча (блокировка, бэкап `.agybak`, запись, копирование в `~/.local/bin`).
  - `literal.rs` — бинарный патч `ineligible` → `inexigible`, `LiteralGate`, статусы.
  - `admin.rs` — проверка/повышение прав (UAC), завершение процессов.
  - `captcha.rs` — математическая captcha для повторного патча.
  - `update.rs` — проверка обновлений SourceForge (RSS), открытие ссылок/issues, обработка ошибок патча.
- `src/ide/` — `discovery.rs` (поиск `main.js`, версия из реестра/dpkg/rpm/`package.json`, проверка минимальной версии) и `patcher.rs` (патч `isGoogleInternal`, `node --check`, чистка кэшей, бэкап/restore, переподпись macOS).
- `src/agy/` — `discovery.rs` и `patcher.rs`: поиск и бинарный патч Antigravity CLI (`agy`/`agy.exe`).
- `src/manager/` — `discovery.rs` и `patcher.rs`: поиск и бинарный патч Antigravity Manager (`language_server`/`language_server.exe`), чтение версии из `app.asar`.
- `src/vscode/` — `discovery.rs` и `patcher.rs`: поиск и патч расширения `google.google-antigravity` (`extension.js`) и скачанного им бинаря в `~/.gemini/bin`.
- `test-support/mod.rs` — общие helpers для интеграционных тестов (HTTP, кэш, распаковка tar.gz/zip/deb, `node --check`).
- `test-agy/cli_releases.rs`, `test-manager/manager_release.rs`, `test-ide/ide_release.rs`, `test-vscode/extension_release.rs` — Rust integration-тесты совместимости скачиваемых релизов; рядом с каждым лежит `AGENTS.md` с описанием гейта.
- `assets/icon.ico` — иконка приложения.

# 📜 Лицензия и атрибуция

Проект распространяется под лицензией GPL-3.0. Полный текст лицензии содержится в файле [`LICENSE`](LICENSE).

Часть изменений и решений в данном проекте основана на наработках репозитория [eligibility-antigravity-patcher](https://github.com/QNIX-Dev/eligibility-antigravity-patcher), распространяемого под лицензией MIT. Все интеграции и изменения выполнены с сохранением авторских прав и указанием первоисточника.

Начиная с версии 1.4.0 метод бинарного патча (`ineligible` → `inexigible`), формат JS-патча IDE с комментарием `/*ag-unblock:...*/` и подход к атомарной записи/откату перенесены из репозитория [kilobyt1/ag-unblock-rs](https://github.com/kilobyt1/ag-unblock-rs), распространяемого под лицензией GPL-3.0. Первоисточник указан в комментариях коду (`src/utils/literal.rs`, `src/ide/patcher.rs`) и в разделе «Что именно меняется».

---
# 💰 Поддержать автора
+ **SBER**: `2202 2050 1464 4675`
+ **USDT (TRC20)**: `TCcDWRKnafRAjZqzgYYn3ii28RXj2ZpuEA`
+ **USDT (BEP20)**: `0xE1b106D67F986c5367BfC7F83AaC54E8b7259a9b`
