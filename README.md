# Ornis Engine

Игровой движок на Rust с «невидимым ECS»: вы пишете обычный объектный код,
а процедурные макросы на этапе компиляции раскладывают данные в
SoA-хранилища (Sparse Sets) и направляют вычисления на CPU (rayon) или
GPU (wgpu compute). Редактор — браузерный: сцена рендерится в `<canvas>`
через WASM + WebGPU, UI — Dioxus-приложение на Rust (`crates/editor-web`),
лаунчер и редактор как два корня одного wasm-модуля.

> Основные документы проекта — этот README (что есть сейчас, статусы
> верифицированы по коду), [`PLAN.md`](PLAN.md) (план реализации,
> синхронизированный с кодом) и [`IDEAS.md`](IDEAS.md) (архитектурные
> идеи). Дополнительные implementation notes находятся в
> [`docs/quality/`](docs/quality/) и [`docs/rendering/`](docs/rendering/).
> Прежние документы (`STRATEGY_PIVOT.md`, `implementation_plan.md` и др.)
> удалены из дерева — история сохранена в git.

---

## Быстрый старт

```bash
cargo xtask editor        # или: cargo editor
```

Затем откройте **http://127.0.0.1:3420** в Chrome/Edge с включённым WebGPU.

Требования:

- Rust toolchain (stable)
- `wasm-pack` (сборка `crates/wasm`)
- Chrome/Edge с WebGPU (на macOS работает из коробки)

Что происходит при запуске: xtask собирает WASM-вьюпорт в `editor-v2/pkg/`
и Dioxus-фронтенд (`crates/editor-web`) в `editor-v2/pkg-web/`, запускает
бинарь `ornis` в режиме `editor-only`, который поднимает HTTP-сервер на
порту 3420 и раздаёт фронтенд из `editor-v2/`. Корень `/` открывает лаунчер
(недавние проекты, шаблоны), `/editor` — редактор ровно одного проекта;
из CLI: `ornis` без аргументов ведёт в лаунчер, `ornis edit <project>` —
в редактор. Смена проекта = перезапуск через навигацию, без сброса
состояния внутри процесса.

Нативный режим (`cargo run` без фичи) сервер **не поднимает** — движку
редактор не нужен; браузерный редактор рядом с нативным окном доступен
по явному флагу: `cargo run -- --remote-editor`. Демо анимаций
(стартер-персонаж через `world.load::<Model>` и `world.spawn(ModelSpawn { .. })?`,
запуск `ornis::run`, клип `Walk_Loop` на корне персонажа, риг стоп §8.8,
верхний слой жеста `Idle_Talking_Loop` с маской выше позвоночника §8.6
и метки/события шагов на `Walk_Loop`; второй манекен — карта ретаргета
§8.3 и машина состояний §8.5 на параметре `speed`):
`cargo run --example anim`.

Импортированные текстуры в native включаются явно:
`cargo run -- --textured-materials --ao ssao` (или `--ao gtao`;
без `--ao` экранное AO выключено; обычный MSAA поддерживается, TAA — нет).
`--textured-forward` выбирает непрозрачный forward и сам ставит `--aa off`,
если `--aa` не задан; SSAO/GTAO и MSAA для него не поддерживаются и отклоняются.
`--help` показывает native-опции. Выбранное AO требует textured deferred.
Неизвестные значения `--ao`, `--aa` и `--frames`, как и ключ без значения,
возвращают ошибку. Culling-флаги мягче: `--frame-culling` с неизвестным
значением пишет предупреждение и откатывается к значению по умолчанию
(или `ORNIS_FRAME_CULLING`), а `--detail-culling` без значения или с
неизвестным значением тоже откатывается к умолчанию (или
`ORNIS_DETAIL_CULLING`).

Калибровка CPU/GPU для физики: при старте всегда сначала читается кэш
`profiler_config.json` (ключ по устройству и версии калибровки). Если
пригодного результата нет, нативный бинарник до открытия окна выполняет
отдельный чистый замер на свежем headless-устройстве — `ornis calibrate`
(повторный замер даже при сохранённом результате и с обходом порога нагрузки:
`ornis calibrate --force`); игра только читает результат. Если отдельный замер
не запускался, калибровка идёт на загрузочном экране. В браузере (WASM)
калибровка идёт только на загрузочном экране пошагово (`calibrate_loading`
вызывается из `viewport.js` до `start_renderer`), результат сохраняется в
`localStorage`, после перезагрузки страницы берётся сохранённый.

Подключение к игре (#698): нативный `ornis` создаёт физический рантайм на
AVBD — `PhysicsRuntime::new` использует `GAME_SOLVER_KIND = SolverKind::Avbd`;
прежний sequential-impulse остаётся за `SolverKind::SequentialImpulse`
(`PhysicsRuntime::with_solver_kind`, откат одной константой). После появления
рендер-устройства система `physics_gpu_pairs` лениво создаёт `GpuPairDiscovery`
от `GpuDevice`/`GpuQueue` и вешает его на AVBD в режиме `Auto`; подсистема
`physics.pair_discovery` регистрируется в глобальном менеджере, поэтому шаги
AVBD используют готовый кэш, а при его отсутствии — замер загрузочного экрана.
Ширина ячейки broadphase-сетки считается по **медианному** радиусу тел, а не по
максимальному: один гигантский статический коллайдер (пол) больше не
раздувает ячейку до размера сцены и не вызывает переполнение слотов с откатом
на CPU; регрессия «пол + 100 боксов» держит `fallback_steps == 0`.

Сравнение шага физики SI / AVBD CPU / AVBD+`Auto` на одной сцене «пол + сетка
боксов»:

```bash
cargo bench -p ornis-physics --features gpu --bench game_step_auto
# ORNIS_GAME_STEP_BODIES=1000 ORNIS_GAME_STEP_STEPS=240 ...
```

Ограничение: readback контактных импульсов для ABA-цепочки ragdoll (§8.5
`drain_contact_impulses` → `apply_contact_impulse`) реализован только в SI;
соответствующие два интеграционных теста явно выбирают SI. G5-ragdoll владеет
контактами в мировом солвере и работает на AVBD.

## Качество

Единая точка входа — `cargo xtask quality`:

```bash
cargo xtask quality           # уровень 1: fmt, clippy, rustqual, smoke, test, audit, deny, outdated
cargo xtask quality --ci      # + rustdoc и wasm32 check — ровно то, что гоняет GitHub CI
cargo xtask quality --full    # + покрытие (llvm-cov → target/llvm-cov/html) и bench compile-check
cargo xtask quality --bench   # + полный прогон criterion-бенчмарков (долго)
cargo xtask quality --everything  # всё сразу: --ci + --full + --bench + mutants + fuzz smoke
cargo xtask quality --ci --only fmt,test  # подмножество стадий для CI-шардов (идники: --list-stages)
cargo xtask fuzz <target>     # фаззинг парсеров: scene_ron, materialx_parse (через +nightly)
cargo xtask mutants           # мутационное тестирование ornis-core (cargo-mutants, долго)
cargo xtask install-hooks     # pre-push: fmt + check затронутых крейтов в target/hook (ORNIS_PREPUSH_FULL=1: весь workspace; ORNIS_HOOK_FULL=1: +clippy, wasm32). `git push --no-verify` пропускает хук; CI остаётся полным гейтом

# обновление structural baseline (ratchet):
rustqual --save-baseline baseline.json   # локально после осознанного роста сложности
git add baseline.json
cargo xtask quality            # регресс-гейт: падает только если Score/находки ухудшились
```

- Стадия `test-wasm2gpu` (уровень 1 и gpu-шард CI) компилирует шейдер
  `crates/wasm2gpu-shader` в `wasm32-unknown-unknown` и прогоняет его через
  `wasm2gpu` (`shade` и compute `cs_main`). Сравнение с GPU нужно, когда есть
  адаптер. Gpu-шард CI выставляет `ORNIS_REQUIRE_GPU=1`, и тогда отсутствие
  адаптера — ошибка. Локальный `cargo xtask quality` эту переменную не ставит:
  GPU-половина пропускается, таргет wasm32 всё равно нужен. Стадия печатает
  stdout (`--nocapture`): строка `wasm2gpu compute GPU readback` в логе CI
  значит, что compute-ядро реально выполнилось на GPU и хост прочитал storage.
- Контракт `ORNIS_REQUIRE_GPU` общий для всех GPU-гейтов (разбор —
  `ornis_gpu_abi::gpu_env`, `crates/gpu-abi/src/gpu_env.rs`): GPU обязателен,
  когда переменная задана непустым значением, кроме ровно `0`. Unset, `""` и
  `0` оставляют skip (с причиной в логе); `1`, `true`, `yes` — и любое другое
  значение, включая `false`, — требуют GPU. CI gpu-шард выставляет `=1`.
  `WGPU_BACKEND` (формат wgpu, например `vulkan` или `metal`) выбирает
  бэкенд; без него используются все. GPU-стадии печатают имя выбранного
  адаптера и бэкенд.
- Каждая стадия печатает PASS/FAIL/SKIP/INFO; команда не прерывается на первом
  падении, в конце — сводная таблица, exit code по худшей стадии.
- Отсутствующие инструменты (cargo-audit, cargo-deny, cargo-outdated,
  cargo-llvm-cov, cargo-fuzz, cargo-mutants) — SKIP с подсказкой
  `cargo install ... --locked`; `rustqual` — аналогично SKIP, если не установлен.
- Property-тесты ядра (proptest): `crates/core/tests/property_tests.rs` —
  входят в обычный `cargo test`.
- Фаззинг: `fuzz/` — независимый cargo-fuzz крейт (не в workspace),
  запуск `cargo +nightly fuzz run <target>` (rust-toolchain.toml пинит
  stable, поэтому `+nightly` указывается явно).
- Structural gate: [`rustqual.toml`](rustqual.toml) + [`baseline.json`](baseline.json)
  — гейт `rustqual` (MIT, https://github.com/SaschaOnTour/rustqual) измеряет
  IOSP/complexity/DRY/SRP/coupling/test-quality. Ratchet: `rustqual --compare baseline.json --fail-on-regression --no-fail` падает только при регрессе, baseline обновляется осознанно (`rustqual --save-baseline baseline.json`).
- CI: `.github/workflows/quality.yml` — пять параллельных шардов на push/PR
  в `master` (fast, clippy, test, gpu, docs) + сводный `report`-job:
  каждый шард гоняет ту же xtask-команду с фильтром
  `cargo xtask quality --ci --only <ids>` (`--list-stages` — канонические id),
  `report` склеивает шард-логи в `target/quality.log` и публикует тот же
  digest + chunked-комменты к PR при падении.
  Ускорение: `CARGO_BUILD_JOBS=4`, `sccache` + `mold` (линковщик, только
  нативные шарды), общий `rust-cache`, serial только на рантайме GPU-тестов
  (`--test-threads=1`, сборка параллельная).
  xtask — единственный источник правды о составе гейта: локально
  `cargo xtask quality --ci` гоняет те же 13 стадий, что все шарды вместе.
- **Determinism nightly** (`.github/workflows/determinism-nightly.yml`) —
  `#[ignore]`-гейты детерминизма (`--ignored --skip regenerate --skip known_limit_`,
  известные лимиты `known_limit_*` не гоняются) раз в сутки
  + вручную через `workflow_dispatch`; в per-push гейт не входит (долгие),
  канонические снапшоты при этом обязаны оставаться нетронутыми.

- **Performance benchmarks** (`.github/workflows/performance.yml`) — отдельный
  workflow для criterion-бенчмарков, не входящий в основной quality gate:
  - запуск вручную через `workflow_dispatch` в Actions;
  - `cargo bench -p ornis-physics --bench solver_bench` — сравнение
    SweepAndPrune / UniformGrid на 1k и 10k телах;
  - benchmark также печатает `BroadPhaseStats` (pair tests, filtering,
    static-static skips, cells, large bodies и unique candidates) для
    breakdown candidate generation и сравнивает grid cell size 1.0/2.0/4.0/8.0/16.0;
  - результаты сохраняются в артефакты `target/criterion/`, сводка — в job summary;
  - workflow не влияет на основной quality gate;
  - 100k body зонд: `cargo run -p ornis-physics --release --example probe_100k -- --grid --cell-size 8` (или `--sweep`, `--bodies`, `--steps`);
  - **Актуально на 2026-09-30 (sleep-latency):** pristine exact-rest острова (никогда не двигались, остатки солвера ~1e-8) копят сон в 6x быстрее и засыпают целиком за ~2–3 шага вместо ~14 (всё двигавшееся — по legacy-таймерам побитово, снапшот детерминизма цел); 100k tiled за 8 шагов: asleep 4096→104096/104096, шаги 3–7 на fully-sleeping fast path (~2 мс, zero substeps), mean steady 516→146 мс/шаг; 10k tiled mean steady ~55→~27 мс/шаг (10240/10400 спят, 160 срывов с края — сцена, не джиттер); end-of-step rebuild broadphase скипается в мирах без триггеров (`trigger_ms` пополам, пары те же); frozen-пары выкинуты из narrow-входа (манифолды побитово те же);
  - **Актуально на 2026-09-09 (adaptive broadphase):** `BroadPhaseKind::Auto` — analytic SAP↔Grid↔Tree routing с гистерезисом (≤512 тел → sweep, sparse → tree, ≥1500 плотные → grid cell 8.0); `tiled 10k` → grid (~14–16мс steady-state, бюджет 60 FPS держится), `sparse 10k` → tree (10.4мс), settled `tiled 10k` tree 20.2→~12мс (бьёт grid-8 16.1мс); липкая cell 8.0 + уход по плотности (`raw<3` → 2.0, `raw>12` → 16.0). 100k tiled активный шаг — вне real-time (~8 с/шаг на Grid; M0–M3 закрыты, см. `PLAN.md`), settled — ~2–3 мс (fully-sleeping fast path, `74b6424`);
  - история замеров и `BroadPhaseStats`: [`docs/quality/perf-baseline-2026-08-27.md`](docs/quality/perf-baseline-2026-08-27.md).
- **API docs** (`.github/workflows/docs.yml`) — `cargo doc --workspace --no-deps`
  с `RUSTDOCFLAGS=-D warnings` на push в `master` (и вручную); готовые доки
  всегда уходят workflow-артефактом. Публикация в GitHub Pages опциональна:
  только при repository variable `PAGES_ENABLED=true` (плюс разовая настройка
  Settings → Pages → Source: GitHub Actions), иначе workflow не падает.
- **Release** (`.github/workflows/release.yml`) — по тегу `v*` (или вручную
  с указанием существующего тега): matrix ubuntu/macos/windows собирает
  `ornis` и `ornis-shell` в release, отдельный job собирает `editor-v2/`
  wasm-пакеты (`wasm-pack`, те же команды, что `cargo xtask editor`),
  `.github/scripts/package-release.sh` кладёт всё в
  `ornis-v<version>-<target>.tar.gz`, финальный job считает `SHA256SUMS.txt`
  и публикует GitHub Release. Версию задаёт тег (`v0.1.0` → `0.1.0`);
  синхронность тега с `workspace.package.version` держит человек, ставящий тег.

Подробности: [`docs/quality/report-2026-08-01.md`](docs/quality/report-2026-08-01.md)
и [`docs/quality/baseline-2026-08-01.md`](docs/quality/baseline-2026-08-01.md).

## Структура репозитория

| Путь | Назначение | Статус |
|---|---|---|
| `src/` | Бинарь `ornis`: нативный режим (winit + wgpu) и `editor-only` (HTTP-сервер) | Активен |
| `editor-v2/` | Статика Dioxus-фронтенда: entry `index.html`, общие стили, иконки, обвязка вьюпорта `viewport.js`, wasm-пакеты `pkg/` и `pkg-web/` | Активен |
| `editor/` | Сцена по умолчанию `scene.ron`; легаси-фронтенд удалён (#268) | Ассет |
| `crates/editor-web` | Dioxus web-фронтенд: лаунчер (`/`), редактор одного проекта (`/editor`) и игровой HUD (`/game`, `?root=game`), панели на Rust | Активен |
| `crates/ui-web` | Dioxus-компоненты игрового интерфейса для оверлея WebView: стилизованный текст и шрифты, панели 9-patch, кнопки, флажки, прокрутка, модальные окна; модель HUD и обмен сообщениями движок ↔ интерфейс | Активен |
| `crates/editor-protocol` | Общие serde-типы провода (`/api/scene`, `/api/status`, команды, события) для бэкенда и wasm | Активен |
| `xtask/` | Команды `cargo xtask`: `editor`, `e2e`, `quality`, `fuzz`, `mutants` | Активен |
| `crates/core` | Sparse Sets, Entity (генерационные индексы), диспетчер, Command Sync | Активен |
| `crates/demo` | Демки сессии: запись fixed-тиков, replay с проверкой digest, бинарная и текстовая формы | Активен |
| `crates/physics` | Физика: трейт `PhysicsEngine`, `BroadPhaseKind::Auto` (SAP/Grid/Tree + adaptive), GJK/EPA-формы (cylinder/cone/hull/TriMesh/heightfield/compound/round/halfspace), CCD, joints с limits/motors (rope/spring + обобщённый `JointMotor`: velocity/position/servo, force/acceleration), `RigidBody`, raycast/shapecast | Активен (вынесен из core в августе 2026) |
| `crates/macros` | Процедурные макросы: `smart_system`, `for_each_entity`, `kernel`, `Pack` и др. | Активен |
| `crates/render` | `Renderer3D`, OpenPBR-материал, WGSL-шейдеры, трейт `RenderBackend` | Активен |
| `crates/schedule` | Механика планировщика: `compute_levels`, битсет-план конфликтов, единый `OrderError`, кеш `PlanCache`, исполнитель `run_levels` | Активен (Фаза A аудита, август 2026) |
| `crates/wgpu_backend` | GPU-исполнение: command sync, smart buffer, PSO-кэш, роутер | Активен |
| `crates/materialx` | Парсер `.mtlx` и конвертация в OpenPBR | Активен |
| `crates/wasm` | WASM-обёртка для рендера сцены в браузере | Активен |
| `crates/gpu-abi` | Toy SDK ABI Wasm→GPU: `GpuRef`/`GpuSafeLayout`, текстуры как вызовы, `unsafe` только в `gpu_abi` | Прототип (не производственный путь) |
| `crates/wasm2gpu` | Offline research-транслятор vertex+fragment и необязательного `cs_main` (uniform-поля и индексы, `texture_sample`, `textureLoad` (2D, mip 0) и dimensions для 2D-текстур, `vec3` dot/cross/length/normalize, `u32 atomicAdd`, фиксированная workgroup-память и barriers (барьер в доказанно неоднородном потоке отвергается, как и барьер под значением, записанным в таком потоке, и барьер после частичного `br`/`return` (даже если условие `if` не доказано); сравнение порядка и чтение памяти не доказываются; workgroup 1×1×1 не проверяется), storage, `f32` arithmetic/comparisons и `u32→f32`, прямые `call`, CFG `if`/`loop`/`switch`) в WGSL/SPIR-V через naga | Прототип (не производственный путь) |
| `crates/wasm2gpu-shader` | Rust-гости `shade`, `cull`, fog vertex, auto-exposure (`log-luminance → histogram → adaptation`) и compute-скиннинг `skin` (#228: LBS по палитре `SkinJoint` в storage-буфер, паритет с `skin_vertices` и бенч `wasm2gpu_skin_ab` в `crates/render`), компилируемые в wasm32 и прогоняемые через тот же транслятор на wgpu. Wasm-экспорты объявлены атрибутами `#[shader::compute(workgroup_size = N)]` / `#[shader::fragment]`: макрос ставит `#[unsafe(no_mangle)] pub extern "C"`, проверяет сигнатуру и пишет stage/workgroup в custom section `ornis_gpu.entries`, откуда транслятор берёт `@workgroup_size` | Прототип (тест GPU-шарда). `test-wasm2gpu` требует таргет wasm32 и GPU-адаптер при `ORNIS_REQUIRE_GPU`; compute-readback печатается в лог |
| `crates/audio` | Аудио: `AudioSource`/`AudioListener`, бэкенды cpal / Web Audio | Активен |
| `assets/` | Сцены (`scene.ron`, `demo_scene.ron`) | Служебное |

> Удалено (август 2026): нативный UI-стек `crates/ui`, `crates/ui-blitz`,
> `crates/ui-gosub`, `crates/ui-core`, `src/bin_blitz.rs` и локальные форки
> `forks/` (blitz, boa_engine, icu_normalizer). Решение: писать собственный
> отрисовщик фронтенда нецелесообразно — редактор живёт в браузере (`editor-v2/`),
> сцена рендерится через WASM/WebGPU. IPC-типы `UiCommand`/`GameEvent`
> переехали в `crates/editor-backend/src/ipc.rs`. Планы и контекст — в git-истории.

## Текущее состояние (верифицировано по коду)

Легенда: ✅ — реализовано и проверено в коде · 🟡 — частично · ❌ — не реализовано · ❄️ — заморожено · ❓ — не верифицировано в этом аудите

### Ядро ECS

| Фича | Статус | Комментарий |
|---|---|---|
| Sparse Sets (`ComponentStore`: dense + entities + paginated sparse + bitset) | ✅ | `crates/core/src/component_store.rs` |
| Логический `World` (общие `Resources` + `SmartStore` + запуск `Schedule`) | ✅ | `crates/core/src/world.rs`; native, WASM и editor-only используют единый `ornis_core::World/Engine/Schedule` (prod-композиция `crates/app`: `install_gameplay` + `install_gameplay_physics_bridge` + audio-мост; `install_unified_runtime` — та же композиция для тестов), serialization boundary только для транспорта |
| Backend-neutral `Engine` (`World` + variable/fixed `Schedule` + `Time`/`FixedTime`) | ✅ | `crates/core/src/engine.rs`; `run_frame` публикует оба clock-ресурса; native showcase, WASM и editor-only подключены к единой композиции `install_gameplay` + bridges (60 Hz fixed host, InputState→Velocity→Position→RigidBody) |
| Backend-neutral `InputState` resource | ✅ | `crates/input` (`ornis-input`: `InputState` + `KeyCode`/`MouseButton` + `InputMap` action mapping, реэкспорт через `ornis_core`); `Engine` + `InputState::apply_snapshot` — единый источник; native winit, WASM orbit + browser `BrowserInput`→`UiCommand::Input`→WS/`POST /api/input`→`apply_snapshot` (remote.rs, server_session.rs, main.rs); проводной формат `pressed_keys` (u32) не менялся, маппинг на краю чтения (`player_input` — через `InputMap::default_gameplay`) |
| Демки сессии (`.ornis-rec`): запись/остановка, replay `--verify`, перевод бинарь↔текст | ✅ | `crates/demo` (`ornis-demo`): `DemoRecorder` поверх `Engine::run_fixed_step` (один `InputBundle` на тик), `replay` применяет ввод к `InputState` и сверяет FNV-1a digest каждого тика и футер; текстовая форма — pretty-RON в стиле сцены (`format` первым полем, неизвестная версия отвергается); `ornis-demo convert/info`; формат и ограничения — `docs/networking-design.md` §4.3 |
| Entity Recycling + генерационные индексы | ✅ | `crates/core/src/entity.rs` |
| Bitset-пересечения, страничные sparse-массивы, cache-line alignment | ✅ | в `ComponentStore` |
| Lock-free store, hot/cold split, temporal sort (`defrag`) | ✅ | `lock_free_store.rs`, `cold_store.rs`; lock-free лейны доступны только через `with_lock_free_lane`/`write_lock_free_lane` — `read_lane`/`write_lane` на них **паникуют** (с #79; `None` — только «лейна нет») |
| ZST-диспетчеризация (`GpuLane`/`CpuLane`/`HybridLane`, `LaneTarget`) | ✅ | `crates/core/src/pipeline.rs` |
| Макросы (`smart_system`, `for_each_entity`, `WgslStruct`, `WgslInterface`, `Pack`, `PipelineConfig`, `AutoPipeline`) | ✅ | `crates/macros/src/`; DSL-атрибуты (`#[stage]`/`#[wgsl_fn]`/`#[kernel]`/`#[gpu_pipeline]`/`wgsl!`) и крейт `crates/shader-lang` удалены 2026-11-22 (#263, этап 5) — шейдеры идут через llvm2gpu |
| Runtime-диспетчер CPU/GPU (`Dispatcher`, `SmartDispatcher`, `decide(element_count)`) | ✅ | `crates/core/src/dispatcher.rs`; `Dispatcher::decide` — чистое решение по порогу, `SmartDispatcher` — CPU-only; core `GpuExecutor`-STUB удалён решением владельца (исполнение требует Device/Queue — слой `ornis-wgpu-backend`: `AutoLane`/`GpuLanes`/`CommandSync`) |
| Command-Based Sync: CPU-side очередь команд + residency tracker | ✅ | `crates/core/src/command_sync.rs` |
| Command-Based Sync: реальное GPU-исполнение (compute dispatch + flush) | ✅ | `crates/wgpu_backend/src/command_sync.rs`, есть тест `gpu_dispatch_records_and_flushes` |
| Линтер: compile-time предупреждения при непараллелизуемых паттернах | 🗑️ | удалён вместе с устаревшим макросом автопараллелизации циклов по лейнам (#246); расширяемого набора правил не было. Системы пишутся через `#[smart_system]` |
| Component Packing (`#[derive(Pack)]`) | ✅ | генерируются wrapper-ленты и `Pack::for_each_packed` (packed-аналог `for_each_entity!`); wrapper-ленты — обычные компоненты и напрямую совместимы с `for_each_entity!` (`crates/core/tests/pack_integration.rs`) |
| `#[smart_system]` (функция для одного объекта; доступ по полям, пакетные gather/scatter) | ✅ | `crates/macros/src/smart_system*.rs`, `crates/core/tests/smart_system.rs`; замеры — `crates/core/benches/smart_system_bench.rs` |
| `#[smart_system]`: отложенные структурные операции (R4, #115) | ✅ | `StructuralWriter<FixedStep>` → `FixedStructuralQueue` (дренаж **после каждого fixed-тика**, в т.ч. в `Engine::run_fixed_step` — replay/rollback) и `StructuralWriter<FrameStep>` → `FrameStructuralQueue` (раз за кадр, перед `Stage::Last`); `crates/core/src/system_param/structural.rs`, `mutation.rs`. Пара «стадия ↔ вид writer'а» проверяется при регистрации (`Schedule::add_system`/`prepend_system`) **и** перед каждым кадром в `run_frame`/`run_fixed_step` — роль хранит движок, поэтому замена расписания через `*_schedule_mut` её не обходит. Queue-writer'ы декларируют `writes::<своя очередь>()` → сериализуются в порядке регистрации; `Res`/`ResMut` очередей и дубликаты writer'а одного вида — ошибки компиляции; `enqueue`/`drain` непубличны (`QueueRef::enqueue` — `pub(crate)`, строит только `StructuralWriter`). Гейты: `structural_defer.rs` (паритет с ручным lane-циклом, FIFO, `remove`/`despawn`), `structural_fixed_boundary.rs` (тик-граница, нарезка кадров, `run_fixed_step`), `structural_frame_boundary.rs` (граница кадра, `Last`-задержка, `spawn_deferred`, lock-free `remove`), `structural_registration_guard.rs` (все пути регистрации + подмена расписания: `= Schedule::new()`, `mem::take`, `with_plan_role(Standalone)`, оба entry point), `confluence_structural.rs` (1-vs-32 на отдельных `rayon::ThreadPool`), trybuild `smart_system_*structural*` |
| SmartBuffer (ручной примитив residency CPU↔GPU) + `AutoLane`/`GpuLanes` (автослой) | 🟡 | `SmartBuffer` — ручной примитив (dirty-флаги); автоматический слой — `AutoLane` (`ornis-wgpu-backend`: политика + residency + CPU-фолбэк) и typed `GpuLanes`-мост; покрытие вне доказанных kernel'ов — открыто |

### Рендер и материалы

| Фича | Статус | Комментарий |
|---|---|---|
| `Renderer3D` + WGSL PBR (GGX, Smith-G, Fresnel-Schlick, split-sum IBL, тонмаппер один раз в HDR-composite (#164: ACES/AgX/Khronos/None) и ACES в fog-present; deferred HDR — `Rgba16Float`, geometric specular AA, Karis-resolve только на MSAA-рёбрах, Fresnel базового слоя один раз, `ShadingDebug`) | ✅ | `crates/render/src/` |
| Большие миры (#156): reverse-Z (`Greater`, clear `0`), бесконечная перспективная дальняя плоскость и camera-relative матрицы в `f64`; ортокамера идёт тем же путём. По умолчанию `LargeWorldConfig::COMPATIBILITY` (standard-Z, finite far, world origin) — кадр бит-в-бит как раньше. Теневые карты остаются forward-Z (`Less`/`LessEqual`, clear `1`). | ✅ | `crates/render/src/large_world.rs`, `Renderer3D::new_with_large_world`; CPU-эталон в `large_world.rs`, GPU-гейты `tests/large_world.rs` |
| Небо и окружение (#157): Radiance `.hdr` / OpenEXR → куб, procedural Preetham sky от направления солнца, skybox после opaque (standard-Z и reverse-Z), GPU bake split-sum IBL с CPU-эталоном. По умолчанию `SkySource::Off` — кадр бит-в-бит как раньше. `SkyEnvironment::sample` отдаёт цвет неба для будущего fog (#165). | ✅ | `crates/texture/src/hdr.rs`, `crates/render/src/sky.rs`, `sky_gpu.rs`, `crates/gpu-sky`, `gpu-sky-bake`; гейты `tests/sky_environment.rs` |
| Screen-space AO: SSAO + GTAO (XeGTAO, оба горизонта и интеграл дуги) в половинном разрешении, bilateral-блюр по метрической глубине, модуляция только ambient/IBL (opt-in `AoWiring`, выключено — бит-в-бит) | ✅ | `crates/render/src/ao.rs`, `shaders/ao_generated.rs`, `renderer/ao.rs`; гейты `tests/ao_corner.rs`, `tests/ao_gtao_ref.rs` |
| Сглаживание: MSAA, TAA (Halton jitter, motion vectors объектов/камеры и GPU-skinning в g-buffer, CPU-deformed custom pixels reject history, reprojection + depth reject + YCoCg neighbourhood clamp), FXAA и SMAA-lite; TAA/FXAA/SMAA выбираются в frame plan, native CLI — `--aa off|msaa|taa|fxaa|smaa`, WASM по умолчанию FXAA | ✅ | `crates/render/src/antialias.rs`, `shaders/aa_*_generated.rs`, `renderer/aa.rs`, `frame_passes.rs`; CPU convergence/ghosting и naga gates |
| Ускоряющая структура CPU culling: динамический fat-AABB BVH (`CullBvh`) с инкрементальными обновлениями и общие запросы видимости для камеры, теней (`shadow_views`, включая CSM-каскады) и проб (`probe_views`) (#239) | 🟡 | `crates/render/src/cull_bvh/`, `renderer/frame_cull.rs`; результаты бит-в-бит как у линейного culling (`tests/cull_bvh_parity.rs`), бенч `benches/cull_bvh_bench/`, серия кадров p50/p99/max `tests/cull_bvh_frames.rs` (`--ignored`). Рендерер: `Renderer3D::set_frame_culling(FrameCulling::{Linear, Bvh, Auto})` строит списки слотов для камеры и каждого теневого вида (слои, CSM, грани кубов, тайлы атласа), пиксели бит-в-бит как без culling (`tests/frame_cull_parity.rs`); по умолчанию `Auto` — линейный SIMD-скан, на больших сценах распараллеленный по пулу rayon (#233); `Off` для отладки и бенчей; хосты выбирают через `RenderBackendConfig::frame_culling`, native CLI `--frame-culling off|linear|bvh|auto`, `ORNIS_FRAME_CULLING` или `?frame_culling=` в браузере. Сцены F8 и хост extract → sync → cull: `tests/cull_bvh_scenes.rs` (`--ignored`), счётчики инструкций Callgrind `benches/cull_bvh_iai.rs` (workflow `cull-bvh.yml`) (#337) |
| OpenPBR-материал (20 vec4 параметров, все BSDF) | ✅ | `crates/render/src/material.rs` |
| MaterialX: парсер `.mtlx` → AST → `OpenPBRMaterial` | ✅ | `crates/materialx/src/` |
| Research Wasm→GPU ABI (`GpuRef`, offline `wasm2gpu`) | 🟡 | Остановлен как производственный путь (2026-11-07): wasm теряет типы, дальнейшая миграция — `llvm2gpu` (stable Rust→LLVM IR→WGSL, без nightly). `crates/gpu-abi`, `crates/wasm2gpu`, `crates/wasm2gpu-shader`. Uniform-структуры и поля (константный индекс) плюс фиксированные массивы (динамический индекс, где это принимает WGSL), та же `place_fields`-раскладка, что у `gpu_struct!`. Storage-скаляры (`f32`/`u32`/`i32`), `vec2`/`vec3`/`vec4` и простые структуры, индекс элемента — access chain, binding в типе; семплинг и загрузка 2D-текстур (`Texture2d::load()` на mip 0), запрос размеров через `Texture2d::dimensions()` и базовые `vec3` math builtins. Прямой `call` опускается в функцию naga: provenance специализируется, одинаковые константные аргументы берутся из кэша, `f32` остаётся параметром, offset проходит аргументом и результатом; рекурсия, непрямой вызов и потолок уникальных специализаций (не число инструкций) — ошибка. CFG из `block`/`loop`/`if`/`br`/`br_if`/`br_table` (`switch`, `continue` для цикла); неоднозначный provenance на join отвергается. Указатели: `storage_base` даёт адрес биндинга, `i32.add`/`i32.sub` и локалы сохраняют provenance, `i32.load` / `f32.load` и парные store (константное смещение проверяется на кратность 4) опускаются в access chain того же массива; SDK — `GpuRef::addr`/`load`/`store` (`wasm32`, скаляр 4 байт), `unsafe` остаётся в `gpu_abi`. Линейная память вне storage — ошибка. Необязательный `cs_main`: `@workgroup_size`, `global_invocation_id`, запись в storage. Safe API — `GpuRef` и явные `read`/`write`, `unsafe` только в `gpu_abi`. GPU-гейт гоняет Rust-шейдер и compute-ядро через wasm32 → WGSL → wgpu; хост сверяет storage. Не заменяет llvm2gpu-путь (`docs/rendering/rust-to-wgsl-architecture.md`); контракт — `docs/rendering/wasm-segmented-memory.md`. Bindless и multi-memory как default ABI не входят |
| Research Rust→GPU через LLVM IR (`llvm2gpu`) | 🟡 | `crates/llvm2gpu`: стабильный rustc `--emit=llvm-ir` → naga → WGSL/SPIR-V без nightly. Scalar-ядро (`SROA`, `select`, `sqrt`/`sin`, целочисленные операции), `ornis_gpu` storage ABI (`storage_read/write`, `atomic_add`), uniform-массивы (`uniform_read_f32`) и uniform-поля (`uniform_field_f32/u32` по `ornis_gpu.types`, та же `place_fields`-раскладка, включая Vec3 12→16), structured control flow (`phi` → локальные переменные, diamond `if`, natural `loop` с `continue`/`break`). Динамические циклы — при `-C opt-level=s`; `opt-level=3` разворачивает их в CFG шире подмножества. Вложенный natural loop с одним выходом опускается во вложенный `loop`. Поле uniform может быть другой структурой (тег `7` и id). Один storage-биндинг — одна переменная, два read-only биндинга остаются `var<storage>`. `texture_load_2d_f32` читает `texture_depth_2d`, `texture_load_2d_f32x4` — компоненту `texture_2d<f32>` (`textureLoad` на mip 0), размеры — `textureDimensions`. Математика GTAO и гистограммы: `acos`, `clamp`, `mix`, `sign`, `abs`, `log2`, `cross`, `normalize`. Односэмпловый GTAO — `gtao_generated.wgsl` из `ornis-gpu-gtao` (`fs_main`, UV квада, `inv_view_proj`, `view_proj`). Гистограмма автоэкспозиции — `histogram_generated.wgsl` из `ornis-gpu-histogram` (`cs_main`, 8×8, те же биндинги и `HistogramParams`). Адаптация — `adapt_generated.wgsl` из `ornis-gpu-adapt` (один поток, те же histogram storage, `AdaptParams` и exposure). `fs_main` возвращает `@location(0) vec4` через `fragment_store_f32x4` и читает `@builtin(position)`; fragment-входы и выходы объявляются по факту использования (`fragment_input_lane::<LOC, LANES, LANE>`, `fragment_store_at::<LOC>`), несколько целей дают выходную структуру. Vertex-стадия — `#[gpu_entry(vertex)]`/`vs_main`: `@builtin(vertex_index)`/`instance_index`, `@location`-входы, `@builtin(position)`/`@location`-выходы (`vertex_position`, `vertex_store_2/4`), результат — struct; ширина интерфейса объявлена на обеих стадиях, а не выведена из прочитанных лейнов. Workgroup: `array<u32, 256>`, `array<atomic<u32>, 256>`, `workgroupBarrier`, `atomicAdd`, `atomicLoad`, `atomicStore`. Физика тоже на этом пути: `crates/gpu-avbd` (rung-1 `cs_main`, rung-2 `cs_main_row` — строка контакта + плотный 6×6 LDL, rung-3 `cs_main_multi`/`cs_main_scene_dual` — свип по device scene и dual-обновление, `cs_main_chain` — ABA-цепочка) и `crates/gpu-si` (`cs_main_contact` — итерация широкого SI-солвера) дают `crates/physics/src/gpu/*_generated.wgsl`, записи читаются пословно, смещения сверяются с `offset_of!(GpuBatch, …)`; отказ трансляции называет место (`TranslateError::Unsupported` несёт функцию, блок и цитату инструкции IR). Отвергаются: linear memory, irreducible CFG, `break` сразу из двух циклов, два типа на одном биндинге. `xtask build-shaders` собирает `no_std`-крейт через cargo и пишет checked-in WGSL (`--check` в CI); entry/workgroup/uniform-теги идут из `#[gpu_entry]`, запись на каждый entry (`ornis_gpu_shader_meta_<entry>`), и `--entry all` опускает все entry крейта в один модуль (vs+fs пасса — один крейт, один WGSL). Пропущенная entry по умолчанию валит сборку с `::error` и строкой в `GITHUB_STEP_SUMMARY`; частичный модуль пишется только с явным `--allow-skipped-entries`. `switch` из `match` по целому опускается в `naga::Statement::Switch` (несколько значений на один `case` — одна ветка). Память: `alloca`/`getelementptr`/`load`/`store` и `llvm.memset`/`memcpy` опускаются в `array<u32, N>` (приватный глобал для `static`-константы, локальная переменная для `alloca`), `f32` — через `bitcast`; `unreachable` завершает invocation; вызов не-entry функции опускается в `naga::Function` (скалярные параметры; результат — скаляр, `{ float, float }` или `void`; порядок по зависимостям, рекурсия отвергается). Литеральная пара проходит через `ret`/`call`/`extractvalue`/`insertvalue`; агрегатные параметры и агрегатные `phi`/`select` отвергаются. Ошибка одной entry не скрывает соседние: остальные опускаются, а упавшая попадает в `Translated::failures`. `phi ptr` и `select` по указателям принимаются, пока все входящие указатели идут от одного выделения (значение несёт смещение в словах); помощник с указателем в подписи (`&T`, `&mut T`, `&[T]`) встраивается в место вызова (`src/inline.rs`), поэтому `#[inline(always)]` не обязателен; скалярные `poison`/`undef` становятся нулём (агрегатные отвергаются); `ptrtoint`/`inttoptr` и динамическая длина слайса отвергаются с подсказкой в тексте ошибки. Кернел пишется на типизированном SDK (`Storage<T, ReadOnly/ReadWrite>`, `Uniform<S: GpuStruct>`, `#[gpu(storage_buffer, group = …, binding = …)]`, `field_u32::<N>()`/`plane_distance::<N>()`, `Vec3::length`) и не вызывает `ornis_gpu`-импорты напрямую; WGSL при этом байт-в-байт прежний, потому что методы инлайнятся в те же импорты. Production culling уже на llvm2gpu: compute пишет compacted `u32`-индексы, indirect vertex stage делает `per_objects[visible_indices[instance]]`. M1 A/B (GPU timestamps): few −55%, many −82%, all-visible −80%, late-reject −75% против прежнего WGSL. Назначение источников по кластерам тоже на llvm2gpu (`ornis-gpu-cluster`, `cluster_generated.wgsl`, entry `cs_main`): `min`/`exp`, `zext` i1 и значение цикла, прочитанное после выхода. Composite, HDR composite, fog, bloom, aa_edge, TAA, gbuffer, outline, forward-PBR (нетекстурный и текстурный фрагмент), skinned-вершинная стадия и отложенное освещение (1x и 4x) уже переведены на этот путь: `crates/gpu-composite`/`crates/gpu-hdr-composite`/`crates/gpu-aa-taa`/`crates/gpu-gbuffer`/`crates/gpu-outline`/`crates/gpu-pbr`/`crates/gpu-skinning`/`crates/gpu-lighting` (крейты на SDK) → checked-in `.wgsl` → `include_str!` в render, с пиксельным гейтом против DSL-версии (у outline стадии собраны раздельно — `--entry vs_main` и `--entry fs_main`, потому что фрагментной трубе не нужен ни один из четырёх вершинных буферов; у forward-PBR два фрагментных entry в одном крейте, а вершинная стадия — общая с gbuffer; skinned-стадия — вариант gbuffer-вершины с двумя палитрами и скиннингом; у отложенного освещения переведены оба фрагментных entry — 1x `fs_main_lighting` и 4x `fs_main_lighting_msaa` — и оба переиспользуют `gpu-pbr`-тени и световой цикл, параметризованные номером биндинга; вершинная стадия квада у отложенного освещения и обоих AO общая — `ornis-gpu-quad` с entry `vs_main_quad`, поэтому в `crates/render/src/shaders` DSL-шейдеров не осталось). Последний рукописный production-WGSL тоже переведён: блит панели статистики — `crates/gpu-blit` (`vs_main` + `fs_main` в `crates/runner/src/stats/blit_generated.wgsl`), единственный растровый пасс, чья вершинная стадия пишет только `@builtin(position)` без `@location`-выхода, а фрагмент читает `@builtin(position)` (`fragment_position_lane`) вместо UV и обрезает координату до `dim - 1`; гейт `translated_blit_copies_the_panel_like_the_hand_written_shader` сверяет его с замороженной рукописной версией на таргете больше панели по обеим осям. Межкрейтовые вызовы (issue #282): `xtask build-shaders` собирает IR всего замыкания зависимостей шейдерного крейта (`--emit=llvm-ir` для каждой wasm32-библиотеки сборки, host-proc-macros не трогаются) и передаёт его в `ornis_llvm2gpu::translate_modules_*`, который сливает модули как `llvm-link` (одинаковые определения сворачиваются, расходящиеся — `TranslateError::UnsupportedType`, без тихого выбора одного тела). Подмножество расширено под формы, которых нет в рукописном кернеле: `llvm.copysign`, `llvm.trunc`/`rint`, `llvm.ctlz`/`cttz`/`ctpop`, `f32`-непосредственные `NaN`/`inf` (в WGSL литералов нет — значение собирается из битов), `bool` шириной 1 байт, функции, у которых все пути дивергентны (паника чужого крейта: вызов отбрасывается, тело не опускается). Вызовы `libm`-математики (`sinf`/`cosf`/`tanf`/`expf`/`logf`/`sqrtf`/`powf`/`atan2f`/`fmodf`/`floorf`) заменяются WGSL-builtin'ами до опускания тела (`fmodf` — точный остаток по битам, совпадает с C побитово: `fmodf(1e8, 3) = 1`, `fmodf(-0, y) = -0`, `fmodf(x, ±inf) = x`, `fmodf(±inf, y)` и `fmodf(x, 0)` — `NaN`; `powf` — знаковая ветка при неконстантном показателе и `select` при целом константном (`powf(-2.0, 3.0) = -8`), `2.0` → `x*x`, остальные константы и неотрицательные основания — обычный `pow`; пара `{ float, float }` уже опускается, но настоящее тело `sincosf` всё ещё считает в `double` и падает отдельным entry), поэтому их `f64`-тела и таблицы в WGSL не попадают. Опускаются только функции, достижимые из entry, поэтому неиспользуемые `f64`-таблицы и паник-шимы зависимости не валят трансляцию. `needs_dependency_closure` оставляет быстрый путь: шейдер, вызывающий только `ornis_gpu`-импорты, транслируется из своего модуля и второй сборки cargo не делает (время `build-shaders` не изменилось). Гейты: `crates/gpu-wave` (обычный `pub fn`, не `#[inline]`) + `libm` в `crates/gpu-shaders-cross-crate`, checked-in `cross_crate_generated.wgsl` со стадией `--check` в CI и parity-тест `the_cross_crate_shader_matches_the_cpu_on_gpu` (GPU против CPU на том же `evaluate`). Целевой уровень — rust-gpu-подобный `no_std`/cargo-опыт на stable (маппинг и этапы — `docs/rendering/rust-to-wgsl-architecture.md` §3.1.6) |
| Трейт `RenderBackend` + фабрика `create_render_backend` | ✅ | `crates/render/src/render_backend.rs` |
| Frame Plan (бывш. Render Graph; `RenderFrame3D` + `Technique` (forward/deferred/hybrid как конфигурация плана) + блум-каскад): модуль `frame_plan.rs` **растворен в `transient_pool.rs` (d2, 2026-09-07) и `system.rs` (d3, 2026-09-07)**; реестр деклараций — единый `SystemSet` (resources/passes/ordering/budget/pool/generation), компилятор лайфтаймов и пула — `TransientPool` (`FrameExecutor::ensure_layout(&SystemSet)` ключ — `SystemSet::generation`). Полное удаление `FramePlan` (d4, 2026-09-07): паритет-оракул `Schedule` vs `SystemSet` подтверждает две формы декларации (типизированная `add_system<P: FramePass>` + императивная `add_pass().read/write`) на одном типе | ✅ |
| Unified Scheduler (IDEAS §28, PLAN Прил. C): кеш layout (S1), пассы-системы с типизированными доступами и режимами (S2), golden-тесты пула (S3), бюджет памяти (S4), уровни параллельности + параллельная запись команд opt-in (S5), `order_before`, общий `mermaid()`-проектор отладки обоих планировщиков (`ornis-schedule::MermaidDiagram`; S6-проекция + срез 1b: `Schedule::mermaid`); `ornis-core::Schedule` + контракт шедулера, hardening: debug-принуждение объявленных доступов систем и пассов (пассы — на выдаче view по `ResourceId`, бэклог #6; кадр систем переносится в дочерние параллельные задачи через `capture_access_frame`/`install` (ручной параллелизм внутри системы, бэклог #7)), кеш уровневого плана (битсеты), `try_order_before`, гранулярность лент `SmartStore` в декларациях систем (S5d), backend-neutral fixed schedule/accumulator (`FixedTime`) для domain orchestration; GPU как системы (S7) — `GpuDevice/Queue/Surface/SurfaceState/GpuFrameState` как `Resources` (`crates/render/src/gpu_resources.rs`), `RenderSubmit` (S5e X4, 2026-09-07: без `Mutex<RenderExtracted>`-снимка, читает лейны/ресурсы напрямую) делает `set_camera/upload_*`, `RenderMesh → RenderSubmit` (прямое чтение лейн) `→ RenderPresent` (`render_to_buffers` в handover-буферы) `→ RenderFlush` (ordered submit/present) в том же `Engine::schedule` на едином `bitset_level_plan` с физикой (уровни `[[Mesh,Submit],[Present],[Flush]]`), `GameApp::render_frame` — только `GameWorld::frame` (`run_frame`; `frame_upload` нативный путь отбрасывает); cross-domain bridge `Velocity→RigidBody` (fixed `velocity_to_body`) + `RigidBody→Position/TransformDesc` (frame `body_to_transform`) в `ornis-app::install_gameplay_physics_bridge` (идемпотентен, добавлен в `EditorSession` (`GameWorld`) и `GameApp::showcase_engine`) — browser `WASD`/`InputState` теперь ведёт `Player` через `player_input → physics_push/physics_step → render extract` в одном DAG | ✅ | `Engine` разделяет fixed/once-per-frame; native render теперь полностью в `Engine::schedule` (upload + acquire/present — системы), `Resized` реконфигурирует `GpuSurface` из ресурса; WASM и editor-world уже на том же `Engine`/`RenderExtract`/`RenderFrame3D` + gameplay/physics bridge; serialization boundary между сервером и браузером сохраняется намеренно; `gpu_resources` — native-only (`#[cfg(not(target_arch = \"wasm32\"))]`, 2026-09-07: wgpu web-типы `!Send`/`!Sync`, несовместимы с `Send + Sync`-бинареми `World`/`Resources`; wasm рендерит через extraction + `ornis-wasm`); S5e-E1 ✅ 2026-09-07 (`schedule_bridge`: пассы — `System`-близнецы в core `Schedule`, `render_schedule` — уровни `Schedule` + borrowed encoder; гейты — паритет уровней в `scheduler_parity` + пиксельный паритет `tests/schedule_render.rs`); S5e-E2 ✅ 2026-09-07 (`render_to_buffers` — per-pass encoders → `FrameCommandBuffers` (registration order) + `FramePresentTarget` handover; нативный `RenderPresent` не субмитит — `RenderFlush` делает ordered submit + present; гейт — третий пиксельный тест `tests/schedule_render.rs`); X1 ✅ 2026-09-07 (`RenderSubmit` — прямое чтение `TransformDesc`/`MeshDesc`/`MaterialDesc`-лейн (`reads_lane`, S5d) через канон `extract_render_data` вместо клона `Mutex<RenderExtracted>`; оракул-гейт — прямой вызов побайтово равен снапшоту); X2 ✅ 2026-09-07 (`GpuMesh`-ресурс + система `RenderMesh`: пересоздание сферы по `max_mesh_params` из лейна (канон `extract_render_data`, пол (32,24)), `RenderSubmit` меш не трогает, `RenderPresent` читает `Mutex<GpuMesh>`; гейты — canon-tie + tessellation-probe `tests/mesh_resource.rs`); X3 ✅ 2026-09-07 (`RenderLights`-ресурс: ambient + `Vec<LightDesc>`, пишется `GameWorld::replace_scene`, дефолт = legacy-риг (const), `RenderSubmit` читает ресурс вместо хардкода `set_lights`, конверсия — `set_lights_args()`; гейты — юнит-равенство legacy + пиксельный probe `tests/light_resource.rs`); X4 ✅ 2026-09-07 (`RenderExtracted` → `FrameUpload`, снапшот-система/ресурс удалены, `RenderPresent` на прямое чтение лейнов, wasm на `frame_upload()`, корневой showcase на `GpuMesh`-ресурс + прямые лейны); E3 ✅ no-op (пул render-side, golden-тесты не менялись) — S5e+Extract-free закрыта; `crates/render/src/{extraction.rs,transient_pool.rs,system.rs,frame_exec.rs,gpu_resources.rs,schedule_bridge.rs}`, `crates/app/src/lib.rs`; `docs/rendering/unified-scheduler.md` |

### Платформы и редактор

| Фича | Статус | Комментарий |
|---|---|---|
| Desktop: winit + wgpu (Vulkan/Metal/DX12) | ✅ | `src/main.rs`, нативный режим |
| WASM + WebGPU в браузере | ✅ | `crates/wasm`; `/api/scene` (без fallback — без сервера ошибка) проходит через `GameWorld` (browser replica)/`Engine`/прямое чтение лейн, затем `RenderFrame3D`; orbit-камера остаётся client-side |
| Браузерный редактор: фронтенд (панели, иконки, раскладка) | ✅ | Dioxus-фронтенд (`crates/editor-web`) собирается в `editor-v2/pkg-web/` и отдаётся сервером; WASM-canvas рендерит живую сцену из `/api/scene` через единый runtime (без fallback), orbit-камера через InputState; выбор и transform-gizmo (move/rotate/scale, world/local, drag с commit через `set_component`); многошаговая история Undo/Redo (до 100 шагов) для гизмо, инспектора и создания/удаления сущностей — кнопки в верхней панели и хоткеи ⌘/Ctrl+Z, ⌘/Ctrl+Shift+Z, Ctrl+Y (в полях ввода не перехватываются), `can_undo`/`can_redo` в `/api/scene`; панель Project рисует листинг песочницы (`GET /api/files`) с хлебными крошками, файлы с известным форматом открываются как сцена |
| Браузерный редактор: связь с живым движком | ✅ | Единый `Engine/World/Schedule` (композиция `install_gameplay` + bridges): native showcase и `editor-only` — authoritative `GameWorld`, WASM — browser-реплика того же типа через serialization boundary; browser шлёт `BrowserInput`→`UiCommand::Input` по WS `POST /api/input` → `InputState::apply_snapshot`; `GameWorld` — один тип, два инстанса (authoritative + browser view без второго World-типа); `editor/scene.ron` (5 сфер) загружается при старте, `version` инкремент, `POST /api/command` `create_entity/destroy_entity/set_component/set_field`, `undo/redo`, `save_scene/load_scene`; события `CommandCompleted/error/scene_saved` в `/api/events` |
| Сохранение/загрузка сцены (save/load) | ✅ | `save_scene`/`load_scene` через `POST /api/command` (опциональный `{"path": …}`, по умолчанию `editor/scene.ron`): мир сериализуется в RON и пишется атомарно (sibling `*.tmp` + rename), загрузка заменяет мир из файла; результаты — события `scene_saved {path, version}` / `scene_loaded {path, version, entity_count}` / `error` в `GET /api/events`. Формат сцены версионный: компоненты по реестру, иерархия, миграция legacy-файлов при первом сохранении — см. [`docs/scene-format.md`](docs/scene-format.md). В UI — ⌘S / ⌘O и палитра команд, результат в консоли. WASM-canvas рендерит живую сцену: polling `/api/scene` (~1/с), при недоступности сервера — ошибка (требуется `cargo run --features editor-only`) |
| Запекание сцены (`bake_scene`) из редактора | ✅ | Команда `bake_scene` вызывает `EditorSession::bake_scene_file` и пишет самодостаточный `.ron` (раскрывает префабы и модели) для `GameWorld`. В UI — кнопка **Bake** в верхней панели и команды `bake`/`bake_scene` в палитре открывают диалог с `target` и `overwrite` (без `window.prompt`); успех (`scene_baked` с `target` и `entity_count`) и ошибки выводятся в диалог и консоль |
| Remote API (HTTP + WebSocket, порт 3420) | ✅ | `GET /`, `GET /api/status`, `GET /api/scene`, `GET /api/schema`, `GET /api/files?path=<workspace-relative>`, `GET /api/events?after=<sequence>`, WebSocket upgrade на `/api/events`, `POST /api/command`, статика из `editor-v2/` (`/` — лаунчер, `/editor` — редактор одного проекта). `POST /api/command` возвращает `request_id` + `accepted` ACK; engine-wrapped commands завершаются коррелированным `CommandCompleted`; snapshot endpoints получают transport `sequence`; `/api/events` хранит bounded replay window и сообщает `EventGap`; editor предпочитает WebSocket и откатывается к cursor polling; сервер отправляет heartbeat ping и normal close при shutdown. В режиме `editor-only` команды исполняются ECS-миром (`editor-world` поток); в нативном режиме сервер opt-in (`cargo run -- --remote-editor`), а команды там исполняет заглушка-счётчик в игровом цикле |
| `GET /api/files` (листинг песочницы редактора) | ✅ | один каталог песочницы `<workspace>/assets` + `<workspace>/editor` за запрос (`path` — workspace-relative, пусто = корень); путь вне песочницы — `400`. Ответ — `FileListing` (`path`, `parent`, `entries`: `name`/`path`/`kind`/`size`), абсолютные пути наружу не уходят. Панель Project рисуется из этого листинга; открываемые форматы берёт движок (`ImporterRegistry::extensions()` публикуется в `/api/status`), поэтому новый формат виден во фронтенде без кода в нём |
| `GET /api/scene` (выгрузка сцены из живого ECS) | ✅ | полный снапшот: `version`, transport `sequence`, `entity_count`, сущности (id, генерация, имя, компоненты, transform/mesh/material), корневые `lights`, `camera`, `ambient` (производные от компонентов `Light`/`Camera`/`Ambient`, ADR 0002); снапшот публикуется после каждой команды |
| `GET /api/schema` (схема компонентов движка) | ✅ | снимок реестра: зарегистрированные компоненты, их адресуемые поля (путь, тип, `writable`) и варианты enum-компонентов; версия схемы — хеш содержимого; публикуется движком один раз при старте |
| Инспектор редактора по схеме | ✅ | секции и строки строятся из `GET /api/schema` (виджет — по JSON-форме значения), запись одного поля — generic-командой `set_field` (`Mutation::SetField`, путь разбирает движок); «Add Component» добавляет компонент целиком значением по умолчанию, которое публикует движок |
| Нативный UI-крейт | 🗑️ | удалён (август 2026): `crates/ui*`, форки, vello/boa-стек; нативный режим рендерит 3D-сцену без UI-overlay |

### Аудио, физика, прочее

| Фича | Статус | Комментарий |
|---|---|---|
| Аудио-база: `AudioSource`/`AudioListener`, декодер (symphonia), бэкенды cpal / Web Audio | ✅ | `crates/audio/`; в настоящий момент файл активно дорабатывается |
| DSP на GPU, процедурный звук | ❌ | |
| `PhysicsEngine` trait + встроенный движок (Sweep-and-Prune, импульсный солвер, collision layers/masks, triggers, точный raycast, SIMD-wide батч-солвер G7) | ✅ | `crates/physics/`; `RigidBody` поддерживает взаимную фильтрацию layer/mask, trigger bodies дают deterministic enter/exit events без импульсов, raycast точно пересекает sphere/OBB/capsule, а angular CCD имеет bounded box/capsule sweep; G7: `wide.rs` (SIMD-wide CPU), `gpu/` (GPU, feature `gpu`; ядра написаны на Rust и транслируются в WGSL через LLVM IR — `crates/gpu-si`/`crates/gpu-avbd` → checked-in артефакты в `crates/physics/src/gpu/`, проверены naga и lavapipe-тестами в quality-гейте; изотропная строка — `contact_math.rs` как CPU-референс, `gpu_contact_row_matches_cpu_kernels` — согласие с транслированным ядром по slip); GPU SI решает контакты волнами (в волне тела попарно дизъюнктны) — без гонок между workgroup'ами, диспатч детерминирован между прогонами, position-стадия покрывает и GPU-контакты, стек 8×20 держится (issue #286); второй impl — `AvbdEngine` (`avbd/`, AVBD M1 ✅ 2026-09-12 + остатки M2 ✅ 2026-09-15: стек боксов, Ball/Revolute/Prismatic/Fixed/Distance/Rope/Spring/Wheel/Gear/SixDof + limits/motors (пружина подвески, spin-мотор, per-axis лимиты, обобщённый `JointMotor` velocity/position/servo + `set_joint_motor`), анизотропный/rolling/torsion friction, триггеры/contact-события, raycast-паритет, детерминизм (канон-снапшот + Strong-Confluence 1-vs-32), Engine-уровень fracture, sleep/wake с impact/overlap-гейтами, linear TOI, tall sphere-tower (6 сфер drop-settle), GPU-ядро rung-1/rung-2/rung-3 (`crates/gpu-avbd`: `Mat3`-эквивалент, фикс-массивы, `helpers` в Rust; rung-3 — `cs_main_multi`/`cs_main_scene_dual`, все 11 типов суставов, анизотропное/rolling/torsion-трение и GPU-деформируемые тела #350 M0–M4, opt-in `set_gpu_multi_solver`, default off; **GPU broadphase/narrowphase pair discovery (часть #621, в работе)** (`ornis-gpu-avbd::broadphase` + `GpuPairDiscovery`, opt-in `set_gpu_pair_discovery`, default off: три кернела одной compute-цепочкой — clear → insert в 3D-сетку → fused narrow (скан 3×3×3 ячеек + точный narrowphase + contact-манифолды), один readback и каноническая сортировка пар на хосте; Sphere/Box-сцены, parity-тесты со стопками, смешанной сценой на 180 шагов и плотной 3D-решёткой; фолбэк на CPU наблюдаем через `gpu_pair_stats().fallback_steps`/`gpu_pair_stats().last_fallback_reason`, нефинитные координаты — через `cpu_exhaustive_broadphase_steps`; A/B на M1 (медиана, 1000/4096/10648 тел): плотные 3D-сцены — GPU быстрее CPU в 1.7–13.5× (сферы) и 2.4–6.2× (mixed на 4k/10k), разреженная цепочка и mixed на 1k — CPU быстрее (0.4–0.6×), device-resident merge/CSR/coloring вынесены в продолжение #621); intra-engine опции — M3 ✅ 2026-09-16 (`RoutingKind::Islands`: общий реестр + острова по AABB/связям джойнтов + rebuild с mass-restore + гистерезис сна, тесты `solver_split`/`solver_lifecycle`/`solver_split_invariants`, метрика `SplitMetrics`; hardening PR #12 ✅ closed 2026-09-17); второй удар после баунса 30 м/с закрыт (per-body центры патча + no-collide pin-джойнтов); CPU-deformables в AVBD (#348): StVK-ткань с двугранным изгибом и Neo-Hookean тетраэдры шагают в общем цикле (`avbd/deform/`, пины hard, XPBD-путь soft не тронут); контакты деформируемых (#349): self-collision (particle–particle, vertex–triangle, edge–edge) и particle–rigid через AVBD-ряды с трением, warm start и пространственным хэшем (`avbd/deform/contact/`); третий impl — `XpbdEngine` (`xpbd.rs`, standalone, Small-Steps 20×1, rigid-контакты + Ball/Distance/Rope/Spring/Fixed/Revolute/Prismatic, 2026-09-21; deformables-сущности пока нет — план PLAN B2/D1) P8 ✅ 2026-10-03: contact-force пороги (opt-in per-body `contact_force_threshold`, событие `ContactForceEvent{a,b,force,point}`, сила = степ-пик impulse/sub_dt, drain в каноническом порядке) + версионированный RON-снапшот мира (`WorldSnapshot` v1, тела/джойнты/warm/sleep/тюнинг, to_ron/from_ron, бит-идентичное продолжение на SI/Single; AVBD/XPBD/Islands — громкий Unsupported, follow-up) |
| Подключение Rapier/Jolt через трейт | ❌ | трейт есть, адаптеров нет |

**Physics hardening (2026-09-17, PR #12 — ✅ closed):** AVBD angular locks now keep
relative errors in body A's frame and apply torques/Hessians in world space
(SixDof and Fixed). Nonzero warm reactions are never discarded by a
mass-scaled epsilon; regression tests cover world-frame covariance and
small-inertia equilibria. M3 lifecycle hardening now routes swept contact/joint components before a
common fixed step, preserves joint rest state and driver/event baselines across
rebuilds, exposes per-solver/coupling timings, and queries the current global
registry even before a pending rebuild. Dense handles are stable across migration;
removal swaps the last body into the removed slot. ✅ Closed 2026-09-17 — gate green (`966bac9`), merged via PR #13 (`0a26089`), CI sharded into 5 jobs (`28e7301`). Box inertia now
uses full side lengths (fixing a factor-of-four error); fracture preserves the
rigid velocity field, and contained/crossing primitive queries keep signed
overlap rather than reporting false separation. Joint sleep also requires a small
constraint residual; limit reactions unwind before deactivation, and CCD hits
are recorded before velocity clamping so fracture cannot lose them. GPU
layouts now use one iterative const table rather than exponentially nested
expressions or deep query chains. Helper paths resolve in the caller module,
and the GPU feature declares its production naga dependency explicitly. CI builds use two compiler
jobs and line-table debug info (debug assertions stay enabled).

### Не начато

- **Мутации мира (бывшая фаза 6 «Скриптинг», унифицирована 2026-09-22)**: реестр компонентов (F0) ✅ (`ComponentRegistry` + `#[derive(RegisterComponent)]`; derive отклоняет serde-опции, меняющие форму JSON — пути схемы следуют именам полей, иначе редактор адресовал бы значения, которых нет на проводе); единый протокол записи контента — `Mutation` + `apply_mutations` + `MutationBus` (`crates/core/src/mutation.rs`): редактор (`set_component`) и вычислительные продюсеры (будущие языки) говорят одним языком, отчёт один (`MutationReport`); продюсеры дренируются `mutation_tick` в PostFrame. Полевый уровень (2026-09-27): `FieldPath`/`FieldMeta`, `Mutation::SetField`, `RigidBody`-поверхность и generic sync-harness в `ornis-app` (parity с типовыми мостами; SI hot path остаётся типизированным). Языковые адаптеры Rhai/Rune/Python и вендоренный `third_party/rustpython-vm` **удалены** (ноль prod-потребителей; шов под язык — `MutationProducer`, подключится когда появится контент). История фазы — в git и [audit-2026-08-22](docs/quality/audit-2026-08-22.md) (решения F0/D1)
- **Asset Pipeline (фаза 7)**: build-time сканирование ассетов — ❌; hot reload сцены ✅ (`FileWatch`, mtime `editor/scene.ron`, без `notify`)
- **NUMA-aware allocation** — ❌
- **BendRT как compute-бэкенд** — ❌ не портируем (свой компилятор, Metal/CUDA-only, bimodal); открыт только спайк cube-scheduler для однородных фаз (IDEAS §24.3)
- **Мультиплатформенные тесты/miri (фаза 11)** — ❓ не верифицировано

## Roadmap

### Следующий интеграционный этап

`ornis_core::World` уже даёт общий логический контейнер `Resources` с
`SmartStore` и `Schedule`, а `ornis_core::Engine` — frame host с ресурсами
`Time`/`FixedTime`: fixed schedule выполняется bounded 60 Hz accumulator'ом,
после чего once-per-frame schedule запускается один раз. Native и WASM
render loops уже используют общий `GameWorld`/`RenderExtract`/`RenderFrame3D`
контракт после serialization boundary. Окружение сцены живёт компонентами
`Light`/`Camera`/`Ambient` (ADR 0002): корневые поля файла только
материализуются при загрузке, а `RenderLights::from_scene` читает компоненты.
Свет и клиентская камера ставятся через
`GameWorld::set_ambient(Color)` и `GameWorld::spawn` (`DirectionalLight`,
`StudioLights`, `OrbitCamera`). `set_ambient` меняет только ambient: если
света ещё нет, публикуется риг с пустым списком направленных источников.
`spawn(DirectionalLight)` добавляет ровно этот свет.
`DirectionalLight::default()` запрашивает карту теней (`ShadowCast::Enabled`);
`..Default::default()` на примере вроде `anim` включает её у каждого такого
света (лимит — 4 слоя 1024² и 2 куба). `StudioLights::default()` оставляет
тень только у key, fill — `ShadowCast::Disabled`. Ресурс
`RenderLights::default` и RON без поля `shadow` по-прежнему без карт
(serde-дефолт `ShadowCast::Disabled`). Студийные key и fill —
явный `spawn(StudioLights::default())`. Ресурс `RenderLights` хранит
ambient как `Color`, а множители `ambient_intensity` и `exposure` как `Lux`
(старый payload без
этих полей получает `Lux(1.0)`, не ноль); в GPU-буфер цвет и множители
попадают сырыми `f32` только в `Renderer3D::set_lights`. Орбитальная
камера из `CameraDesc` строится через `OrbitCamera::from_desc`. У `CameraDesc` есть
`output`: окно (по умолчанию, поле не пишется) или именованная текстура
(`Texture { id, width, height, format }`) — камера с текстурной целью рисует свою сцену в
эту текстуру раньше окна, а `MaterialImages.render_targets` привязывает её к слоту
материала по тому же имени (слоты цвета: `base_color` и `emissive`); `layers` камеры
ограничивает видимые объекты по компоненту `RenderLayer` (маска исключает
объект-экран из собственного изображения), `order` задаёт порядок камер. Привязка
по имени переживает resize: текстура пересоздаётся, имя и слот материала остаются.
`viewport` задаёт область вывода внутри окна (`Relative { x, y, width, height }`
в долях или `Pixels { x, y, width, height }`, начало — левый верхний угол); без
него камера занимает всё окно. Несколько активных `Camera` компонентов рисуются
одновременно: первая активная остаётся интерактивным видом (orbit-камера), все
активные рисуются в порядке `order`, каждая в своей области, и более поздняя не
стирает нарисованное предыдущей вне своей области (сплит-скрин, миникарта).
Проекция камеры строится по соотношению сторон её области.
Реестр
ассетов живёт на мире (`assets` / `assets_mut`),
`world.load::<Model>(path)` грузит модель, `spawn(ModelSpawn { model, position, .. })`
возвращает корень иерархии узлов (локальный `Transform` корня — position/rotation/scale,
`ChildOf`, примитивы — дети узла) или `SpawnModelError`, если хендл не загружен
или родитель мёртв (мир не меняется). `ModelSpawn.material: None` оставляет
материал glTF: `metallicFactor` пишется как непрерывный `Metallic` (кламп к `1` — пресет `Metal`, иначе `Dielectric` с этим числом). `Some(Surface)` после конвертации переписывает на каждом
примитиве только roughness, metalness и specular weight. `set_environment_light`
пишет явный вес IBL в `RenderLights` (куб не создаёт); пока его не звали, вес
по-прежнему 0 без куба и 1 с кубом.
`spawn_scene` — корень RON-сцены. Клип запускается через
`play_animation(root, name, duration)` (именной старт с кроссфейдом для
скелета и объектных треков; `duration = 0` — мгновенный рез, как и
повторный старт в полёте фейда — фейд один на сущность) или через
`entity_mut(root).animator()?.play(name)`; пауза/стоп/резюме —
`pause_animation`/`stop_animation`/`resume_animation`. Слои поверх базового
клипа — стек `SkelLayerStack`: `set_skel_layers(root, stack)` (типизированный
вход фасада) ставит весь стек сразу — замена, не добавление, — а слои
смешиваются снизу вверх по маске `JointMask` (upper-body поверх locomotion
и любые комбинации). Дерево анимаций поверх слоёв — `SkelTree`
(ноды `Clip`/`Blend1d`/`Blend2d`/`Machine`/`Switch`, порядок нод = порядок вычисления):
ставится `set_skel_tree(root, tree)` (отклоняет битые деревья — неизвестные
`ClipId` листьев, оси без параметров, не строго возрастающие позиции,
неполные решётки или совпадающие оси blend2d, не-конечные числа, пустые
состояния машин или пустые дети Switch,
переходы машин вне диапазона
или с не-конечным порогом/фейдом), параметры задаются `set_tree_param(root, имя, значение)`, веса
blend1d детерминированы (не более двух соседних нод), blend2d берёт
билинейные веса до четырёх углов ячейки решётки, state machine
(`Machine`-нода) переходит между состояниями-нодами по условиям на
параметрах и кроссфейдит их по семантике `SkelFade` (летящий фейд не
прерывается), селектор (`Switch`-нода) выбирает ребёнка округлённым
целочисленным параметром (вне диапазона — кламп к краю) и кроссфейдит
смену выбора с той же семантикой `SkelFade`, а фаза листьев при переходах выравнивается по меткам
`set_clip_sync_marks(clip, метки)` (именованные позиции в цикле клипа:
одноимённые метки уходящего и входящего клипа попадают в один момент
времени, лист без пары не трогается), и дерево целиком
вытесняет `SkelPlayer` на этом корне: playback-входы отвечают
`PlaybackError::TreeDriven`, пока корень не снят с дерева
`clear_skel_tree(root)`.

**Морфы (blend shapes, #153).** glTF `primitive.targets[]`
(`POSITION`/`NORMAL`/`TANGENT`-дельты), `mesh.weights`, `extras.targetNames`
и канал анимации `weights` (`LINEAR`/`STEP`/`CUBICSPLINE`) импортируются
(`ornis-gltf` → `MorphTarget`/`MorphWeights`, `LoadedAnimTrack::morph_weights`,
без учёта в `ImportStats.skipped_*`). Компонент `MorphWeights` (вектор весов
на сущность) сэмплируется `MorphSampleSystem` (`morph_sample`,
`rest + w·(pose − rest)`, `mesh.weights` — rest); `AnimTrack::morph_weights` —
трек весов в клипе. Применение **до скиннинга**. CPU-эталон —
`apply_morphs`/`apply_morphs_full` (чистая функция; вес 0 — бит-в-бит база,
вес 1 — база+дельта, линейность, ренормализация нормалей, fallback для
`SkinnedDraw::Cpu`, `skel_skin_cpu` морфит bind-pose до скина). GPU —
compute-prepass `render::morph`: `ornis-gpu-morph` (stable Rust → LLVM IR →
WGSL, без рукописного WGSL) считает **один** морф на vertex-slot в отдельный
vertex-буфер, который читают и цвет, и тень — поэтому production-шейдеры
`vs_main` / `vs_main_skinned` / теней **не меняются**, а `@builtin(vertex_index)`
в indexed-draw (это индекс, не слот) не нужен. Дельты — в одном storage-буфере,
SoA по таргетам, веса на инстанс, нормали/касательные ренормализуются;
**top-N = `MAX_ACTIVE_MORPHS = 8` по весу** через `select_active_morphs`.
Ширина строки — параметр диспатча (`11` слов classic, `19` skinned: хвост
joints/influences копируется verbatim), так что один пайплайн обслуживает
оба. Веса 0 — copy-path без арифметики, кадр бит-в-бит как без морфов.
`SkinnedDraw::Cpu` морфит+скиннит в `skel_skin_cpu` (та же геометрия в тени);
base-буферы `VERTEX|STORAGE`.
GPU-паритет с CPU-эталоном (ε, веса 0 — бит-в-бит, skinned-хвост, cap,
кадр через production staging, тень следует за деформацией) —
`crates/render/tests/morph_gpu.rs`, `morph_production_gpu.rs`,
`morph_frame_pixel.rs` (lavapipe `ORNIS_REQUIRE_GPU=1 WGPU_BACKEND=vulkan`);
CPU-эталон unit-тесты — `crates/animation/src/morph.rs`. Goldens не
перегенерированы; `baseline.json` ужат (Score 76.6 % против 75.6 % на master). События по ключам на клипе —
`set_clip_events(clip, события)`: именованные метки `at` 0..1 цикла
клипа (типа синк-марок), пересечения курсором вперёд/назад (с петлёй;
одно событие — одно пересечение) копятся в очередь `AnimEventQueue` на
сущности-владельце (ставится явно; без неё события тихо теряются) и
дренируются приложением каждый кадр. Эмитят все шагающие курсоры —
плееры, слои, листья/машины дерева (в очередь корня) и уходящие
курсоры кроссфейдов (включая нулевой вес: событие несёт эффективный
вклад курсора в позу — вес плеера × веса дерева × доля кроссфейда,
«достаточно громко» фильтрует приложение); порядок — по моменту
пересечения. IK —
`set_skel_ik(root, эффекторы, база)` (`IkStack` на корне:
`Effector::TwoBone` — цепи root→mid→end, `Effector::LookAt` — локальная
ось сустава на цель, `Effector::Ccd` — хвостовая цепь любой длины
root→end у цели (только повороты, длины костей целы), все в модельном
пространстве корня, по порядку
записи; `BasePull { joint, weight }` — таз подводится к недостижимым
целям two-bone эффекторов (взвешенное среднее недолётов; достижимые
цепи входят в него с нулём и держат таз; look-at не
тянет); мировые цели — `set_control_rig(root, rig)` (`ControlRig`:
цель авторится в мировой точке, фасад переводит её в модельное
пространство корня через его `GlobalTransform`, §8.8): стадия
`apply_ik` правит анимационную позу после дерева/слоёв и **до**
ragdoll-бленда (физика с весами побеждает; §8.2, §8.6, §8.7). Режим
исполнения IK выбирается на корне — `set_skel_ik_mode(root, IkMode)`
(`IkMode::Cpu` по умолчанию; `IkMode::Gpu` — запрос, рендер может
отклонить его по правилам §8.9 и оставить корень на CPU): в GPU-режиме
сэмплер публикует позу до IK в `IkLocalPose`, а compute-проход
`IK → FK → палитра` пишет палитру скиннинга прямо на GPU. Ретаргет —
`set_retarget_map(цель, источник, соответствие)` (`RetargetMap` на
корне цели): явные пары «сустав источника → сустав цели» без
авто-подбора, перенос локальных каналов со шкалой позиции по отношению
длин покоя rest-костей; не перенесённые кости остаются в покое, узлы
иерархии не перепривязываются. Карта одна на корень: через неё играют
базовый курсор, кроссфейд, слои и листья `SkelTree` (§8.3). Root motion —
`RootMotionDelta` на корне (горячий лейн, каждый кадр, ставится явно и
сэмплером не создаётся): движение корневого сустава за шаг курсора
(петля прошивается без потери движения). Дельта — смесь вкладчиков
позы: кроссфейд по доле на начало шага, фолд листьев дерева по
эффективным весам, слои снизу вверх по `weight · mask[корень]`; битое
дерево оставляет identity. Трек корня резолвится через `RetargetMap`
(позиция × `scales`). Применяет хост — в трансформацию, в симуляцию
или копит на фикс-тик (§8.4). Motion matching —
`match_motion` (ближайший кадр по позе и скорости корня),
`time_at_distance` (фаза по пройденной дистанции), `warp_weight`
(сила two-bone IK в окне контакта) — запросы хоста, не стадия
сэмплера (§8.5). Варп траектории корня — `motion_warp.rs`:
`warp_root_delta` доворачивает дельту корня к цели окна («шаг на
платформу», приземление). Переход на выбранный кадр — `SkelInertia`
(инерциализация): хост ставит `SkelPlayer` на кадр и вставляет
компонент со снапшотом уходящего курсора; первый проход захватывает
поосуставные смещения, замораживающие уходящую позу (исчезнувший клип —
как покой), база гасит их за `duration` (линейно) и компонент уходит из
лейна сам; слои поверх живьём, дерево-корни игнорируют. Ragdoll (шов «физика ↔ скелет») — два пути: ABA-цепь
(skinned-pose) и G5-мировые суставы `set_ragdoll_g5` (контакты/верёвки
родные); модель
`RagdollDesc`/`RagdollBone`/`RagdollMode` в `ornis-animation` и фасад
`set_ragdoll`/`clear_ragdoll`/`set_ragdoll_mode`/`set_ragdoll_mode_fade`/
`set_ragdoll_weight`/`update_ragdoll`
(`crates/app/src/ragdoll_wiring.rs`): срезы 1–4 готовы — привязка
ABA-цепи на bind-кадре, бленд «физика → анимация» (физическая поза
в model space скелета смешивается с анимационной в `finish_pose` по
`RagdollBlend`: режим `Physical`/`Blend` c маской `JointMask`, битый
кадр пропускается со счётчиком `skipped_frames`, масштаб остаётся
анимационным) и «анимация → физика» (фикс-тик ABA на фикс-плане,
приводы при `w < 1` держат анимацию, переходы весов с прогрессом по
`Seconds`, точечный вес) плюс контракт — полный набор типизированных
отказов фасада (каждый пишет ничего) и детерминизм фикс-тика
(повтор кадра = повтор позы); контакты с
миром — срез 5 ✅ (explicit coupling `docs/ragdoll-design.md` §8.5:
прокси-тела звеньев в мировом солвере, `ragdoll_proxy_sync` перед
шагом мира, дренаж контактных импульсов → `apply_impulse` в ABA,
self-collision слоями; интеграционные тесты — приземление на тело
мира и бит-детерминизм); GPU-цепь ABA — opt-in feature `gpu` у
`ornis-app` (нативно): владелец цепи на фикс-плане берёт device/queue из
рендер-ресурсов, степает цепь без ожидания и отдаёт pose-буфер в
IK-проход GPU→GPU без readback (`docs/ragdoll-design.md` §8.7) — дизайн
`docs/ragdoll-design.md`, срезы — `PLAN.md` п. 6. Ломающее изменение
API (PR #180): старое `play_animation(entity)` (резюм) теперь
`resume_animation`; `PlaybackError` — enum `Missing`/`UnknownClip`/
`InvalidClip`/`TreeDriven` (больше не `Copy`; `InvalidClip` — `fade_to_clip`
отклоняет чужой или выдуманный `ClipId` до любой записи; `TreeDriven` —
playback-входы отказывают на корне с деревом, снять дерево —
`clear_skel_tree(root)`), `set_skel_tree` отклоняет битые деревья,
`set_skel_layers`
(бывш. `set_skel_layer`) принимает весь стек `SkelLayerStack` — прямые
вставки `SkelLayer` в лейн сэмплер больше не читает, слой молча перестаёт
работать, — `IkStack.constraints: Vec<TwoBoneIk>` стал
`effectors: Vec<Effector>` (и `base: Option<BasePull>` — §8.7 таз),
`set_skel_ik(root, эффекторы, base)` принимает этот список,
`set_skel_ik(root, [], _)` чинит стек (корень возвращается к «без
стека»), а `solve_two_bone_ik`/`solve_look_at` принимают
переиспользуемый scratch (`&mut FkScratch`) — солверы не аллоцируют, и
`compose_model_matrices`
теперь пишет матрицы в caller-owned буфер:
`compose_model_matrices(.., out: &mut Vec<Mat4>) -> Option<usize>`. Окно открывает `ornis::run`
с заголовком мира (`set_title`, по умолчанию `Ornis Engine`). Сэмплинг пишет
локальный `Transform` целевого узла (object-треки и суставы, отображённые
через `node_to_entity`), поэтому дети двигаются распространением позы.
Иерархия живёт в
`ornis_core`: локальный `Transform`, мировой `GlobalTransform` (система
`propagate_transforms` до извлечения кадра и до physics sync), связь
`ChildOf` и кэш `Children`, имя `Name`. Скрытый пол витрины живёт
в `src/main.rs`, не в `GameWorld`. `InputState` теперь является
backend-neutral resource; native winit и WASM orbit adapters записывают
keyboard, mouse, pointer and wheel input, а browser render frame публикует
его через `Engine`. Gameplay consumers подключены через
`ornis-app::install_gameplay_physics_bridge` (`Velocity→RigidBody` fixed +
`RigidBody→Position/TransformDesc` frame) в `EditorSession` (`GameWorld`) и native showcase:
browser `WASD`/`InputState` (WS `POST /api/input` → `apply_browser_input`)
ведёт `Player` в том же DAG, что физика и render extraction. Остаётся
расширить orchestration на audio-домен — полный
единый runtime без отдельной render-фазы extract остаётся будущей
целью.

Полный план (сделано / частично / приоритеты / анти-цели) — в [`PLAN.md`](PLAN.md).

### Ближайшее: оживить браузерный редактор

1. ~~**Обработчик команд engine ↔ editor**~~ — ✅ сделано: в режиме
   `editor-only` поток `editor-world` (`crates/app/src/session.rs`, `EditorSession` на `GameWorld`) читает `cmd_rx`
   и исполняет команды из `POST /api/command` на живом editor-only ECS-мире.
2. ~~**`GET /api/scene`**~~ — ✅ сделано: сцена сериализуется в JSON
   (version/сущности с transform/mesh/material и компонентами окружения;
   корневые lights/camera/ambient — производные, ADR 0002),
   снапшот кешируется сервером; при старте мир загружает `editor/scene.ron`.
3. **Связь `editor.js` ↔ REST** — ✅: иерархия и футер живут на
   `/api/scene` и `/api/status` (polling), создание из UI работает;
   редактирование компонентов — generic-командой `set_component` через
   реестр компонентов (решение D2, реализовано; см.
   [audit-2026-08-22](docs/quality/audit-2026-08-22.md)): сервер и UI
   обмениваются serde-каноничным JSON, новый компонент движка становится
   редактируемым регистрацией в реестре — без правок engine-side кода.
   Инспектор UI уже сейчас правит name/transform/material через неё.
   ~~Сохранение/загрузка сцены~~ — ✅ сделано: меню File → Save/Reload шлёт
   `save_scene`/`load_scene` (атомарная запись `editor/scene.ron`, события
   `scene_saved`/`scene_loaded`/`error`, результат показан в футере).
4. **WASM-canvas ↔ живой ECS** — ✅: после serialization boundary
   viewport восстанавливает snapshot в browser-инстансе общего `GameWorld` (`crates/app`),
   запускает `Engine`/`RenderExtract` и рисует через `RenderFrame3D`; источник —
   `/api/scene` (polling ~1/с, без fallback) через единый runtime, есть orbit-камера.
   Browser `WASD`/`InputState` теперь проходит через cross-domain bridge
   `ornis-app::install_gameplay_physics_bridge` (`player_input` → `Velocity` →
   `velocity_to_body` → physics solver → `body_to_transform` → `Position`/
   `TransformDesc`) в том же `Engine::run_frame` DAG, что и editor/native;
   `browser_wasd_input_drives_player_through_gameplay` верифицирует 2-тактный
   `Input→Velocity→RigidBody→Position` путь. Остаётся расширить bridge на
   audio-домен (мутации мира уже в том же DAG через `mutation_tick`).
5. ~~WebSocket server-push для `/api/events`~~ — ✅ реализован: upgrade на `/api/events`, heartbeat ping, reconnect; polling остаётся fallback.

### Фаза 6 — Мутации мира (бывший «Скриптинг», унифицирован 2026-09-22)

Реестр компонентов (F0) → единый протокол записи: `Mutation` +
`apply_mutations` + `MutationBus`/`MutationPlugin` (`crates/core/src/mutation.rs`).
Редактор и вычислительные продюсеры (будущие языки — через
`MutationProducer`, батчинг — сам поток `Vec<Mutation>`) — один язык,
один applier, один отчёт. Языковые адаптеры удалены (см. «Не начато»
выше). Подробно: фаза 6 в [`PLAN.md`](PLAN.md), решения F0/D1/D2 в
[audit-2026-08-22](docs/quality/audit-2026-08-22.md).

### Фаза 7 — Asset Pipeline

Build-time сканирование `/assets` (парсинг CSS/SVG/HTML/MTLX, генерация
Rust-структур и бинарных слепков для Sparse Sets) — позже. Runtime hot
reload сцены уже есть: editor-world следит за mtime `editor/scene.ron`
(`SceneFileWatch`, без `notify`) и перезагружает мир; фронтенд подхватывает
новую версию через `/api/scene`.

## Ключевые архитектурные идеи

Полная версия — в [`IDEAS.md`](IDEAS.md) (28 пронумерованных разделов идей). Суть:

1. **Невидимый ECS.** Пользователь пишет `entity.position += entity.velocity`,
   макросы превращают AoS-код в SoA-хранилища (Sparse Sets: плотный `data` +
   страничный sparse-индексатор + bitset). Мутации O(1), без Archetype Move.
2. **Компилятор как оптимизатор.** ZST-маркеры (`GpuLane`/`CpuLane`) задают
   статический типовой маршрут там, где он уже известен; runtime
   `Dispatcher::decide` выбирает по порогу (исполнение CPU-only в core,
   GPU — в `ornis-wgpu-backend`: `AutoLane`/`GpuLanes`). Статический
   профайлер анализирует AST (размер типа, ветвления, access pattern)
   и генерирует пороги.
3. **Инструкции вместо данных.** CPU шлёт GPU не массивы float'ов, а команды
   («примени гравитацию к Position»); данные живут там, где созданы
   (Command-Based Sync + Data Residency).
4. **Детерминизм (Strong Confluence).** CPU-пути с честными декларациями и
   коммутативными аккумуляторами должны давать побитово одинаковый результат
   при любом числе потоков (тесты с `RAYON_NUM_THREADS=1` и `=32`); GPU-путь
   сознательно не обещает bit-identical результат.
5. **Открытые стандарты.** OpenPBR как модель затенения, MaterialX как формат
   материалов — совместимость с VFX/AAA-пайплайнами, без изобретения своего PBR.
6. **Плагинные трейты.** `PhysicsEngine` (своя лёгкая физика + Rapier/Jolt/PhysX)
   и `RenderBackend` (свой wgpu-рендер + возможность замены).
7. **Браузерный редактор.** Нативный UI-движок удалён (август 2026): доведение
   его до production сопоставимо с командой браузерного движка. Редактор —
   веб-приложение, сцена — WASM/WebGPU в `<canvas>`. История нативного стека —
   в git-истории.
8. **Проектирование на уровне типов.** Инварианты — в типах: newtype-хендлы
   (`BodyHandle`, `EntityId`, `TextureHandle`), единицы    (`Meters`, `Seconds`,
   `LinearRgb`, `Color`, `Lux`, `UnitVec3`, `PositiveF32`, `Clamped01`), `enum` вместо
   `bool`-флагов, `Result`/`thiserror` вместо `String`-ошибок, typestate фаз
   (`World<Building/Running>`, `GameWorld<Authoritative/Replica>`).
   GPU-контракт — подмена типа в SDK (`MaterialIdx` → `u32`, прецедент
   `GpuBool`; `repr(transparent)` + `offset_of!`/`size_of` + naga).

## Документация

Основные документы и implementation notes:

- [`README.md`](README.md) — текущее состояние, верифицированное по коду (этот файл)
- [`PLAN.md`](PLAN.md) — план реализации: сделано / частично / дорожная карта
- [`IDEAS.md`](IDEAS.md) — 28 пронумерованных архитектурных разделов (включая исторический §5)
- [`docs/quality/`](docs/quality/) — аудит-снимки качества: baseline/report, coverage, performance и audit;
- [`docs/rendering/`](docs/rendering/) — implementation notes по render-graph, transient pool и Unified Scheduler.
- [`docs/scene-switching.md`](docs/scene-switching.md) — переключение игровых экранов, плавные переходы, экраны загрузки и правила выгрузки ассетов (#502).
- [`docs/build-speed.md`](docs/build-speed.md) — локальное ускорение сборки: jobs, mold, sccache, эксперимент cranelift (issue #659).

Прежние документы (`STRATEGY_PIVOT.md`, `implementation_plan.md`, `SUMMARY.md`,
`ANALYSIS_DOCS_VS_CODE.md`, `GOSUB_INTEGRATION.md`) удалены из дерева при
консолидации (август 2026) — история сохранена в git. При расхождении
любых старых источников с кодом верить коду.

---
## Приложение A — Движок рендеринга и физический движок

> Сверено с кодом (`crates/render`, `crates/physics`) 2026-09-01;
> M3 Islands + hardening — 2026-09-18 (`RoutingKind::Islands`,
> `SplitMetrics`, `split.rs`/`migration.rs`/`avbd/`);
> SI-переименование + иерархия `sequential_impulse/`|`gpu/`|`collision/`
> + `GameWorld` — 2026-09-20 (поведение не менялось).

### A1. Движок рендеринга (`crates/render`)

#### Что есть в коде
- **`Renderer3D`** (`renderer.rs`) — основной рендерер на wgpu. Содержит:
  - **forward-проход** + структуры **G-buffer** (`GBufferTextures`: albedo,
    normal, material_id, world_position, material_params, depth) и pipeline'ы
    `ForwardPass` / `LightingPass` / `CompositePass`.
    ✅ *Спор forward vs deferred закрыт (см. раздел «Рендер»): техника — это
    конфигурация render graph (`Technique`), все три ветки верифицированы
    probe-диффами (гибрид == legacy пиксель-в-пиксель).*
  - Uniform'ы: `CameraUniform` (view_proj, inv_view_proj, cam_pos),
    `PerObjectGpu` (model, normal_matrix, material_index), `GpuLight`+`LightingUniform`
    (ambient + до 4 направленных источников), `InstanceData`.
  - Бюджеты: `max_objects=256`, `max_materials=64`.
- **Материалы**: `OpenPBRMaterial` (20 vec4-параметра, все BSDF) из `ornis_core`, константа `OPENPBR_MATERIAL_SIZE`.
- **`RenderBackend`** (`render_backend.rs`) — трейт + фабрика `create_render_backend` (плагинная точка смены бэкенда).
- **Корректность света (2026-09-12)**: `ggx_ndf_aniso` нормирован по Хейтцу (был завышен ~10⁴× — швы-терминаторы на гладких сферах), `octahedral_decode` чинен для z<0 (было до ~69°); golden-проба перебазирована (`render_probe`, Apple M1).
- **Deferred MSAA (2026-10-05)**: при 4× lighting на рёбрах (расхождение depth / material id / нормали или частичное покрытие) считает свет по каждому покрытому сэмплу и усредняет по покрытию; внутренность и чистый clear остаются sample 0. Очищенный октаэдр `(0,0)` в среднее не входит. Гейт — `silhouette_edge_stays_as_bright_as_the_interior`.
- **GPU skinning normals (2026-10-05)**: после LBS нормаль сустава идёт через inverse-transpose (в палитре рядом с матрицей), тангенс — через саму матрицу. Вырожденный (нулевой) масштаб даёт identity, как CPU-путь. Гейт — `non_uniform_bone_scale_uses_inverse_transpose`.
- **Атрибуты статического glTF-меша**: исходная топология и отдельный MikkTSpace textured view с skin/morph-данными сохраняются через сцену, ECS и snapshot. Native textured extraction выбирает разрезанный view для статического меша с картами; disabled-путь оставляет исходную топологию. Устаревший или повреждённый view и ошибка bake рисуют исходную топологию. Текстурные skinning и morph рисуются без карт; GPU-skinned в forward пропускается, остальные меши кадра остаются.
- **Режимы нормалей (#152)**: `ornis_mesh_editor::NormalMode` — `Smooth` (прежнее area-weighted сглаживание), `Flat` (нормаль грани с раздублированием вершин), `AutoSmooth { angle_degrees }` (сглаживание только через рёбра с углом не больше порога, иначе split) и `Imported` (готовые нормали не трогаются). `recompute_normals` и `EditableMesh::normal_mode` применяют режим; транспорт — зеркальный `ornis_assets::scene::NormalMode` в `MeshAttributes::normal_mode` (по умолчанию `Imported`, поле не пишется, так что старые сцены читаются как раньше). Upload (`mesh_upload::custom_vertices_with_mode`) применяет режим; статический glTF пишет `Imported` при наличии `NORMAL` и `Smooth` иначе, поэтому авторские нормали доходят до GPU, а касательные пересчитываются под итоговые нормали (авторские касательные используются только в `Imported`). Морфящие меши остаются на topology-preserving режиме: их дельты индексированы исходными вершинами.
- **Данные текстур glTF**: все пять изображений, KTX2 с исходными mip-уровнями и `normal_scale`/`occlusion_strength` сохраняются через сцену, ECS и snapshot редактора в `FrameUpload`. Native opt-in загружает их в device-local cache и отображает через `RenderSubmit`/`RenderPresent`; browser/editor viewport отдельно не подключён.
- **Карты нормалей и occlusion (#155)**: opt-in textured deferred (1× и 4× MSAA) и opaque forward (1×) сэмплируют base/MR/emissive/normal/occlusion. Deferred хранит emissive-факторы отдельно от HDR-эмиссии материала. Material AO умножается на SSAO/GTAO и влияет только на ambient/IBL. Статические текстурные меши пишут тени. На отсутствующем normal-слоте используется нейтральный fallback. Native: `--textured-materials` принимает `--aa off` и `msaa`; TAA/FXAA/SMAA, прозрачность, alpha mask, indirect draw и параллельная запись не поддерживаются. Текстурные procedural/skin/morph рисуются без карт; GPU-skinned в forward пропускается. `--textured-forward --aa off` не поддерживает экранное AO. UV-сет и сэмплер общие для ролей. Legacy-путь без opt-in не меняется. Неверный textured view рисует исходный меш; ошибка хоста пропускает кадр. Счётчики видны через `GpuTexturedMaterials::degrade_counts`. Статичный custom-меш переиспользует сконвертированную геометрию между кадрами. Разрезанный view не хранит вторую копию позиций, нормалей и UV, если они восстанавливаются из исходного меша; `resolved_tangents` берёт UV-кадр этого view. Неиспользуемые GPU-картинки вытесняются из кэша. Формат карты нормалей один — `ornis_assets::material_images::NormalMapFormat`. Browser/editor viewport и lavapipe отдельно не подключены и не проверены.
- **Проекционные декали (#168, WIP)**: OBB-бокс на сущности пишет albedo и material-params в deferred g-buffer между geometry- и lighting-пассами; видны только в textured deferred (untextured lighting берёт материал из таблицы, у forward-пути нет списка декалей). Порядок наложения — по возрастанию `priority` (последний сверху), лимит 64 применяется после frustum-culling; на 4× MSAA каждый покрытый сэмпл шейдится по глубине своего сэмпла (`@builtin(sample_index)`, требует `DownlevelFlags::MULTISAMPLED_SHADING`; без него кадр остаётся на 1×), запись ограничена экранным прямоугольником бокса (scissor), так что стоимость 4× не растёт с разрешением вне footprint'а декали. Артефакты 1×/4× генерируются llvm2gpu из `crates/gpu-decal`. Пока только через API: регистрации `Decal` в сценовой модели (`scene.ron`) и текстурного материала декали ещё нет.
- **GPU-частицы (#167)**: `ParticleEmitter` (ECS-компонент: форма Point/Sphere/Box, rate + `burst` (one-shot; с `burst_interval > 0` повторяется по таймеру с `burst_delay` и лимитом `burst_repeats`), диапазоны lifetime/speed/angular_speed, кривые цвета и размера (2..N ключей: линейная пара start→end по умолчанию, до 4 внутренних ключей `ParticleCurveKey { time, size, color }` (время строго внутри (0,1)) в записи частицы, оценка в draw с зеркальной математикой CPU-эталона), blend Additive/Alpha, стиль отрисовки Billboard/Mesh, флипбук sprite-атласа (`ParticleFlipbook`: сетка колонки×строки, число кадров, once/loop, fps), seed, `max_particles`) вытягивается в `FrameUpload::emitters`, регистрируется в компонентном реестре и через `Renderer3D::set_particles` попадает в пинг-понг-список на GPU. Compute-цепочка (`crates/gpu-particles`, артефакт llvm2gpu): clear счётчика → simulate (semi-implicit Euler: гравитация, ветер, drag; коллизия с depth-буфером сцены — `Kill` или `Bounce` с restitution/friction по геометрической нормали поверхности, восстановленной из соседних текселей глубины; выжившие дописываются атомарным счётчиком) → spawn на эмиттер (stateless hash `(seed, birth)`: позиция, скорость, lifetime, начальный угол и angular speed, параметры флипбука; кадр атласа выбирается в simulate по возрасту со случайной фазой от birth, UV-окно кадра считается в vertex-стадии) → args (indirect-записи billboard, ленты и indexed mesh по окнам рангов; одно окно на весь список, когда порядок не важен) → для alpha ещё pad + bitonic sort far-to-near. Billboard vs/fs и mesh-вершина `vs_main_mesh` (индексный draw общего меша кадра, по инстансу на частицу, вершина трансформируется записью частицы; общий fs), стиль-гейт в `COL_VIEW.x` схлопывает чужие инстансы; billboard, ленты и mesh чередуются по окнам отсортированного списка (#553: порядок alpha-смешивания не зависит от стиля, аддитив остаётся order-independent — точный порядок при числе частиц не больше числа окон, дальше инверсия возможна только внутри окна из `ceil(live/DRAW_WINDOWS)` рангов); soft particles по глубине сцены (плавный fade на `soft_distance` вместо жёсткого шва), премультиплицированное смешивание `ONE/ONE_MINUS_SRC_ALPHA` (аддитив несёт alpha 0; mesh-частицы всегда идут через alpha-пайплайн). Пустой список не записывает команд: кадр бит-в-бит равен кадру без пасса. CPU-эталон — `particles::reference` с тем же seed (включая ответ коллизии `collide`); GPU-гейты `gpu_parity_*` сверяют позиции и число живых, порядок сортировки, soft-ramp, коллизию, mesh-стиль, style-гейт billboard-пайплайна, порядок alpha-смешивания между стилями и разбиение args на окна. **Трейлы (#550)**: `ParticleEmitter::trail_length` (0 по умолчанию) включает ленту-ribbon: simulate кладёт позицию и возраст каждого шага в кольцо истории (до 8 точек, т.е. 7 сегментов ленты) внутри записи частицы, отдельная vertex-стадия `vs_main_trail` разворачивает её в triangle strip с затуханием по возрасту сегмента (лента рисуется для billboard- и mesh-стилей: mesh-частица рисует ленту отдельным ribbon-пайплайном рядом с инстансом общего меша), а args публикует indirect-записи billboard/ленты/mesh по окнам рангов (лента, спрайт и меш чередуются по глубине, включая mesh-эмиттеры с трейлом); память ограничена (`capacity × RECORD_WORDS`, кольцо перезаписывает старое), при нулевой длине лента не записывается и кадр бит-в-бит прежний, GPU-гейт `gpu_parity_trail_*` проверяет охват и совпадение истории с CPU-эталоном. Демо-сцена четырёх луков (огонь/дым/искры/дождь) запускается штатным примером `cargo run -p ornis-render --example particles_probe`; стоимость N эмиттеров × K частиц (billboard/mesh, с сортировкой и без) с CPU record-временем и GPU-временем пасса через timestamp query печатает таблицей `cargo bench -p ornis-render --bench particles_bench -- --quick`. **Ассет эффекта (#554)**: `ParticleEffect` (RON: список эмиттеров с локальным offset + общие `ParticleForces`/поле) грузится ссылкой `ParticleEffectRef` из сцены через sandbox сессии в runtime-компонент; extraction раскрывает его эмиттеры после компонентного пути (слоты `1..`), силы эффекта становятся кадровыми, если явный ресурс `ParticleForces` не задан, реестр отдаёт оба компонента инспектору, а сцена сохраняет только ссылку. **События и субэмиттеры (#551)**: simulate пишет смерть частицы и попадание в depth-поверхность в ограниченное кольцо событий (тип, birth id, стабильный owner-эмиттер, позиция, возраст) с честным счётчиком дропов при переполнении (кольцо общее для всех субэмиттеров кадра, поэтому шумный родитель может вытеснить события тихого); `SubEmitter` (опциональное поле `ParticleEmitter`, по умолчанию `None` — кадр не меняется) вторым проходом того же кадра спавнит N детей на событие родителя: seed ребёнка = seed дочернего эмиттера xor тег события, birth ребёнка = тег + индекс, где тег хеширует birth родителя, child owner, тип события и возраст частицы (повторные события одной частицы не переиспользуют id живого ребёнка). CPU-эталон `reference::EventRing`/`simulate_events` повторяет учёт событий и дропов, GPU-гейты проверяют порождение детей по смерти и по коллизии и честность счётчика дропов. **Коллизия с физикой (#552)**: simulate тестирует ограниченный набор аналитических коллайдеров (сфера/OBB/полупространство), который `PhysicsRuntime` публикует из тел мира на каждом fixed step (`ornis_physics::particle_colliders`): бюджет `MAX_COLLIDERS = 64` (не больше 64·12·4 байт аплоада на кадр), лишние тела отбрасываются со счётчиком. Тест мировой, поэтому объекты вне экрана и перекрытые тоже учитываются, в отличие от depth-пути; ответ — нормаль контакта, позиционный push и отражение с restitution/friction только для входящей скорости (исходящую после depth-отскока по тому же телу аналитический проход не гасит). Число запросов копится в GPU-слове `QUERY_COUNTER` (одна атомарная операция на workgroup), CPU-эталон — `reference::collide_bodies`/`simulate_with_colliders`, стоимость меряет бенч `particle_colliders`. **Поле сил (#614)**: `ParticleField::Turbulence` заменяет синусоидальное завихрение на curl noise векторного потенциала из трёх каналов hash-lattice градиентного шума: поле бездивергентно по построению, не имеет короткого периода по осям, параметры — `strength` (амплитуда), `frequency` (циклы на единицу мира), `octaves` (1..=4) и `evolution` (эволюция потенциала по времени симуляции (сумма шагов кадров, накапливается в `f64` в `ParticleState` и в CPU-эталоне; шум не периодичен по времени, поэтому хост не сворачивает само время, а передаёт на GPU сдвиг `evolution · time` двумя частями: целые ячейки решётки добавляются к целочисленному индексу ячейки, а дробная часть `f32` — к координате, так что поле остаётся непрерывным и точность не падает в долгих прогонах)), затухание `1/(1+d²·frequency²)` применяется к потенциалу до взятия ротора; `reference::field_acceleration_at` повторяет математику ядра, `None` и `ParticleField::Attractor` остаются бит-в-бит прежними, гейты — `curl_noise_*` и `gpu_parity_particles_follow_curl_noise`. Прежний синусоидальный режим удалён, потому что регулярная периодичность и ненулевая дивергенция и были дефектом #614; старые ассеты с полем `Turbulence` без `octaves`/`evolution` читаются с дефолтами (`octaves=3`, `evolution=0`), а прежнее поле `phase` больше не участвует.
- **Mip-мапы и KTX2**: `ornis-texture` генерирует полные mip-цепочки RGBA8 (sRGB в линейном пространстве, нормали с ренормализацией); glTF `KHR_texture_basisu` сохраняет готовые уровни KTX2 (optional-источник при ошибке контейнера/чтения откатывается на PNG/JPEG), загрузчик выбирает BC7 / ASTC / ETC2 по включённым GPU-фичам либо RGBA8-fallback. Офлайн-бейк при импорте (`ornis-assets`) пишет KTX2 в кэш; без `basisu` слот остаётся RGBA8, и это видно в `bake_stats` и на повторном импорте. API, границы поддержки, тесты и бюджет памяти — [material-textures.md](docs/material-textures.md). Анизотропия материала — `AnisotropyLevel` (`OFF` = 1, `DEFAULT` = 16, `new(u16)` сатурирует диапазон) на `RenderBackendConfig::material_anisotropy` и общем `material_sampler` текстурного forward (upload уровень не принимает: `GpuTexture::sampler` всегда `DEFAULT`, одна картинка — одна текстура): сэмплеры `LinearRepeat` просят `anisotropy_clamp` уровня, тени/пост (`LinearClamp`) остаются изотропными, а без `DownlevelFlags::ANISOTROPIC_FILTERING` `wgpu` молча отдаёт 1; гейты — `tilted_bands_stay_sharp_with_anisotropy_at_default` и `forward_tilted_bands_follow_backend_anisotropy`. Ручная проверка Metal/Mac ещё требуется.
- **Запись видео (#493)**: `VideoRecorder` живёт на present-пути: `RenderFlush` записывает `copy_texture_to_buffer` итогового изображения в тот же submit, что и кадр, асинхронно мапит буферы и отдаёт пиксели потоку-кодировщику — рендер не ждёт ни map, ни кодирование (при выключенной записи остаётся один поиск ресурса). Постоянный fps: `CaptureGate` пропускает не больше кадра на тик, `FramePacer` дублирует последний кадр при отставании, поэтому длительность файла равна длительности записи; кадры масштабируются в заданное разрешение на потоке-кодировщике. Нативный кодек — H.264 (OpenH264, BSD-2-Clause) в MP4: macOS играет его штатно (QuickTime/Finder), браузеры — через `<video>`, а MP4 позже примет AAC-дорожку без ремуксинга. В wasm C-кодека нет: capture-ядро общее, а хост подставляет `VideoSink` на WebCodecs (`VideoEncoder` + muxer) — этот glue остаётся браузерному viewport'у. Запуск: `--record PATH`, `--record-fps N`, `--record-size WxH`, `F9` — старт/стоп на ходу. Гейты — `recording::tests`: пейсинг, resize, BGRA-readback с паддингом, H.264/MP4 roundtrip с декодированием пикселей и GPU-capture через настоящий readback.
- **Тени + point/spot (2026-09-13)**: `LightDesc::{Point, Spot}` (inverse-square + конус, RON-совместимо); shadow-карты dir/spot — depth-препасс через gbuffer-вершину (VP в `camera`-слот) + PCF `textureSampleCompare` в обоих эвалуаторах (deferred/forward, оба пути — legacy и план); слои `params.w`, 1024²×4. Попутно пойман предсуществующий баг `reconstruct_world_pos` (`depth*2.0-1.0` — OpenGL-ремап при DirectX-глубине; уполовинивал дистанции — spot-конусы/point-falloff были неверны, directional не замечал т.к. `v` ray-инвариантен, golden цел); гейт — `shadowed_directional_darkens_occluded_receiver` + VP-юниты.
- **CSM для directional (2026-10-17, #121)**: 4 каскада (practical split λ=0.5). Сторона карты — диаметр описанной сферы среза, округлённый вверх; свет — только поворот (`look_at` из начала координат), центр сферы снэпится на сетку текселя (stable CSM, как Bevy `calculate_cascade`). Глубина каскада покрывает весь фрустум камеры и AABB кастеров, поэтому объект вне среза и за камерой всё ещё пишет в карту. Отдельный пул 1024²×4 (+16 МиБ, виден в `texture_budget`) и до 4 depth-препассов за кадр. Выбор каскада по view-глубине + blend 8% на стыках (deferred/forward/textured, PCF — hardware `textureSampleCompare`). `RenderSubmit` включает это для перспективной камеры и передаёт AABB сфер инстансов; ортография остаётся на legacy-слое. Прямой `RenderBackend` по-прежнему opt-in через `set_csm_camera` (без вызова — legacy пиксель-в-пиксель). Гейты — сплиты λ=0.5, целый сдвиг текселя и неизменный размер текселя при рыскании, глубина кастеров и соседнего среза, дальний приёмник за последним сплитом, шов blend, `frame_submit_enables_csm_for_perspective`, плюс прежние near-parity и анти-шиммер.
- **Кластерное освещение point/spot (2026-10-18, #130)**: сетка 16×9×24 (тайлы × экспоненциальные срезы глубины 0.5–400 м), compute-пасс назначения (`cluster_generated.wgsl`) — один поток на кластер, sphere-vs-6-плоскостей (у прожектора конус схлопнут в описанную сферу `R = range·(1+tg²θ)/2`), один atomicAdd на спан общего индекс-списка (ёмкость 4096 источников / 128 на кластер / 442 368 индексов; переполнение считается, кадр не роняет). Единый цикл света в shade_lit/forward/textured: голова — записи uniform-окна из storage (байт-в-байт равные `lighting.lights`), хвост — список кластера пикселя (`cluster_light_span`: NDC-тайл × срез по view-глубине, NaN/за-глаз безопасны). Включено по умолчанию (#234): `RenderBackendConfig::clustered_lights` и `Renderer3D::new` стартуют в `true`, при нуле кластеризованных источников (≤ 8 источников или только directional) compute-проход `cs_main` и readback пропускаются, `ClusterParams::clustered` зануляет спан, счётчик цикла = `light_count` (бит-в-бит с legacy). Выключение/включение — `RenderBackendConfig::clustered_lights` / `Renderer3D::set_clustered_lights` (вступает при следующем `set_lights`). Directional остаются в окне (до 8, CSM как в #121); тени кластеризованных источников — отдельно (атлас, фаза 4). Отладка (#306): `ShadingDebug::ClusterHeat` красит пиксель по span его кластера фиксированной рампой (синий→зелёный→жёлтый→красный), а `ClusterLightStats` публикует заполнение сетки (`max_per_cluster`, `mean_per_cluster`, `overflowed_clusters`) неблокирующим readback'ом с задержкой кадра. Гейты — CPU/GPU-паритет назначения, golden-сцена 128 точечных (каждый красит пол своим цветом, `dropped_lights=120` при `cluster_light_stats.clustered=120`), бит-идентичность ≤8 источников, naga-валидация compute-шейдера.
- **Площадные источники (#304, 2026-12-22)**: `LightDesc::{Rectangle, Disk}` (центр + орты/нормаль + полуразмеры/радиус, RON/JSON-совместимо; новые варианты аддитивны, старые сцены читаются как раньше). `GpuLight` не растёт: прямоугольник хранит `u` в `direction.xyz`, `v` в `kind.yzw`, `(range, hx, hy)` в `params.xyz`; диск — нормаль в `kind.yzw`, `(range, radius)` в `params.xy`; `direction.w` = 0 (слот IES, #305). Оценка в общем цикле света (deferred/forward/textured): направление и затухание считаются до ближайшей точки эмиттера, specular-лоб расширяется на угловой размер источника. Кластер берёт сферу `range + описанная` (`sqrt(hx² + hy²)` / радиус). Тень формы не в этом срезе: запрос тени площадного источника отбрасывается и считается в `dropped_shadows` (точечная тень в центре — до #161). Гейты — сериализация всех kind'ов, layout записи 144 байта, CPU/GPU-паритет назначения кластеров с площадными записями, пиксельный GPU-тест «площадка ≠ точка в том же центре, нулевой размер = точка».
- **Цветокоррекция HDR-композита (#164, 2026-12-16)**: `Tonemapper::{Aces (по умолчанию), AgX, KhronosNeutral, None}`; при включённой цепочке до кривой применяются white balance и lift/gamma/gain, после — контраст, насыщенность, 3D LUT 32³ (`.cube`, трилинейно в sRGB-пространстве: `.cube` по соглашению display-referred, а лог-пространство потребовало бы знать кривую, под которую LUT авторился), vignette, хроматическая аберрация и зерно. Identity-LUT распознаётся и пропускается, поэтому кадр бит-в-бит равен кадру без LUT; выключенная цепочка (`ColorGrading::default`) — мастер-путь ACES бит-в-бит (паритет с замороженным DSL-шейдером). Настройки — ECS-ресурс `ColorGrading`, `RenderBackendConfig::color_grading` / `Renderer3D::set_color_grading`; CPU-эталон `ColorGrading::grade_pixel`, парсер `Lut3d::from_cube` (`crates/render/src/color_grading.rs`), GPU-гейт сверяет каждый тонмаппер с эталоном в пределах 1 LSB (2 LSB для AgX и LUT: точность `log2`/`pow` и трилинейной фильтрации f16 различается между Metal, Vulkan и lavapipe).
- **`scene.rs`** — загрузка сцены, **`mesh.rs`** (`Mesh`/`Vertex`), **`shaders/`** (ноль рукописного WGSL: checked-in `*_generated.wgsl` из llvm2gpu-крейтов + `helpers.rs`/`math.rs` как CPU-зеркала), **`transform.rs`**, **`composite.rs`**.

### A2. Физический движок (`crates/physics`)

#### Что есть в коде
- **Трейт `PhysicsEngine`** (Send+Sync): `step`, `add_body`/`remove_body`/`get_body(_mut)`, `raycast`, `shapecast` — точка подключения внешних движков (Rapier/Jolt за тем же трейтом).
- **`SequentialImpulseEngine`** (`sequential_impulse/`; фасад `engine.rs` — трейт-шов + реэкспорты; до 2026-09-19 — `BuiltinPhysicsEngine`):
  - **Broadphase**: `UniformGrid cell 8.0` — default (6.18× vs SAP; SAP — fallback), **incremental п1 ✅ готов** (`body_cells`/`prev_meta`, dirty-set + retained clean-clean + heuristic >50% → full rebuild, honest `BroadPhaseStats`), no-alloc scratch, broadphase 1×/кадр, per-body substeps — фильтр `swept AABB vs AABB` до SAT, large-body escape path.
  - **Узкая фаза**: sphere/sphere, sphere/box, box/box, sphere/capsule,
    capsule/capsule и **box↔capsule ✅** (через `distance::shape_distance`/`box_vs_capsule`, speculative `margin`, оба направления, оба narrowphase-пути `detect_collisions_into`/`*_fallback`); **compound/round/halfspace ✅ 2026-10-02 (P5)** — `Shape::Compound` (union детей: AABB-union, инерция аддитивно с параллельными осями, narrow — deepest child; compound-vs-compound без контакта, как mesh-vs-mesh); `Shape::Round` (distance = inner − radius, нормаль та же, speculative `margin` применяется к скруглённой поверхности); `Shape::HalfSpace` (static-only пол: AABB infinite/fat через large-body escape path, narrow — точка-плоскость аналитически, нормаль контакта — внешняя нормаль плоскости, а не hemisphere по центрам: позиция тела это точка на плоскости, и центр уже в твёрдом полупространстве иначе заталкивается глубже; тот же кадр у AVBD, в его соглашении B→A: `-N` когда плоскость — тело A, иначе center-delta заталкивает тело глубже в твёрдое; dynamic — явная ошибка `ShapeError::DynamicHalfSpace`); осознанно вне скоупа (follow-up): segment/triangle/polyline/voxels; **cylinder/cone/convex-hull ✅ 2026-09-11** — GJK (64 итерации, свидетели) + EPA (32, horizon через edge-counting) в `gjk.rs`, generic single-contact через `distance_contact` (surface-anchored, hemisphere-rule при пересечении свидетелей); свидетели чинятся alternating closest-point проекциями (`Shape::closest_point`, рестарт из центров при dist < 1мм, interior → nearest-face); hull-тела несут rolling/torsion дефолты 0.2/0.05 (иначе тетраэдр качается на вершинах вечно — замерено); **trimesh ✅ 2026-09-12** — `Shape::TriMesh` из сырого `vertices/indices` (`TriMesh::from_indexed`, без лоадеров): треугольники как предсобранные centroid-relative hull-примитивы под median-split AABB BVH (свой, без зависимостей), narrow = минимум GJK по overlapped листьям, raycast — BVH walk + slab prune, инерция точная (Mirtich, bbox-fallback), mesh-vs-mesh без контакта (concave-concave не определён); **heightfield ✅ 2026-09-11** — минимум по overlapped колонкам (solid box от global min + one-cell skirt на плоских), DDA-raycast; OBB SAT и контактные манифолды до 4 точек; narrow — rayon + **narrow cache п2 ✅** (первый substep, `(pos,rot,margin)` ±1e-4, fast-path >0.5 м/с bypass, `HashMap<(usize,usize),NarrowCacheEntry>`) + **SAT cache ✅ 2026-09-02, lock-free 2026-09-05** (`obb_sat_cached`/`box_manifold_cached`, общий `DashMap` для parallel+sequential без `try_lock`-потерь, переиспользуется только ось SAT + расширенный EPS ~1 мм/~0.26°, narrow −12…−18% на parallel-сценах без регресса).
  - **Солвер**: warm-start, friction/restitution, split velocity/position stages, block solver, constraint islands, coherent sleeping/wake и joints ball/revolute/**prismatic ✅/fixed ✅/distance ✅/wheel ✅/gear ✅/sixdof ✅ 2026-09-11** (все с лимитами/моторами где уместно, gear — координатное `coord_a+ratio·coord_b=const` с remap, sixdof — per-axis Locked/Limited/Free+drive); для single-point контактов доступны SIMD-wide и opt-in GPU пути.
  - **`step`** — 12 substeps (per-body фильтр), velocity интеграция → broadphase (1×/кадр) → narrowphase → velocity solve → linear/analytic angular CCD → position интеграция → NGS position solve. Бюджет 60 FPS (`16.67мс`) на `tiled 10k`: `~15.8мс` / 63 FPS (`solver_bench 17.07мс` / 58.6 FPS) vs старые `103/74/180мс`; `many_islands`/`hetero` — 61 FPS, `islands_grid` — 355 FPS.
  - **Raycast** — точные локальные sphere/OBB/capsule/**cylinder/cone/hull ✅/heightfield-DDA ✅ 2026-09-11**/**trimesh-BVH ✅ 2026-09-12** intersection'ы с surface normals. **`shapecast`** — conservative advancement по точным попарным дистанциям (`distance.rs`), есть тесты на попадание, точную дистанцию и тонкую стену без туннелирования. **Kinematic CCD ✅ 2026-09-11 (п.1):** контракт драйвера (телепорт = смена позы при нулевой скорости), `PrevPose` + swept-AABB union, implied motion выше travel-gate (половина min-dim) ставится в velocity-поля на шаг (save/restore), ниже — positional settle; signed SAT-separation для box-box (unsigned oracle слеп к пересечениям). **Angular CCD тесты ✅ 2026-09-11:** 3 интеграционных (`box_capsule_toi`: box/capsule/thin-wall) перебазированы со старого full-stop контракта на задокументированный unified impulse — клэмп (нетуннелирование) + energy-cap (`E_after ≤ E_before`, спин cheaper-оси не растёт); тангенциальный спин гасится фрикцией следующих сабстепов по дизайну.
  - `BodyType` dynamic/static/kinematic, `RigidBody` с ориентацией, угловой скоростью, collision layer/mask и trigger-флагом; trigger transitions доступны через `TriggerEvent`.
- Тесты лежат в `crates/physics/tests/` (`si_step`/`si_narrow`/`si_sleep`/`si_queries`, `gpu_batches`, `avbd_*`, `solver_*`), ядро — в `sequential_impulse/` (`contacts`/`islands`/`joints` verbatim из старого `engine/`), `collision/` (`broadphase`/`shape`/`gjk`/`distance`), `gpu/` (`si_batches`/`avbd`), `avbd/` (`assembly`/`rows`/`joints_ext`/`sleep`); изотропная SI-строка — `contact_math.rs` (единый источник CPU/GPU); editor-only и native showcase используют ECS↔physics sync systems, browser-side physics намеренно не запускается поверх server snapshot.
- **Multi-solver M3 ✅ 2026-09-16/17 (`RoutingKind::Islands`, `SplitMetrics`, тесты `solver_split`/`solver_lifecycle`)** — роутинг по островам (остров всегда в одном солвере), rebuild с mass-restore, гистерезис сна; hardening PR #12 одной строкой: inertia бокса ×4, signed overlap, angular frames (`diff.dot(*e)`), `row_live(c,f)`.
- **K1 планарная физика ✅ (`planar.rs`: `MotionPlane`, plane-лок через SixDof + якорь, 2D-шейпы; изначально SI-only — XPBD/Islands вне скоупа, anchored plane-lock на AVBD закрыт ниже) и swing-фикс SixDof** (позиционная стадия SI держит swing при двух Locked угловых осях). **AVBD 2026-12-21:** locked-угловые строки SixDof меряют тот же twist-независимый swing (один открытый axis; полный rotation vector только для weld), а манифолд расширяется по опорным точкам hull-вершин и ободов цилиндра — взрыв планарной сцены устранён. **AVBD 2026-12-23:** anchored plane-lock после penalty-итераций жёстко проецируется на многообразие (swing снят, свободный twist сохранён), поэтому остаточный наклон больше не превращается в off-normal spin; `known_limit_avbd_planar_drop_settle` проходит без `#[ignore]`.

### A3. Открытые вопросы для ревью
1. ~~Рендер: активен ли G-buffer/lighting-путь или только forward?~~ **Закрыто в Фазе 4** — render graph c `Technique` (forward/deferred/hybrid), гибрид == legacy пиксель-в-пиксель.
2. ~~Физика: какие связки (joints) нужны в первую очередь и нужен ли CCD для быстрых тел?~~ Закрыто G5/G6 и 2026-08-28: ball/revolute joints, linear CCD и analytic angular CCD реализованы; **Friction ✅ 2026-09-11 (ODE fdir1/mu/mu2 + MuJoCo slide/torsion/rolling):** `friction_dir` (локальный fdir1, приоритет тела A, вырождение → дефолтный базис) + `friction_transverse` (mu2; по умолчанию зеркалит `friction`); изотропные пары идут legacy circular-cone дословно (снапшот цел), анизотропные — joint elliptical projection (осознанное отклонение от ODE-пирамиды: эллипс — точное обобщение Кулона); `rolling_friction`/`torsion_friction` в метрах (torque cap = μ·λn, чистые пары без линейной части), оба пути (scalar + wide lanes) с предподсчитанными угловыми массами, нулевые коэффициенты — zero-cost skip; тесты: канал скольжения (3,0,0 на полу), остановка мяча роллингом (0.11 vs 5.71 контроль, 240 шагов), убийство спина торсией, wide↔scalar паритет на эллипсе, сходимость в чистое качение (slip=0, v=8·5/7). **Half-depth contact point ✅ 2026-09-11 (найден через friction-тесты):** `sphere_vs_obb` ставил точку как середину (центр шара, поверхность) — на глубине r/2; все рычаги трения/моменты были половинными, катящийся шар сходился в фантомное half-rolling v = ω·r/2 с живым проскальзыванием (измерено точно: v=1.923295 при ω=−7.69318, якоря кэша на глубине 0.25). Исправлено на конвенцию `sphere_vs_sphere` (поверхность + pen/2); теперь чистое качение сходится в slip=0 и v=8·5/7 — аналитика твёрдого шара. Тест с негативным контролем (на старом коде slip ровно −v). Снапшот цел (сфер в нём нет). Роллинг-тест перекалиброван на честную геометрию (240 шагов). **GPU bulk v2 ✅ 2026-09-11 (+ единый `contact_math` 2026-09-19):** `GpuSequentialImpulse::solve` (до 2026-09-19 — `WgpuContactSolver::solve`) — один энкодер вместо сабмита+блокирующего wait на итерацию (back-to-back compute passes, per-pass params через dynamic uniform offsets из params-таблицы; границы диспатчей те же → Jacobi-модель неизменна, шейдер не тронут, изотропный путь как на CPU). Убран главный балк-налог: было ~100+ CPU round-trip'ов на шаг (итерации × сабстепы), стал 1 upload + 1 submit + 1 wait на solve. Настоящий AVBD-порт (affine bodies, Hessian+LDL в шейдере) — отдельно: нужны matrix/scratch-хелперы в kernel DSL, их нет. Верификация честно: локальный `check --features gpu` убит OOM (чужой rustpython-билд съел 16ГБ), API сверен с сорцами wgpu 30.0.1 + ин-репо использованием; в CI покроют `solve_params`-тест, naga-валидация (шейдер тот же) и оба `gpu_solver_*` (гоняют новый solve). **Contact events ✅ 2026-09-11 (Box3D `b3ContactEvents` parity):** begin/end по касанию со slop 5мм (Box2D linearSlop parity; speculative near-miss молчит), hit по approach > 1м/с pre-solve каждый сабстеп с per-step dedupe (включая speculative с подтверждённым импульсом); frozen-пары держат состояние без churn'а; drain `drain_contact_events()` в детерминированном порядке; тесты: begin/hit/end/gap-silence/frozen-silence/run-determinism. Снапшот не дрогнул. **Prismatic ✅ 2026-09-11 (Box2D point-to-line):** 2 perp-линейных + 2 угловых равенства, лимит/мотор вдоль оси (та же one-sided + force-clamp дисциплина, что у revolute), reference_length с позы сборки, warm start через мировые компоненты (фрейм-независим); тесты: слайдер без провисания, лимит, мотор, реалignment. Снапшот не дрогнул. **Angular CCD rework ✅ 2026-09-10:** гейт-зеркало linear (`R·angle ≤ 0.5·min_dim` вместо плоских 15° — тонкие тела раньше, кубы реже), frictionless-отклик (`Δω = J·I⁻¹(r_c×n̂)`, тангенциальный спин выживает; плоские удары останавливаются как раньше) + energy-cap для жёстких рычагов (блендер 500 рад/с пойман тестом), uniform bound оставлен осознанно (доказан straddle-free); снапшот не дрогнул, tiled/hetero без регресса. **Unified CCD impulse ✅ 2026-09-10 (п.2):** angular-удары бьются одним контактным импульсом `J = −(1+e)·vn_c/denom` по скорости точки контакта (спин считается, угловая реституция есть, тангенциальное сохраняется, спин-часть через energy-cap); linear-путь не тронут. Тесты: точные числа связанного удара, inelastic, stiff-диссипация, движковый спин-баунс вверх. Найдено и зафиксировано взаимодействие: speculative margin считается только по центрам (спин не входит) — поэтому чистый спин-TOI всегда доходит до CCD, а внутри 5 см margin дискретка может превентивно съесть спин и разоружить гейт (тест держит зазор 10 см). **Sleep foundation ✅ 2026-09-10 (v1 мирового сна):** статика рождается спящей — все frozen-skip'ы narrowphase действуют с первого шага (settled tiled 10k: narrow ~9→~3мс, пары те же); `wake_island` no-op для не-динамики; active-manifold фильтр упрощён до чистых asleep-флагов (попутно починен призрак kinematic-vs-sleeper — кинематика всегда бодрая и будит спящих); penetration-wake 1 см против телепортов/спавнов с нулевой скоростью; early-out учитывает driven kinematic (иначе платформа-призрак при спящем мире); контракт драйвера как в Box2D: телепорт обязан нести скорость. Тесты: born-asleep, floor-stays-asleep, kinematic-plow, teleport-wake. Снапшот не дрогнул. **100k verdict ✅ 2026-09-10 (п.1):** settled-100k = 0.84мс/шаг (early-out; O(n)-проверки сна); active-100k (islands) ≈ 74мс: 2× `broadphase.update` ~62мс + island/sleep ~6мс + narrow/solver ~4мс (по активности); cold-transient 100k ~1.9с разово (solver cold-resolution). Полная атрибуция — новые поля `StepTiming::{island_ms, trigger_ms}`; trigger-detect загейчен при отсутствии триггеров (−11мс). Вывод: chunk-skip бэкендов ОТКЛОНЁН с данными — спящие миры уже early-out'ят за 0.84мс, бодрствующим скипать нечего; остаточный рычаг под 60fps на 100k-active — параллельный broadphase (не взят). **Pair bucketing ✅ 2026-09-10:** per-substep фильтр пар превращён из 12 перепроверок в один стабильный counting-sort по req за шаг (бакет s = суффикс class>s, побитово тот же вход narrowphase); settled tiled 10k: narrow ~9→0.7мс, hetero-пары те же (5642), homogeneous-сцены не затронуты (гейт), снапшот не дрогнул. **Kinematic CCD отложен с доказательством:** тонкая спящая жертва (4 см) против стены 10 м/с едет на плуге 7.5 м без туннелирования — speculative margin покрывает travel всегда, отдельный свип драйверов дал бы только качество отклика (тест `fast_kinematic_plow_carries_thin_sleeper`). **2026-09-01 — box↔capsule как честный контакт (G1-остаток закрыт) и fully analytic swept-volume TOI ✅** (`distance::shape_distance` + `box_vs_capsule` в обоих narrowphase-путях, `cast_shape` conservative advancement по точной distance, `shape_max_radius` gap/(|disp|+r·angle) + binary 10); **2026-09-02 — SAT cache ✅, 2026-09-05 — lock-free `DashMap` shared parallel+sequential + расширенный EPS; joint limits/motors ✅ 2026-09-05** (`RevoluteLimit`/`RevoluteMotor`, one-sided velocity limit + torque-clamped motor).
3. ~~`shapecast` — пустая заглушка~~ **Закрыто (G6)** — честный shapecast через conservative advancement (`distance.rs`), покрыт тестами.
4. ~~Движок рендера не связан с ECS-сценой в браузере~~ **Частично закрыто** — WASM-viewport рендерит живую сцену из `/api/scene`; физика со сценой браузера по-прежнему не связана (см. План B в PLAN.md).
5. **Broadphase scaling** — закрыто на 2026-09-01: `UniformGrid cell 8.0` — production default (6.18× vs SAP, no-alloc, 1×/кадр, per-body substeps фильтр), `tiled 10k ~15.8мс` — бюджет 60 FPS достигнут. SAP — fallback. **п1 incremental ✅ 2026-09-01** (`body_cells`/`prev_meta`, dirty-set + retained, heuristic >50% → full rebuild). Следующий кандидат — persistent `DynamicAabbTree` с moved/active-body queries; adaptive cell size — опционально. **п2 narrow cache ✅ + SAT cache ✅ 2026-09-02, lock-free ✅ 2026-09-05** (общий `DashMap`, axis-only reuse + расширенный EPS; замер `perf_probe`: narrow many_islands 1.98→1.62 мс, hetero 1.87→1.63 мс, islands_grid 0.77→0.68 мс; tiled 10k steady-state ~14–15 мс/кадр). Разбор: [`docs/quality/broadphase-reference-2026-08-29.md`](docs/quality/broadphase-reference-2026-08-29.md). **Adaptive broadphase ✅ 2026-09-09:** `BroadPhaseKind::Auto` — analytic SAP↔Grid↔Tree routing с гистерезисом (≤512 тел → sweep, sparse → tree, ≥1500 плотные → grid cell 8.0, middle band → grid только при coarse-телах >64; 3 голоса + cooldown 60), победитель виден через `auto_active_broadphase()`; probe: tiled 10k → grid, sparse 10k → tree (10.4мс). **Adaptive cell ✅ 2026-09-09:** липкая 8.0 (единственная settled-валидированная) + уход по сильному плотностному сигналу (`raw<3` → 2.0 для плотных 3D-упаковок, `raw>12` → 16.0 для sparse; coarse-тела исключены из оценки), переоценка ≤1/60 апдейтов или при росте >25%. **Tree pair buffering ✅ 2026-09-09:** персистентный буфер пар + точный dirty (swept/meta), full-rebuild при смене числа тел; settled tiled 10k: tree 20.2→~12мс (бьёт grid-8 16.1мс). **Tree correctness ✅ 2026-09-09:** найден и закрыт пропуск пар быстрыми телами (fat строился от base, а фильтр — от swept; негативный контроль: 2 теста валятся на старом коде) — теперь fat от swept + реинсерт телепортированной статики и смена static/dynamic + scratch-буфер запросов; пары == grid на матрице 5×10k. **Tree rotations ✅ 2026-09-09:** AVL-сингл-ротации на подъёме + `height` в `refit_node` (глубина 87→≤24 на 2k); матрица 10k теперь бьёт grid на tiled/giant/islands и вровень на sparse/hetero; 100k tiled: tree 759 мс vs grid-8 604 мс (паритет, ~10x лучше исторических 8 с). Явный `DynamicAabbTree` остаётся opt-in для dense-миров; Auto ведёт туда sparse-миры. **Step budget ✅ 2026-09-09:** `StepBudget` (default 200k pair×substeps, floor 4) — детерминированный shed сабстепов, никогда пар и никогда по wall-clock; калибровка держится в стороне от всех ≤10k сцен (tiled cold 170k), бьёт только на 100k-масштабе; shed виден через `last_substep_shed()` (seam-маркер) и в `probe_100k`; пары при shed побайтово те же (тест). Честный предел: покоящийся cold-start гигант режется только слипом/кэшами, бюджет bound'ит скоростной множитель. **Scheduler narrowphase ✅ 2026-09-09:** spike доказал паритет (`narrow_pair` выделен как shared kernel): flat rayon 7.8мс vs `run_levels`/32 шарда 6.1мс на 3k пар (расхождение было гранулярностью, не оверхедом). Порт: `detect_collisions_into` идёт через `run_levels` (K≈4×потоков, пул `NarrowShardPool`, порядок склейки = детерминизм); settled tiled 10k: **16.1→9.8мс (−38%, criterion p<0.05, A/B тоггл)**; cold без изменений (80мс). Всплеск 300мс по дороге — термалка под чужим билдом (load 10.6), не код. **Scheduler islands ✅ 2026-09-09:** velocity+position диспатчи идут через общий `dispatch_islands` helper (один scheduler-уровень, нода на остров, uncontended Mutex-refs, порядок фиксирован = детерминизм); A/B тоггл: 120 vs 124мс (паритет — распределение то же, выигрыш архитектурный: в физике больше нет прямого rayon, весь параллелизм через `run_levels`). **Determinism (Box3D-level) ✅ 2026-09-09:** (1) детерминированные хэшеры везде на sim-путях (`rustc-hash` Fx, также `DashMap` с `FxBuildHasher`; fma-интринсиков нет — аудит); (2) thread-тест побитово 1-vs-32 + новый run-to-run тест; (3) canonical snapshot `tests/data/determinism_snapshot.hex` (ARM), CI на x86_64 ловит contraction/codegen-дрейф; детерминированный режим = wide off (±1ulp). Rollback-детерминизма нет — как у Box3D (кэши), зафиксировано честно. **Gyroscope ✅ 2026-09-10:** `IntegrateVelocities` после торка решает Ньютон-Рафсон `I·(w2−w1) + h·(w2×I·w2) = 0` в body-frame (идея Box3D `b3IntegrateVelocitiesTask`, реализация своя diagonal-only: 3 фикс. итерации через `solve_small`, точные skip-гейты для изотропных тел и покоя). Тесты: флип Джанибекова (min_dot −1.0, dL 5.5%, dE 10.8% за 300 шагов), стабильность старшей оси, побитовая нетронутость куба; canonical snapshot не дрогнул (там все тела изотропные), tiled/hetero 10k без регресса.
6. **Multi-solver M3 + hardening — закрыты 2026-09-16/17.** M3 Islands routing (`cff2a11`, `RoutingKind::Islands` + `SplitMetrics`, тесты `solver_split`/`solver_lifecycle`); hardening PR #12 (inertia ×4, signed overlap, angular frames, `row_live(c,f)`), CI — 5 шардов (`28e7301`). Остаток: активный 100k real-time (settled ~2–3 мс закрыт `74b6424`), GPU AVBD rung 3 (residual, поза, contact rows и Ball/Fixed/Revolute/Prismatic/Distance/Rope/Spring/Wheel/SixDof/Gear/Motor joint rows (лимиты включительно; ряд, dual и фаза Gear обновляются на устройстве: `cs_main_scene_gear_phase` в той же submission, readback применяет фазу в `gear_mem`; при CPU-фолбэке фаза считается на CPU) и оба dual-update из device scene на устройстве; device-resident loop всего `ITERS`-шага ✅ #296 — все colours, duals и итерации в одной submission с одним pose readback за шаг, opt-in (2026-12-21: #350 M0 — деформируемые частицы в едином vertex roster, `dof_kind` в system-записи, 8-word count uniform, 3×3-блок и sphere-контакты на том же ядре, CPU colour-ordered референс; M1 — element-регион (32-word записи + per-particle CSR), distance/edge-элементы на top-left 3×3 из общей математики `ornis_gpu_avbd`, пины и зарезервированные element-дуалы (M1 primal-only: `pen` = stiffness, `lam` = 0; дуалы элементов — решение #348), 180-шаговый chain-паритет с CPU при 0 fallback'ов; ткань (M2: StVK-мембрана и двугранный изгиб на устройстве, 32×32 cloth parity), объёмы (M3: Neo-Hookean тетрэдры из общей математики `ornis_gpu_avbd`, tet-cantilever parity, 10k device-шагов без NaN; Hessian-блок тетра исправлен на истинную симметричную форму вместо транспонированного блока #534 — это меняет авторитетный CPU-путь, FD-гейты на CPU и GPU), self-collision/coupling (M4 ✅: weighted vertex–triangle/edge–edge soft rows, particle–rigid contacts, friction and warm start, per-colour index-list compaction, mixed pole parity gate; rigid-конец на стороне B взвешенного контакта — ✅ #629, без отказа `WeightedRigid` и CPU-фолбэка), массово-пропорциональное демпфирование деформируемых на GPU ✅ #628 (`pad[1]` записи частицы, `0` fallback'ов), non-penetration — M5; GPU по-прежнему default off). PR D #434 до loop'а: M1 **21.3–23.1 ms** против CPU **0.42–0.64 ms** (**34–51× slower**), fallback **0/605** (Linux/lavapipe **4.475 ms** против **0.958 ms**, **4.67× slower**); после loop'а на M1 **5.5 ms** медиана (парный A/B 21.8 → 5.5 ms, ~4×), parity-дрейф тот же, fallback **0/605**, но всё ещё ~7× медленнее CPU — ускорения над CPU нет, default off), Custom per-entity. Вне скоупа v1: cross-solver joints, разные частоты, O(n²) cross-AABB.

## Лицензия / License

ornis is free, open source and permissively licensed!
Except where noted (below and/or in individual files), all code in this repository is dual-licensed under either:

* MIT License ([LICENSE-MIT](LICENSE-MIT) or [http://opensource.org/licenses/MIT](http://opensource.org/licenses/MIT))
* Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or [http://www.apache.org/licenses/LICENSE-2.0](http://www.apache.org/licenses/LICENSE-2.0))

at your option.
This dual-licensing approach is the de-facto standard in the Rust ecosystem.

Vendored code under [`third_party`](third_party) keeps its own upstream license terms.

Note for Windows: each crate's `LICENSE-MIT`/`LICENSE-APACHE` is a symlink to the root files.
Clone with `git clone -c core.symlinks=true` (requires Developer Mode or admin rights), and publish crates from Linux/macOS.

### Your contributions

Unless you explicitly state otherwise,
any contribution intentionally submitted for inclusion in the work by you,
as defined in the Apache-2.0 license,
shall be dual licensed as above,
without any additional terms or conditions.
