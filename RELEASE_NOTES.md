> 💡 **Релиз 8.2.17** - *Полная поддержка фонового режима Android через Foreground-сервис, управление уведомлением, защита от оптимизации батареи и бесшовное восстановление интерфейса*

---

## Русский

### 🚀 Ключевые исправления и улучшения (STORM SWITCH BOX 8.2.17)
- 🌟 **[Фоновый Foreground-сервис (`StormBackgroundService.kt`, `AndroidManifest.xml`)]**: Обработка локальной очереди (`executeQueueBatch`), загрузки и сборки RuTracker (`bgPipelineTasks`), раздачи BitTorrent, HTTP-сервер DBI/Tinfoil и скачивание обновлений APK теперь работают внутри процесс-глобального `StormBackgroundService` (`specialUse|dataSync`, `stopWithTask="false"`) с удержанием `PARTIAL_WAKE_LOCK` и `WifiLock`. Переключение на другие приложения, выключение экрана или поворот больше не останавливают задачи.
- 🌟 **[Интерактивное уведомление и защита API 26-36 (`StormBackgroundService.kt`)]**: Добавлено постоянное уведомление о прогрессе с троттлингом 450 мс и кнопками управления (`Пауза`, `Продолжить`, `Отмена`, `Остановить службы`), отдельные оповещения о завершении или ошибке в фоне, а также обработчики `onTimeout` (Android 15/16) и `onTaskRemoved`.
- 🌟 **[Жизненный цикл, настройки батареи и локализация (`MainActivity.kt`, `StormLocalization.kt`, `StormBackgroundStateTest.kt`)]**: Включены `launchMode="singleTask"` и расширенные `configChanges`; кнопка "Назад" при активных задачах сворачивает приложение через `moveTaskToBack(true)`; потоки отвязаны от View `Activity`; добавлена карточка настроек **"3. Фоновый режим и оптимизация батареи"** с запросом `ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS` и разрешений уведомлений, 21 строка на всех 11 языках и юнит-тесты `StormBackgroundStateTest.kt` (14/14 пройдено).

<details>

<summary><b>📋 Полный список изменений (нажмите, чтобы развернуть)</b></summary>

- 🔹 **[StormBackgroundService.kt]**: Процесс-глобальный Foreground-сервис с `WorkSnapshot`, `NotificationSummary`, `PARTIAL_WAKE_LOCK`/`WifiLock`, действиями в шторке уведомлений и фоновыми оповещениями о завершении.
- 🔹 **[AndroidManifest.xml]**: Разрешения `FOREGROUND_SERVICE_SPECIAL_USE` и `REQUEST_IGNORE_BATTERY_OPTIMIZATIONS`, регистрация `.StormBackgroundService`, `singleTask` и расширенный `configChanges` для `.MainActivity`.
- 🔹 **[MainActivity.kt]**: Интеграция очереди, RuTracker, раздач, DBI-сервера и обновлений APK с сервисом, безопасный `onBackPressed`/`onDestroy`/`onResume`, карточка настроек фонового режима и исключения батареи.
- 🔹 **[StormLocalization.kt & StormBackgroundStateTest.kt]**: Добавлена 21 строка перевода для 11 языков и 3 юнит-теста логики фоновых блокировок, уведомлений и троттлинга (`8.2.17`, `versionCode = 8217`).

</details>

---

<details>

<summary><b>🌐 English Changelog (click to expand)</b></summary>

### 🚀 Key Improvements & Fixes (STORM SWITCH BOX 8.2.17)

- 🔸 Implemented full Android background execution via `StormBackgroundService` (`specialUse|dataSync`, `android:stopWithTask="false"`), keeping local queue batches, RuTracker P2P downloads/builds, BitTorrent seeding, DBI HTTP server, and APK updates alive across app switches, screen off, and configuration changes with `PARTIAL_WAKE_LOCK` + `WifiLock`.
- 🔸 Added throttled (`450 ms`) foreground progress notification with `Pause`, `Resume`, `Cancel`, and `Stop servers` actions, background completion/error notifications, `onTimeout` (API 35+), and `onTaskRemoved` persistence guards.
- 🔸 Updated `MainActivity` (`singleTask`, expanded `configChanges`, `onBackPressed` -> `moveTaskToBack(true)`, safe `onDestroy`/`onResume` rebinding, non-daemon workers) and added Settings Card "3. Фоновый режим и оптимизация батареи" with 1-tap `ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS` and notification settings.
- 🔸 Added 21 11-language entries in `StormLocalization.kt`, unit tests in `StormBackgroundStateTest.kt` (14/14 passing), and bumped Windows/Android versions to `8.2.17` / `versionCode = 8217`.

</details>

---

## English

- Added full Android background mode (`StormBackgroundService`, `FOREGROUND_SERVICE_SPECIAL_USE | DATA_SYNC`, `PARTIAL_WAKE_LOCK`, `WifiLock`), interactive progress notifications with Pause/Resume/Cancel controls, `moveTaskToBack` on Back press while tasks run, and a Battery Optimization settings card (`8.2.17`, `versionCode = 8217`).

## Deutsch

- Vollstandigen Android-Hintergrundmodus hinzugefugt (`StormBackgroundService`, `PARTIAL_WAKE_LOCK`, `WifiLock`), interaktive Fortschrittsbenachrichtigung mit Pause/Fortsetzen/Abbrechen, minimieren per Zuruck-Taste bei aktiven Aufgaben und Einstellungs-Karte fur Akku-Optimierung (`8.2.17`, `versionCode = 8217`).

## Français

- Ajout du mode arriere-plan Android complet (`StormBackgroundService`, `PARTIAL_WAKE_LOCK`, `WifiLock`), notifications de progression avec boutons Pause/Reprendre/Annuler, mise en arriere-plan lors d'un appui sur Retour pendant une tache active et carte Batterie dans les parametres (`8.2.17`, `versionCode = 8217`).

## 简体中文

- 新增完整 Android 后台运行支持 (`StormBackgroundService`、`PARTIAL_WAKE_LOCK`、`WifiLock`)：切出应用或熄屏后队列、RuTracker 下载/打包、做种与 DBI 服务持续运行，支持通知栏暂停/继续/取消与设置中的电池优化白名单卡片 (`8.2.17`, `versionCode = 8217`)。

## 한국어

- 완전한 Android 백그라운드 실행 지원 추가 (`StormBackgroundService`, `PARTIAL_WAKE_LOCK`, `WifiLock`): 다른 앱으로 전환하거나 화면이 꺼져도 대기열, RuTracker 다운로드/빌드, 시딩 및 DBI 서버가 계속 실행되며 알림 제어 버튼과 배터리 최적화 설정 카드를 제공합니다 (`8.2.17`, `versionCode = 8217`).

## 日本語

- Android のバックグラウンド実行を完全サポート (`StormBackgroundService`、`PARTIAL_WAKE_LOCK`、`WifiLock`): 他アプリへの切り替えや画面消灯時でもキュー処理・RuTracker ダウンロード/ビルド・シード・DBI サーバーが継続動作し、通知アクションとバッテリー最適化設定カードを追加しました (`8.2.17`, `versionCode = 8217`)。

## Español

- Anadido soporte completo en segundo plano para Android (`StormBackgroundService`, `PARTIAL_WAKE_LOCK`, `WifiLock`), notificaciones interactivas de progreso con Pausar/Reanudar/Cancelar, paso a segundo plano al pulsar Atras con tareas activas y tarjeta de optimizacion de bateria (`8.2.17`, `versionCode = 8217`).

## Italiano

- Aggiunto supporto completo in background per Android (`StormBackgroundService`, `PARTIAL_WAKE_LOCK`, `WifiLock`), notifiche interattive di avanzamento con Pausa/Riprendi/Annulla, riduzione in background con Indietro durante attivita in corso e scheda Ottimizzazione batteria nelle impostazioni (`8.2.17`, `versionCode = 8217`).

## Português

- Adicionado suporte completo em segundo plano para Android (`StormBackgroundService`, `PARTIAL_WAKE_LOCK`, `WifiLock`), notificacoes interativas de progresso com Pausar/Continuar/Cancelar, minimizacao com o botao Voltar durante tarefas ativas e cartao de Otimizacao de bateria nas configuracoes (`8.2.17`, `versionCode = 8217`).

## हिन्दी

- Android के लिए पूर्ण बैकग्राउंड सपोर्ट जोड़ा गया (`StormBackgroundService`, `PARTIAL_WAKE_LOCK`, `WifiLock`): दूसरे ऐप पर जाने या स्क्रीन बंद होने पर भी कतार, RuTracker डाउनलोड/बिल्ड, सीडिंग और DBI सर्वर चलते रहते हैं, साथ ही नोटिफिकेशन नियंत्रण और बैटरी ऑप्टिमाइज़ेशन कार्ड जोड़ा गया (`8.2.17`, `versionCode = 8217`)।

---

<details>

<summary><b>📦 Файлы и вложения к релизу (нажмите, чтобы развернуть)</b></summary>

- 🖥️ **`STORM_SWITCH_BOX_8.2.17_Setup.exe`** (`219,92 МБ`, SHA-256: `23D98416448977D5555E62C32B43C78F5716E2D51E33653B48AC2D1ABECBBDD1`) - официальный установщик для Windows 10/11 x64 с цифровой подписью `CN=STORM TEAM` (включает `.NET` runtime, сертификат `STORM_Certificate.cer` и все инструменты).
- 📦 **`STORM_SWITCH_BOX_8.2.17_win-x64.zip`** (`151,47 МБ`, SHA-256: `6E32C658E361B3490A1E4270607D5E62A3A4D5105DA33F41AB8D16E795451A5C`) - портативная автономная сборка Windows x64 без установки.
- 📱 **`STORM_SWITCH_BOX_8.2.17.apk`** (`14,50 МБ`, SHA-256: `B204A074DCC47EE92CD9BAC4E2F7B8EF8057D5F3A8CF6A6D68C5D36663DFF3FF`) - сборка для Android 8.0+ (`minSdk 26`, `arm64-v8a` и `x86_64`, подпись `CN=STORM SERTIFICATE`).
- 🛡️ **Контроль целостности**: Все бинарные файлы собраны из официального исходного кода, подписаны сертификатами проекта и проверены перед публикацией.

</details>
