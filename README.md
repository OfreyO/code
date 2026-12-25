<p align="center">
  <img src="apps/app-frontend/src/assets/branding/curserinth-mark.svg" width="92" height="92" alt="">
</p>

<h1 align="center">Curserinth</h1>

<p align="center">
  Лаунчер Minecraft Java Edition с каталогами Modrinth и CurseForge.<br>
  <a href="https://github.com/OfreyO/code/releases/latest"><strong>Скачать для Windows x64</strong></a> ·
  <a href="README.en.md">English</a> ·
  <a href="#сборка">Сборка</a>
</p>

Curserinth — независимый форк [Modrinth App](https://github.com/modrinth/code/tree/main/apps/app). В одной сборке можно использовать моды из обоих каталогов. При переключении источника сохраняются выбранная сборка и расположение элементов управления.

## Установка

1. Откройте [последний релиз](https://github.com/OfreyO/code/releases/latest) и скачайте установщик `Curserinth_1.0.0_x64-setup.exe`. Для запуска без установки выберите `Curserinth.exe`. Оба варианта сохраняют данные в AppData.
2. Войдите в аккаунт Microsoft с лицензией Minecraft Java Edition. Создайте сборку и выберите версию игры и загрузчик модов.
3. Чтобы подключить CurseForge, откройте **Настройки → CurseForge** и введите свой [ключ CurseForge Core API](https://console.curseforge.com/). Для Modrinth этот ключ не нужен.
4. В сборке нажмите **Найти проекты**, выберите каталог и нажмите **Установить**. Лаунчер подберёт совместимую версию и обязательные зависимости. Для выбора конкретного выпуска откройте карточку проекта.

Файлы релиза не подписаны. Сверить контрольную сумму можно командой `Get-FileHash .\Curserinth.exe -Algorithm SHA256` и файлом `SHA256SUMS.txt` из того же релиза.

## Что изменилось

- **Управление контентом.** В общем списке видны авторы и версии модов CurseForge. Доступны обновление, смена версии и распознавание ранее установленных файлов.
- **Интерфейс.** Оранжевые акценты, собственное оформление, сворачиваемая лента новостей. Рекламные блоки убраны.
- **Отдельные данные.** По умолчанию используется `%APPDATA%\CursedrinthApp`. Написание имени папки сохранено для совместимости. Схема ссылок форка — `curserinth://`. Установщик оставляет ссылки `modrinth://` и ассоциацию `.mrpack` оригинальному приложению.
- **Обновления.** Обновления модов доступны в лаунчере. Новые версии самого Curserinth устанавливаются вручную из [Releases](https://github.com/OfreyO/code/releases).

## Приватность и ограничения

В лаунчере отключены аналитика использования, отчёты Sentry и отправка игрового времени. Для входа, поиска, проверки обновлений и загрузок нужны сетевые запросы. Для распознавания модов CurseForge получает числовые отпечатки файлов. Настройки самого Minecraft и сторонних модов действуют отдельно.

Ключ CurseForge сохраняется в локальной базе лаунчера. Вместо сохранения в настройках можно задать переменную окружения `CURSEFORGE_API_KEY` перед запуском. Не публикуйте ключ, базу `app.db` и её резервные копии.

Если автор ограничил сторонние загрузки, лаунчер предложит скачать файл вручную. Сортировка Relevance учитывает популярность и совпадение названия в пределах страницы. Порядок результатов может отличаться от сайта CurseForge.

## Сборка

Для Windows x64 понадобятся Node.js и pnpm версий из [`.nvmrc`](.nvmrc) и [`package.json`](package.json), Rust из [`rust-toolchain.toml`](rust-toolchain.toml) и [зависимости Tauri для Windows](https://v2.tauri.app/start/prerequisites/).

Из корня репозитория в PowerShell выполните

```powershell
pnpm install --frozen-lockfile
$env:SQLX_OFFLINE = 'true'
Set-Location apps/app
pnpm exec tauri build --config tauri-release.conf.json --bundles nsis --ci -- --locked
```

Приложение появится в `target/release`, установщик — в `target/release/bundle/nsis`. Ключ CurseForge для сборки не требуется.

## Авторы и лицензия

Основа проекта — [modrinth/code](https://github.com/modrinth/code). Изменения форка поддерживает [OfreyO](https://github.com/OfreyO). Curserinth не является официальным продуктом Modrinth, CurseForge, Mojang или Microsoft.

Код [настольного приложения](apps/app/LICENSE) и [интерфейса](apps/app-frontend/LICENSE) распространяется по GPL-3.0-only. Для других частей монорепозитория действуют собственные лицензии. См. [COPYING.md](COPYING.md).
