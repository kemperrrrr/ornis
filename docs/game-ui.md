# Игровой интерфейс: текст, шрифты и элементы HUD (issues #496, #497)

> Статус: реализовано в `crates/ui-web` (компоненты и модель) и
> `crates/editor-web` (игровой корень `/game`). Хост: оверлей WebView поверх
> 3D-сцены; нативный рантайм — по спайкам `PLAN.md` §j.

## Слои

```
движок (editor-web transport / shell IPC)
        │  ToUi::Lines / Widgets / Log / Open / Close / Checked
        ▼
  HudModel (ui-web)  ──  HudView (Dioxus)  ──  CSS (editor-v2/game.css)
        ▲                       │
        └─ ToEngine::Pressed / Toggled / Scrolled / Dismissed
```

* `crates/ui-web` — компоненты и модель: `text` (стилизованные фрагменты,
  перенос по ширине), `widget` (дерево элементов), `hud` (редуктор),
  `message` (словарь сообщений + JSON-кодеки + `Bridge::pair()`),
  `style` (CSS-помощники, 9-patch, якоря), `components` (Dioxus-вью).
  В компонентах нет браузерных API: события Dioxus превращаются в
  `UiAction`, а платформенная часть живёт в хосте.
* `crates/editor-web/src/editor/game.rs` — игровой корень: тот же сессионный
  мост, что у редактора, переводит снапшоты движка в `ToUi`, а действия HUD
  — в обычные команды (`create_entity`, `select`, play/pause).

## Запуск демо

```sh
cargo xtask editor                 # собирает editor-v2/pkg и pkg-web
cargo run --features editor-only   # сервер на 127.0.0.1:3420
# открыть http://127.0.0.1:3420/?root=game
```

В Chrome вьюпорт рисуется WASM-модулем; в нативном шелле сцена рисуется
wgpu-слоем под прозрачной областью WebView (`PLAN.md` §j). HUD не зависит от
камеры: координаты экранные.

## Шрифты и кириллица

`@font-face` объявляется компонентом `FontFaces` (Rust) из собранного
`Inter-Regular.woff2`/`.ttf`; стек `"Inter", system-ui, sans-serif` даёт
кириллице системный фолбэк (в бандле Inter её нет). Перенос считает символы
(`char`), не байты, поэтому русский текст переносится корректно.

## Указатель и модальные окна

* Оверлей `pointer-events: none`; интерактивные элементы (кнопка, флажок,
  прокрутка, подложка окна) включают `pointer-events: auto`. Нажатия над
  пустой областью уходят сцене.
* `HudModel::interact` игнорирует действия вне открытого модального окна
  (`modal_covers`), подложка окна перехватывает нажатия.
* Прокрутка управляется смещением контента (отрицательный `margin-top`),
  а не браузерным `scrollTop`: смещение знает модель и его можно тестировать.

## Проверки

* `cargo test -p ornis-ui-web` — перенос текста (включая кириллицу),
  сохранение стилей фрагментов при переносе, редуктор HUD (захват ввода
  модалкой, прокрутка с ограничением), обмен сообщениями по мосту.
* `crates/ui-web/tests/hud_flow.rs` — сквозной поток «движок → текст →
  действие → движок».
* `crates/ui-web/tests/text_golden.rs` — эталонный кадр текста: растеризация
  перенесённых строк тем же Inter через `ab_glyph` и сравнение с
  `tests/golden/text_frame.png` с допуском. Перегенерация:
  `ORNIS_UPDATE_GOLDEN=1 cargo test -p ornis-ui-web --test text_golden`.
* `cargo test -p ornis-editor-web` — маппинг снапшотов движка в HUD и
  кодирование действий.

## Ограничения

* Пиксельный эталон рисует текст нашим растеризатором, а не WebView: у CI нет
  браузера. Живой кадр в WebView проверяется вручную через демо выше
  (по аналогии с `docs/WASM_PIXEL_E2E.md`).
* Нативный HUD по-прежнему требует IPC-транспорта фронтенда в шелле (сейчас
  `editor-web` говорит с движком по HTTP; мост `window.ipc` в шелле уже есть).
