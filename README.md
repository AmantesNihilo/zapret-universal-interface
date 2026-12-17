<p>
<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/readme/orbit-still.svg">
  <img src="docs/readme/orbit.svg" width="100%" alt="ZUI для Windows. Опять не грузится? Видео, голосовой чат и сообщения на одной орбите.">
</picture>
</p>

<p align="center"><strong>ZUI (Zapret Universal Interface)</strong> помогает обойти блокировки YouTube и Discord в Windows.<br>Подберите пресет Zapret для своей сети и подключите прокси Telegram, если он нужен.</p>

<p align="center">
  <a href="https://github.com/AmantesNihilo/zapret-universal-interface/releases/latest"><img src="docs/readme/download.svg" width="274" alt="Скачать для Windows: открыть последний релиз ZUI"></a>
  &nbsp;
  <a href="https://amantesnihilo.github.io/zapret-universal-interface/"><img src="docs/readme/site.svg" width="202" alt="Сайт проекта"></a>
</p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/readme/home-dark.png">
  <img src="docs/readme/home-light.png" width="100%" alt="Главная ZUI 2.3.0. Zapret и прокси Telegram выбраны для запуска. Сервисы пока выключены, кнопка «Включить» находится справа вверху.">
</picture>

<sub>Главная ZUI 2.3.0 · Демо-профиль. Кнопка «Включить» запускает Zapret и прокси Telegram вместе или по отдельности.</sub>

## Первый запуск

Откройте **Assets** в [последнем релизе](https://github.com/AmantesNihilo/zapret-universal-interface/releases/latest). Для ZUI 2.3.0 выбирайте один из двух файлов:

- **С установкой:** запустите `ZUI_2.3.0_x64-setup.exe`.
- **Без установки:** распакуйте `ZUI_2.3.0_portable.zip` целиком и откройте `ZUI.exe`.

Нужны Windows 10 или 11 (x64), [WebView2 Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/#download-section) и права администратора. Zapret не заменяет VPN, не меняет ваш IP-адрес и не обеспечивает анонимность.

### YouTube и Discord

Проверьте, какой набор настроек (пресет) подходит вашей сети. [Видеогайд по тестам](https://amantesnihilo.github.io/zapret-universal-interface/#tests)

1. На главной нажмите **«Настроить запрет» → Zapret Classic → «Продолжить»**.
2. Если Zapret уже работает, остановите его. Откройте **«Тесты» → «Выбрать пресеты»**, отметьте два варианта и нажмите **«Тестировать: 2»**.
3. В блоке **«Последние результаты»** нажмите значок документа **«Детали теста»**. Сравните результаты для нужного сервиса и примените подходящий пресет.
4. На главной отметьте **«Включать при запуске»** в карточке Zapret и нажмите **«Включить»**. Запустите видео на YouTube или зайдите в голосовой канал Discord.

> **Лента открывается, а ролик не играет?** В отчёте Classic посмотрите на строку «CDN / медиа». Даже высокий общий балл не гарантирует, что YouTube загрузит видео.

<details>
<summary><b>Тесты Classic и Zapret 2: в чём разница?</b></summary>

В режиме **Zapret Classic** ZUI сначала проверяет сеть без Zapret, затем повторяет проверки с каждым пресетом. Сравните результат с исходным состоянием сети. Если проверка не дала однозначного ответа, это ещё не значит, что сервис недоступен.

Для **Zapret 2** откройте **«Тесты» → «Сменить движок»**. В версии 2.3.0 есть режимы Flowseal «HTTP / пинг» и «DPI TCP 16–20». Здесь важны счётчики проверок и конкретные ошибки. ZUI тестирует движки отдельно.

Уже знаете рабочий вариант? Выберите его в **«Настройки» → Zapret** и добавьте в избранное. Тест можно пропустить.

</details>

### Telegram

1. В карточке **«Прокси Telegram»** отметьте **«Включать при запуске»**. Если нужен только Telegram, оставьте Zapret выключенным.
2. Нажмите **«Включить»**. Когда в карточке появится кнопка **Telegram**, нажмите её и подтвердите подключение в Telegram Desktop.

По умолчанию прокси работает на этом же компьютере. Адрес и порт можно проверить в **«Настройки» → Telegram**. Не публикуйте ссылку подключения: в ней есть секретный ключ.

## Помощь

<details>
<summary><b>Кнопка «Включить» недоступна или сервис не запустился</b></summary>

Убедитесь, что тест завершён и на главной отмечен хотя бы один сервис. Для Zapret также нужен выбранный пресет. В разделе **«Состояние»** на экране **«Состояние системы»** проверьте права, наличие движков и порт прокси. Журналы находятся в разделе **«Активность»**.

Для [сообщения об ошибке](https://github.com/AmantesNihilo/zapret-universal-interface/issues) укажите версии Windows и ZUI, тип сборки, движок, пресет и шаги воспроизведения. Если прикладываете **«Состояние» → «Отчет»**, сначала удалите личные данные, локальные пути, ключи и ссылки прокси.

</details>

<details>
<summary><b>Как обновиться и сохранить настройки</b></summary>

Откройте **«Настройки» → «Основное» → «Проверить обновления»**. Для ручного обновления сверьте контрольную сумму скачанного файла с `SHA256SUMS.txt` из того же релиза и полностью закройте ZUI, включая значок в трее.

- **Установленная версия:** запустите новый установщик и выберите текущую папку ZUI.
- **Portable:** распакуйте свежий ZIP в другую папку и скопируйте туда свою папку `data` из предыдущей версии.

При переходе на [2.3.0](https://github.com/AmantesNihilo/zapret-universal-interface/releases/tag/v2.3.0) заново выберите пресет, если пользовались Zapret 2.

</details>

<details>
<summary><b>Как запустить проект из исходников</b></summary>

Установите Git, Node.js с npm и [компоненты Tauri 2 для Windows](https://v2.tauri.app/start/prerequisites/), включая Rust с MSVC. В PowerShell:

```powershell
git clone --branch v2.3.0 https://github.com/AmantesNihilo/zapret-universal-interface.git
cd zapret-universal-interface
npm.cmd ci
npm.cmd run tauri dev
```

Команда `npm.cmd run dev` запускает только интерфейс Svelte, без команд Tauri и управления сервисами. Не запускайте одновременно рабочую и тестовую копии на одних портах.

</details>

<details>
<summary><b>Авторы компонентов и лицензии</b></summary>

- Движки: [bol-van/zapret](https://github.com/bol-van/zapret) и [bol-van/zapret2](https://github.com/bol-van/zapret2).
- Пресеты и списки: [Flowseal](https://github.com/Flowseal/zapret-discord-youtube) и klondike0x / zapret2-youtube-discord.
- Прокси Telegram: [tg-ws-proxy](https://github.com/Flowseal/tg-ws-proxy) и [Rust-порт](https://github.com/valnesfjord/tg-ws-proxy-rs).
- Проверки: [dpi-checkers](https://github.com/hyperion-cs/dpi-checkers) и Howdyho / DiscordFIX.

У сторонних движков, WinDivert, библиотек и пресетов свои условия лицензирования.

</details>

---

[Сайт проекта](https://amantesnihilo.github.io/zapret-universal-interface/) · [Исходный код](https://github.com/AmantesNihilo/zapret-universal-interface) · [Релизы](https://github.com/AmantesNihilo/zapret-universal-interface/releases) · [Лицензия ZUI: MIT](https://github.com/AmantesNihilo/zapret-universal-interface/blob/main/LICENSE)
