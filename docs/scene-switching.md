# Переключение игровых экранов и переходы (#502)

Ornis предоставляет объектный API для игровых экранов (главное меню, уровень, экран загрузки, game over) с плавными полноэкранными переходами, без табличного ECS-бойлерплейта.

## Основные типы

- `ornis_app::GameScreen` — трейт для одного экрана (`struct`), с тремя колбэками:
  - `on_enter(&mut self, ctx: &mut ScreenContext<'_>)` — наполнить мир сценой, светом, камерой.
  - `on_update(&mut self, ctx: &mut ScreenContext<'_>, dt: Seconds)` — логика кадра и запрос перехода.
  - `on_exit(&mut self, ctx: &mut ScreenContext<'_>)` — финализация перед очисткой. Запросы переключения из `on_exit` игнорируются с предупреждением в `stderr`, поскольку переход уже выполняется.
- `ornis_app::ScreenContext` — контекст колбэков: доступ к `world`/`world_mut`, `input`, загрузке ассетов экрана (`load`, `track_asset`), состоянию между уровнями (`state`, `state_mut`, `set_state`) и запросам перехода (`switch_to`, `switch_with`, `switch_via_loading`).
- `ornis_gameplay::Transition` — `Transition::Instant` (по умолчанию) или `Transition::fade(half_duration)` / `Transition::fade_black(out, in)` с цветом `FadeColor` (linear RGB).
- `ornis_app::SceneLoader` — загрузчик следующего экрана за экраном загрузки (возвращает `LoadPoll::{Pending, Ready, Failed}`):
  - `ReadyLoader::new(screen)` — уже собранный экран.
  - `StepLoader::new(poll_fn)` — покадровый/детерминированный загрузчик (подходит для WASM и тестов).
  - `BackgroundLoader::spawn(work)` — рабочий поток на native (на `wasm32` выполняется на первом опросе). Если поток паникует или обрывает канал, `poll()` возвращает `LoadPoll::Failed`, переход прерывается в `Idle`, fade сбрасывается в `OFF`, а текст ошибки доступен через `GameWorld::last_load_error()`.

## Жизненный цикл и очистка (`GameWorld::clear_scene`)

При выходе с экрана вызываются `on_exit`, затем `GameWorld::clear_scene()`, затем освобождение ссылок на ассеты экрана.

**Что удаляется в `clear_scene`:**
- списки сцены (`entities`, `environment_entities`);
- синтетические корни, созданные через `GameWorld::spawn_scene`;
- все живые сущности с компонентами `Transform`, `GlobalTransform`, `Name`, `Children` или `ChildOf` (рекурсивно с потомками) — в том числе сущности, заспавненные вне экранов до первого перехода;
- ресурс освещения `RenderLights`.

**Что сохраняется:**
- чистые data/marker-сущности без перечисленных выше компонентов;
- все прочие ресурсы мира (включая состояние между уровнями, `InputState`, `Time`, камеру).

## Состояние между уровнями

Данные, переживающие смену экранов (прогресс, очки, номер уровня), хранятся как обычные ресурсы мира через `ctx.set_state(value)` / `ctx.state::<T>()` / `ctx.state_mut::<T>()` (или `world.save_state` / `world.saved_state`).

## Правила выгрузки ассетов

`AssetServer` ведёт подсчёт ссылок (`load` увеличивает счётчик, `release_id` уменьшает и выгружает только при достижении нуля):
- ассет, загруженный только через `ctx.load(path)` текущего экрана, выгружается при его выходе;
- глобальный ассет (`world.load(path)` вне экрана) или ассет, заранее загруженный для следующего экрана, остаётся в памяти до освобождения последней ссылки.

## Полноэкранный fade

Фейд рисуется отдельным финальным оверлейным проходом (`fs_main_fade` с аппаратным `ALPHA_BLENDING`) в самом конце кадра — после composite, outline, AA, тумана (`AfterComposite`) и debug-оверлеев. На sRGB-поверхности аппаратный blend смешивает linear RGB в линейном свете.

Когда фейд выключен (`ScreenFade::OFF`, `alpha == 0.0`), проход не записывается вовсе, `hdr_composite` не затронут, а проверка на CPU сводится к одному атомарному чтению (`AtomicBool`) — кадр остаётся бит-в-бит идентичным при нулевой цене на GPU.

## Пример

```bash
cargo run --example scene_switch
```

`examples/scene_switch.rs` переключает меню → экран загрузки → игровую сцену → меню по `Space` или автоматически каждые 3 секунды, сохраняя `RunProgress` между переходами.
