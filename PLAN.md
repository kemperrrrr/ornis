# PLAN — план реализации Ornis

Рабочий документ, синхронизированный с кодом (не переписан из старых
планов). Датированные блоки сохраняют хронологию; текущие статусы берутся
из позднейших пометок и сверенного [`README.md`](README.md). Документ
дополняет [`IDEAS.md`](IDEAS.md) (архитектурные идеи).

Легенда: ✅ сделано и верифицировано · 🟡 частично · ❌ не начато ·
❄️ заморожено/удалено

## ✅ Сделано

### Ядро и рендер (фазы 0–5 старого плана)

- **Фазы 0–1, ядро ECS**: Sparse Sets (`ComponentStore`), Entity с
  генерационными индексами, bitset-пересечения, страничный sparse,
  ZST-диспетчеризация лент (`b39db39`, `b8e0a54`).
- **Процедурные макросы**: `derive(PipelineConfig)` (статический профайлер,
  `afc5fab`), `derive(Pack)` (SoA-пакинг, `14bca2e`), `kernel`,
  `for_each_entity`, `#[smart_system]` (v2: доступ из типов параметров,
  попольный доступ — #112). Макрос автопараллелизации циклов по лейнам
  удалён (#246).
- **Ядро — прочее**: lock-free SmartStore (`26bde36`), hot/cold split,
  тесты детерминизма Strong Confluence (`8ac94ca`), физика
  (Sweep-and-Prune, импульсный солвер, raycast за трейтом `PhysicsEngine`).
- **База аудио**: `AudioSource`/`AudioListener`, декодер symphonia,
  бэкенды cpal и Web Audio (`b2ed884`, `75b16ae`).
- **RenderBackend + Renderer3D**: forward-рендер, WGSL PBR
  (GGX/Smith/Fresnel/ACES), OpenPBR-материал (20 vec4, `05a823e`,
  `3c6bf0f`), трейт `RenderBackend` с фабрикой; MaterialX-парсер
  `.mtlx` → `OpenPBRMaterial`.

### Браузерный поворот (июль 2026)

- **WASM/WebGPU рендер `scene.ron` в браузере** — viewport scaffold +
  загрузчик (`e4723cf`, 24.07), рендер через `Renderer3D` (`d3e1350`,
  24.07); pixel-identical нативному эталону (проверено
  headless-скриншотами).
- **Редактор как статика `editor/` + REST**: HTTP-сервер на 3420
  (`GET /`, `GET /api/status`, `GET /api/events`, `POST /api/command`,
  раздача фронтенда); `cargo xtask editor` (`6585c5b`, 26.07).
- **Удаление нативного UI** (`29e3547`, 01.08): `crates/ui*`,
  `src/bin_blitz.rs`, форки `forks/` (blitz, boa_engine, icu_normalizer).
  IPC-типы `UiCommand`/`GameEvent` сохранены в `crates/editor-backend/src/ipc.rs`.

### Качество (август 2026)

- Baseline-аудит и конфиги: `deny.toml`, `rustfmt.toml`,
  `[workspace.lints]` (`7b529da`); снимки в `docs/quality/`.
- Полная чистка warnings: 349 clippy + 128 rustc + 4 high-уязвимости
  (quick-xml) → **0/0/0** (серия коммитов 01.08, от `6fb9d0c` до
  `a69c4c5`).
- **`cargo xtask quality`** — единый гейт уровня 1/2: fmt, clippy
  `-D warnings`, test, audit, deny, outdated; `--full` добавляет
  llvm-cov и bench compile-check (`03450b6`).
- **proptest** — 15 свойств ядра; нашёл 2 реальных бага
  generation-семантики в `ComponentStore` (insert/remove), оба
  исправлены (`791b6d9`). Тесты: 162/162.
- **Фаззинг парсеров** (scene.ron, .mtlx) — cargo-fuzz scaffolding,
  оба таргета по 100 прогонов без крашей; **cargo-mutants**
  инфраструктура (777 мутантов в core, `dc75cd5`).
- **CI** `.github/workflows/quality.yml`: quality / wasm-check /
  supply-chain (`cfa482d`).
- Консолидация документации: README + PLAN + IDEAS, архив удалён
  (этот коммит). Покрытие строк: 45.77% — историческая базовая точка;
  актуальное значение — 83.32% (см. `docs/quality/coverage-2026-08-25.md`).

## 🟡 Частично — что достроить

- **Логический `World` + frame host (foundation)**: `ornis_core::World`
  объединяет `Resources` и авторитетный `SmartStore`, а `ornis_core::Engine`
  добавляет `Time`/`FixedTime`, два rate-плана и `run_frame` поверх
  `Schedule`. Editor-only facade уже использует этот host и physics
  sync/step/sync-out; native и WASM render используют общий
  `GameWorld` (`crates/app`)/`RenderExtract`/`RenderFrame3D` contract
  (до 2026-09-19 — library-level `RenderWorld` + `FramePlan`). Backend-neutral
  `InputState` уже публикуется Engine и native winit/WASM orbit adapters его
  заполняют; native showcase и editor-only physics подключены к общему
  bounded 60 Hz fixed host, browser gameplay consumers и полный cross-domain
  runtime пока не завершены.
- **Remote Editor**: REST, обработчик команд в `editor-only`, `GET /api/scene`,
  подключение `editor.js` к `/api/scene`/`/api/status`, generic
  `set_component`, а также save/load сцены — ✅. Рендер получает живые
  snapshot'ы через polling; WASM отбрасывает устаревшие версии до применения,
  API возвращает explicit `request_id`/`accepted` ACK, а engine emits
  correlated `CommandCompleted` events; snapshots получают transport
  `sequence`; `/api/events?after=<sequence>` даёт bounded replay и `EventGap`.
  WebSocket upgrade на `/api/events` реализован для server-push; editor UI
  предпочитает его и сохраняет cursor polling как fallback.
  Editor-only `EditorSession` (`crates/app/src/session.rs`, на `GameWorld`;
  до 2026-09-19 — `EditorWorld`) использует `ornis_core::World`,
  а браузер восстанавливает snapshot в browser-инстансе того же `GameWorld` после
  serialization boundary — общей памяти между ними нет.
- **Command-Based Sync**: CPU-очередь + residency tracker и базовое
  GPU-исполнение (compute dispatch + flush, есть тест) — есть;
  автоматической data residency «копировать только при необходимости»
  (SmartBuffer) — нет.
- **Линтер параллелизуемости**: удалён вместе с макросом автопараллелизации
  циклов по лейнам (#246). Расширяемого набора правил нет; системы —
  `#[smart_system]`.
- **WASM**: viewport получает актуальные scene snapshot'ы из `/api/scene`
  через polling (~1/с), без fallback на `scene.ron` (единый `Engine/World/Schedule` — `InputState::apply_snapshot` + `POST /api/input`/WS), имеет orbit-камеру; каждый
  snapshot восстанавливается в browser-инстанс общего `GameWorld`
  (до 2026-09-19 — library-level `RenderWorld`), проходит `Engine::run_frame`/`RenderExtract` и записывается
  через `RenderFrame3D`/`SystemSet` (до 2026-09-07 — `FramePlan`). Браузер отправляет WASD/стрелки и
  pointer/wheel-снапшоты идут по WebSocket `/api/events` (`InputSocket`,
  тот же сокет, что серверный event-push), с fallback на `POST /api/input`
  (throttled ~15 Hz + flush релиза, `InputPoster`); сервер применяет их
  в authoritative `InputState` и двигает gameplay (`player_input` →
  `physics_push`, тест `browser_wasd_input_drives_player_through_gameplay`).
- **Component Packing**: `#[derive(Pack)]` генерирует wrapper-ленты и
  `Pack::for_each_packed`; wrapper-ленты совместимы с `for_each_entity!`,
  интеграция покрыта `crates/core/tests/pack_integration.rs` — ✅.
- **GPU-физика (G7)**: single-point контакты решаются на GPU волнами
  контактов (в волне тела попарно дизъюнктны, гонок между workgroup'ами
  нет), после чего проходят общий CPU NGS position solve; тест
  `gpu_solver_tracks_cpu_engine` подтверждает согласованное состояние с
  CPU-путём в заданном допуске на Metal и lavapipe. GPU-путь осознанно не
  bit-identical CPU-пути (иной порядок итераций и float), но детерминирован
  между прогонами; для реиграемых сцен нужен CPU-only путь. Остатки G7:
  angular sweep в CCD, per-iteration interleaving joints/contacts и полная
  масштабируемость broadphase.
- **Temporal coherency sort (IDEAS §22, бэклог, не начато)**: переупорядочивание
  dense-массивов под горячие кластеры (игрок + окрестность) поверх нынешнего
  `defrag` (тот лишь восстанавливает id-порядок). Обязательно stable +
  детерминированный tiebreak по id, иначе конфликт со Strong Confluence.
  Гейт: ±процент на фокусных сценах + confluence 1-vs-32 зелёный.
- **Аудио DSP + стриминг (IDEAS §26, бэклог, не начато)**: цепочка DSP
  (reverb/EQ/compression) чистыми функциями + стриминг длинной музыки через
  кольцевой буфер; GPU-аудио (свёртка/FFT) — только после, если вообще.
  База (`AudioSource`/`AudioListener`, cpal/Web Audio, symphonia) есть.
- **Анимация (фаза E, фоллоу-апы; проверено по коду 2026-10-19 на `55f1b0a`)**
  — модель готова и покрыта тестами, прод-доступность нет:
  1. **Прод-доступность фазы E.** У `Animator::play_crossfade`, `SkelLayer`,
     `JointMask` и `AnimFade` нет ни одного нетестового вызывателя — только
     регистрация лейнов (`crates/app/src/anim_wiring.rs:395-400`). Поэтому
     `qual:api` на `Animator::play_crossfade` стоит до первого прод-вызывателя.
     **Шаги 1–2 сделаны (2026-10-21, #179):** `play_crossfade` и `AnimFade`
     получили прод-вызов (`GameWorld::play_animation` → фасад
     `anim_wiring::play_crossfade`), `qual:api` с `Animator::play_crossfade`
     снят; `SkelLayer`/`JointMask` прод-вызывателя пока не имеют (ждут шага 3).
     **Шаг 3 (2026-10-22, #180):** стек `SkelLayerStack` сделан (п. 3),
     `set_skel_layers` ставит весь стек через типизированный вход фасада;
     прод-вызыватель у слоёв по-прежнему не появился — `set_skel_layers`
     остаётся хост-API с `qual:api`.
  2. **Общий `Animator`-фасад для объектов.** `Animator`
     (`crates/animation/src/animator.rs:105-223`) работает только со скелетным
     плейлистом (`play`/`play_crossfade`/`pause`/`stop`/`set_looping`); у
     объектов есть лишь `set_playing`/`rewind_player`
     (`crates/app/src/anim_wiring.rs:325,343`). Нужен `play_crossfade` для
     `AnimPlayer` и типизированный вход для `SkelLayer`/`AnimFade` (сегодня —
     прямая вставка в лейн). Решение (2026-10-19): фасад в `anim_wiring`,
     не расширение `Animator` — порядок работ в п. 10.
     **Сделано (2026-10-21, #179):** фасад `anim_wiring::play_crossfade`
     (обе топологии; имена объектных клипов — по `Name` плейлиста),
     `fade_to_clip` (типизированный `AnimFade`), `set_skel_layers`
     (типизированный вход слоёв; с шага 3 — стек `SkelLayerStack`); `GameWorld::play_animation(entity, name,
     duration)` — прод-точка входа (первый нетестовый вызыватель
     `AnimatorMut::play_crossfade`; у самой цепочки внутридеревных
     вызывателей пока нет), резюме/пауза/стоп — `resume_animation`/
     `pause_animation`/`stop_animation`.
  3. **Стек слоёв. ✅ Сделано (2026-10-22, #180).** `SkelLayerStack` — стек
     `SkelLayer` на корень: смешивается снизу вверх, upper-body поверх
     locomotion и любые комбинации из нескольких слоёв; `set_skel_layers`
     ставит весь стек сразу (замена, не добавление), вход типизированный
     через фасад (`anim_wiring`).
  4. **Кампания «события/IK/ретаргет/root motion» — в работе (#180
     слоями, модель — `docs/animation-design.md` §8).** Бленд-дерево и
     state machine уже сделаны (п. 7); порядок срезов: события по ключам →
     IK → ретаргет → root motion (гейт B закрыт: дельта на хоста).
     Ретаргет играет и деревья; root motion собирает кроссфейд, листья
     дерева и слои и резолвит корень через `RetargetMap`
     (`docs/animation-design.md` §8.3–§8.4). Motion matching, дистанция
     и warp — §8.5. Язык эффекторов (`Effector::TwoBone` | `LookAt`) —
     §8.6; full-body IK и control rig в этот слой не входят. Морфы —
     #153, остаются отложенными.
  5. **Перф-бэклог горячего пути. ✅ Сделано (2026-10-21).** `tick_fades` —
     `frozen.contains` на каждую запись, O(fades × physics bodies) на кадр
     (`crates/animation/src/lib.rs:1891`); скелетный путь даёт ~5–7 пер-кадровых
     `Vec`, объектный — 2 `Vec` на сущность (`track_of`, `side_pose`,
     `crates/animation/src/lib.rs:672-684`). Нужны битовая маска/`HashSet` для
     frozen и переиспользование буферов.
     Битовая маска `FrozenBits` (O(1) skip-тест) вместо линейного `contains`
     (снимок переиспользуется через `FrozenBits::rebuild`, как и `finished` в
     `tick_fades`); пер-кадровые буферы путей переиспользуются через
     `AnimScratch` (`BlendedPose::refill`/`mix_towards`, `sample_joints` с
     scratch, `compose_model_matrices` в caller-буфер, `model_via_chain` без
     аллокаций). Замеры до/после — кадровый бенч
     `crates/animation/tests/hot_path_bench.rs` (`#[ignore]`, сценарии
     empty/small/skel_heavy/tree_heavy/machine_heavy/object_heavy/full_mix) и A/B-скрипт
     `tests/hot_path_ab.sh` (merge-base↔head, раздельные target-каталоги);
     замеры base↔head и отсутствие регресса на empty/small — в PR #180.
     Эквивалентность старого и нового ядер — обычные тесты без таймингов.
     Перф-аудит ядра анимации (2026-10-28, статическая проверка горячего
     пути + границы сложности) —
     `docs/quality/anim-core-perf-audit-2026-10-28.md`.
  6. **Ragdoll — в работе (PR #180, коммиты слоями). Срез 1 ✅ (модель +
     привязка), срез 2 ✅ (физика → анимация), срез 3 ✅ (анимация →
     физика: фикс-тик ABA, приводы `w < 1`, переходы весов, точечный
     вес), срез 4 ✅ (контракт: полный набор типизированных отказов
     фасада — каждый пишет ничего, детерминизм-тесты фикс-тика
     (повтор кадра = повтор позы), доки синхронизированы), срез 5 ✅
     (контакты: архитектура §10.4 — связка ABA с SI-миром, explicit
     coupling; контракт §8.5, канал `FeatherstoneEngine::apply_impulse`,
     readback `drain_contact_impulses`, прокси-связка
     `ragdoll_proxy_sync` → `ragdoll_sync`, интеграционные тесты —
     приземление на тело мира и бит-детерминизм).**
     Дизайн: `docs/ragdoll-design.md` (модель `RagdollDesc`/`RagdollBone`/
     `RagdollMode` в `ornis-animation`, шов `ragdoll_wiring` в `ornis-app`:
     ABA-цепь `FeatherstoneEngine` на корень, world→local чтение позы
     (`sample_local`) и бленд «физика → анимация» в `finish_pose` по
     `RagdollBlend` (режим `Physical`/`Blend` c маской `JointMask`,
     битый кадр пропускается со счётчиком `skipped_frames`); контакты —
     отдельным срезом, §9).
     Слои поставки — там же, §8. База в
     физике уже есть: `crates/physics/src/articulated.rs` — Featherstone ABA
     (R6, reduced coordinates; `FeatherstoneEngine`, `BaseJoint`,
     `set_joint_motor`/`set_joint_damping`/`set_joint_friction`) и
     maximal-coordinate constraints `crates/physics/src/joint.rs` (G5) для
     сцен с контактами. Нет шва «физика ↔ скелет»: физика не знает
     `Skeleton`/`JointPose`, анимация про физику — только пропуск
     `RigidBody`-сущностей в `anim_sample`. Ragdoll = скин + суставы физики +
     blending «физика ↔ анимация» по образцу `SkinningMode::Cpu/Gpu`.
     Срез 6 ✅ (р-35): G5-путь — ragdoll на maximal-coordinate цепях
     `joint.rs` (`set_ragdoll_g5`, `RagdollChain::G5`, `hinge_joint` →
     `JointKind::Revolute`, `PhysicsRuntime::add_joint_between`, общий
     шов `sample_local_into`); контакты/верёвки — на G5, skinned-pose —
     на ABA (ragdoll-design §11).
  7. **Animation tree (бленд-дерево / граф переходов) — в работе (PR #180,
     коммиты слоями).** Модель: `docs/animation-design.md` §7. Граф нод
     (`TreeNodeDef`: `Clip`/`Blend1d`/`Blend2d`/`Machine`/`Switch`, порядок нод =
     порядок вычисления, последняя нода — корень), горячее состояние на
     корне (`SkelTreePlayer`: параметры + курсоры листьев + курсоры машин),
     детерминированные веса blend1d (не более двух соседей) и blend2d
     (билинейные веса углов ячейки решётки), N-way фолд поз
     (`BlendedPose::fold_pose`, случай двух входов = `mix_towards`) и state
     machine (`TreeTransition` по условиям на параметрах, кроссфейд
     состояний — `SkelFade`-семантика, летящий фейд не прерывается);
     поверх корневой позы — обычный стек `SkelLayerStack`. Управление —
     типизированный фасад `set_skel_tree`/`set_tree_param`; нарушение
     контракта дерева = bad skin (корень не публикуется). Метки/синхронизация ✅
     (фаза клипа по меткам при переходах машин, `set_clip_sync_marks` —
     `docs/animation-design.md` §7.5). blend2d ✅ (`TreeChild2d` +
     `Blend2d` на полной решётке row-major, §7.1/7.2).
     Switch ✅ (`TreeNodeDef::Switch` + `SwitchCursor` — селектор
     по целочисленному параметру с кроссфейдом переходов, метки на
     переходах, играет и на ретаргете — §7.7).
  8. **Motion matching — первый срез ✅ (§8.5) + инерциализация ✅
     (р-33).** `match_motion`: детерминированный выбор кадра по квадрату
     ошибки модельных позиций feature-суставов и скорости корня (root
     motion за окно `step`). База — список `MotionSample`, который задаёт
     хост. Переход на выбранный кадр — `SkelInertia` (инерциализация):
     снапшот уходящего курсора замораживается в посуставных смещениях и
     гаснет за `duration`, компонент уходит из лейна сам; слои поверх
     живьём, дерево-корни игнорируют.
  9. **Distance matching / motion warping — первый срез ✅ (§8.5).**
     `time_at_distance` — фаза по пройденной дистанции корневого трека
     (ломаная ключей). `warp_weight` — сила two-bone IK внутри окна
     контакта (`start`/`contact`/`end`); деформация позы — существующий
     солвер §8.2, не второй. Второй срез ✅ (р-34): варп траектории
     корня — `warp_root_delta` доворачивает дельту корня к цели окна за
     `start..contact` (доли `goal_gap` суммируются к контакту точно,
     смещение сохраняется) — «шаг на платформу», приземление. Точечный
     варп конечности — п.33.
  10. **Шаги разблокировки гейта (порядок; решение 2026-10-19).**
     - **Шаг 1 — фасад в `crates/app/src/anim_wiring.rs`** ✅ (2026-10-21,
       #179), рядом с
       `set_playing`/`rewind_player` (`:325,343`): `play_crossfade(store,
       entity, name, duration)` плюс типизированный вход для `SkelLayer`/`AnimFade`.
       Скелетная ветка делегирует в `AnimatorMut::play_crossfade` через
       `try_animator` (одна реализация фейда), объектная пишет `AnimFade`
       (и `AnimPlayer`) прямо на сущности. Топологии разные: каталог на корне
       с `targets: Vec<Entity>` (`crates/animation/src/animator.rs:26-30`)
       против плеера на самой анимируемой сущности, — поэтому один тип не
       объединяем, а ставим драйвер поверх каталога, как Godot `AnimationTree`
       над `AnimationPlayer` (общий базовый `AnimationMixer`) или Bevy
       `AnimationTransitions` отдельным компонентом от `AnimationPlayer`.
     - **Шаг 2 — первый прод-вызывающий:** ✅ (2026-10-21, #179)
       `GameWorld::play_animation`
       (`crates/app/src/game_world.rs:131`) сейчас зовёт только `set_playing`
       (без имени и без фейда); после шага 1 он же снимает `qual:api`
       с `Animator::play_crossfade` (`crates/animation/src/animator.rs:119`).
       Точка входа `EntityMut::animator()` уже есть
       (`crates/app/src/game_world.rs:831`).
     - **Шаг 3 — стек слоёв** (п. 3) тем же типизированным входом фасада.
       ✅ Сделано (2026-10-22, #180): `SkelLayerStack` (`crates/animation/src/blend.rs`)
       — стек `SkelLayer` на корень, снизу вверх, `set_skel_layers` заменяет
       стек целиком. Слои остаются только скелетными: `SkelLayer` —
       единственный тип слоя, объектного в модели нет.
  11. **Язык эффекторов (look-at) — первый срез ✅ (§8.6).**
      `IkStack.effectors: Vec<Effector>` — `TwoBone` и `LookAt` в одном
      порядке применения. `LookAt` доворачивает локальную ось сустава на
      цель (`solve_look_at`, запись в кадре родителя). Фасад
      `set_skel_ik` отклоняет битый эффектор до любой записи. Full-body
      IK (CCD/FABRIK) и control rig в тот срез не входили: control rig
      закрыт слайсом §8.7, хвост CCD — слайсом §8.6 (`Effector::Ccd`).
      FABRIK не нужен: CCD закрывает хвостовые цепи.

## Дорожная карта (по приоритетам)

### a. Протокол движок ↔ редактор

✅ Реализованы обработчик команд в `editor-only`, `GET /api/scene`,
подключение `editor.js` к REST, generic `set_component`, сохранение/загрузка
сцены, explicit command ACK (`request_id`/`accepted`), коррелированные
`CommandCompleted` events и transport sequence для snapshots. `/api/events`
поддерживает bounded replay по cursor и сообщает об eviction через `EventGap`;
WebSocket server-push реализован; connection handles отслеживаются, idle
соединения получают heartbeat ping, shutdown отправляет normal close. Polling
остаётся fallback для старых proxy/server окружений, чтение client close frames
пока не завершено.

### b. Живой ECS в браузере

✅ WASM-canvas рендерит актуальные snapshot'ы editor-only ECS через
`/api/scene`, без fallback на `scene.ron` (единый runtime), имеет orbit-камеру. После границы
serialization snapshot восстанавливается в browser-инстанс `GameWorld`
(до 2026-09-19 — `ornis_render::RenderWorld`),
где `Engine` запускает общий `RenderExtract`, публикует `InputState`, а
`RenderFrame3D` исполняет `SystemSet`-реестр. Orbit pointer/wheel input уже проходит
через этот ресурс и scheduled `OrbitCamera` consumer. Общий `Engine` уже
предоставляет `FixedTime` и
bounded fixed schedule; WebSocket server-push уже добавлен. Остаются
browser/gameplay consumers и полный cross-domain runtime; серверный
`GameWorld` (authoritative) и browser-side copy намеренно не делят память.

### c. Фаза 6 — Мутации мира (бывший «Скриптинг»; унифицирована 2026-09-22)

> Хронология 2026-09-05…09-07 ниже — исторический снимок: плагинный
> шов `ScriptEngine` + три адаптера (Rhai/Rune/Python, правило трёх) +
> `ScriptHost`/`script_tick`/`ScriptPlugin` + команды
> `script_load/call/hot_reload/unload/list`. Проверка 2026-09-22
> показала, что применение исходов скриптов и команд редактора —
> один и тот же вызов (`parse_json`→`insert_any` через реестр), а
> адаптеры не имеют prod-потребителей. Фаза закрыта унификацией,
> а не наращиванием: **одна сущность `MutationBus`**
> (`crates/core/src/mutation.rs`) — язык подключается как
> `MutationProducer`, свой редактор пишет те же `Mutation`; старые
> имена (`ScriptEngine`, `ScriptHost`, `ScriptPlugin`, `script_tick`,
> `script_*`-команды, `crates/{rhai,rune,python}`,
> `third_party/rustpython-vm`) удалены под корень, без алиасов.
> Батчинг требования «100k за вызов» — сам поток `Vec<Mutation>`;
> JSON-кодек на вызов упразднён (продюсер получает `dt`/`tick`
> типами, JSON — только значения компонентов, родной язык реестра).

Не «лесенка языков», а плагинный шов + первый адаптер
([`docs/quality/audit-2026-08-22.md`](docs/quality/audit-2026-08-22.md),
решения F0/D1) — рамки шва пережили унификацию, сменился носитель:

1. **Реестр компонентов (F0, фундамент)** — имя ↔ TypeId ↔
   type-erased операции (insert/get/remove в `SmartStore`, serde JSON
   в/из компонента); только tooling-пути (FFI/редактор/сериализация),
   горячие циклы остаются типизированными.
   ✅ **2026-08-22**: реализовано в `crates/core/src/registry.rs`
   (`ComponentRegistry`/`ComponentMeta`; thunk'и мономорфизирует
   generic-регистрация); юнит-тесты + doc-пример.
   Верифицировано последующим CI quality-прогоном; generic-регистрация
   остаётся tooling-путём, горячие циклы не затрагивает.
   ✅ **2026-09-06**: derive-сахар `#[derive(RegisterComponent)]`
   (`crates/macros/src/register_component.rs`, `RegisterComponent::COMPONENT_NAME`
   + `ComponentRegistry::register_component::<T>()`, `#[component(name=\"...\")]`
   опционально; `crates/core/tests/register_component.rs`).
2. **Единый протокол записи (2026-09-22, вместо `ScriptEngine`-трейта)** —
   `Mutation` + `apply_mutations` + `MutationBus`/`MutationPlugin` +
   `mutation_tick` (PostFrame, раз в кадр) в `crates/core/src/mutation.rs`:
   редактор (`set_component`) и продюсеры — один язык, один applier,
   один отчёт (`MutationReport`, all-or-nothing per entry). Язык
   подключается реализацией `MutationProducer::produce(dt, tick)`.
3. **Адаптеры Rhai/Rune/Python — удалены 2026-09-22** (бывшие пп. 2–4
   шва 2026-09-05/06: `ScriptEngine` + хендлы + batch + три реализации
   + file-watch hot reload + `script_*`-команды + 3 e2e-теста; детали —
   в git-истории). Причина: ноль prod-потребителей, а единственный
   рантайм с движком был сам editor-server — скриптинг де-факто жил
   внутри редактирования мира, что унификация и оформила.
4. **Editor-интеграция** ✅ (`crates/app/src/session.rs`): `EditorSession`
   ставит `MutationPlugin` (пустая шина — счётчик + пустой цикл);
   контент-команды транслируются в `Mutation` и идут через общий
   `apply_mutations` с бампом версии и теми же сообщениями ошибок;
   `tick` дренирует шину продюсеров. `save/load_scene`, transport
   ACK/sequence/events — хост-команды (файловое IO и транспорт —
   не контент мира) — остались без изменений.

### d. Фаза 7 — Asset Pipeline (браузерная интерпретация)

Hot reload сцены ✅: editor-world следит за mtime файла сцены
(`editor/scene.ron`, fallback `assets/scene.ron`, без `notify`-зависимости —
цикл и так просыпается каждые 16 мс) и перезагружает мир на внешнее
изменение (`SceneFileWatch` + `reload_watched_scene`, битый файл мир не
трогает); фронтенд подхватывает новую версию через обычные версионные
снапшоты `/api/scene`. Остаток: hot reload мешей/`.mtlx` и build-time
бинарные слепки Sparse Sets — позже.
✅ **2026-09-22 — glTF-импорт геометрии** (`crates/gltf`, `ornis-gltf`):
первый шаг пайплайна — `.glb`/`.gltf` → `MeshDesc::Custom` +
сущности/TRS (нормали/uv — verbatim или как `custom_mesh_data`;
скин/анимации/текстуры — честный скип со счётчиками, 32 теста).
Следом: wiring в загрузку сцен, текстуры, скин по контракту
`docs/animation-design.md` §4.
✅ **2026-09-22 — input отдельным крейтом** (`crates/input`,
`ornis-input`): `InputState` 1:1 + `KeyCode`/`MouseButton` + action mapping
(`InputMap`, `default_gameplay()`); `player_input` без магических
кодов; проводной `pressed_keys: Vec<u32>` неизменен.
✅ **2026-09-22 — gameplay отдельным крейтом** (`crates/gameplay`,
`ornis-gameplay`): `Player`/`Velocity`/`Position` + три системы +
`GameplayPlugin` переехали из core под корень; `RenderWorldView`
(нулевые потребители) удалён; потребители (app, бинарь, audio, render)
правлены напрямую, без алиасов.
✅ **2026-09-22 — объектная анимация, фаза A** (`crates/animation`):
`AnimClip`/`AnimPlayer`, `anim_sample` в PostFrame (`RigidBody`-сущности
пропускаются, mirror в `Position` без insert); wiring в сессию — отдельно.
✅ **2026-09-22 — upload текстур в GPU** (`render/src/textures.rs`):
`GpuTexture` + `TextureCache` (дедуп, хендлы), бинд по `TextureRole`,
sRGB решает железо (`Rgba8UnormSrgb` albedo/emission, `Unorm` metalness);
шейдерный сэмплинг — следующий шаг, legacy пиксель-в-пиксель цел.
✅ **2026-09-22 — скелет, фаза B** (`ornis-animation`): `Skeleton`/
`JointPose`/`SkinnedMesh`/`SkelClip`/`SkelPlayer`, `skel_sample` +
`skel_skin_cpu`, кап 128, bad-skin = скип со счётчиком; gltf-приёмка
(фаза C) и GPU-скининг (фаза D) — следом.
✅ **2026-09-22 — шейдерный сэмплинг текстур (проверено).**
`material_textures.rs` (только DSL): комбинаторы по ролям +
`fs_main_textured`, бинды 7–10; legacy пиксель-в-пиксель цел.
✅ **2026-09-22 — скелет C (проверено).** glTF-скин импортируется
(топ-4, `skins[]`, клипы — `skipped_clips`); `skinned: true`
заполняется в экстракции; сборка `SkelClip` из `animations[]` ✅
2026-09-28 (субагенты, параллельно): лоадер собирает `SkelClip`/`AnimClip`
(`LINEAR` + первоклассный `STEP` через `KeyTrack::linear/stepped`,
`CUBICSPLINE` — честный `skipped_cubicspline`); сэмплер держит `Step`.
Зеркальные типы вместо прямой зависимости (цикл `gltf→animation→assets→gltf`).
Следом: проводка зеркал в cold-лейны + плееры ✅ 2026-10-01
(`install_skeletal_animation`, `AssetServer` удерживает `LoadedScene`,
autoplay `playing: true`; стартер `assets/starter/ual1_standard.glb`,
регрессия `starter_pack_playback_moves_joints`).
✅ **2026-10-19 — анимация, фаза E: веса, кроссфейд, маски (PR #174, `crates/animation`).** Скелет: `SkelPlayer.weight`, кроссфейд `SkelFade` на корне (`Animator::play_crossfade`; `play`/`stop` отменяют фейд), слои `SkelLayer` с холодным `JointMask` по суставам (длина маски ≠ числу суставов → скип со счётчиком). Объекты: `AnimPlayer.weight` и горячий `AnimFade`. Модель детерминированная, как Godot: отсутствующий канал читается как авторский покой (`Skeleton::rest`, `AnimTrack::rest`), покой берётся из TRS glTF-узла (`LoadedSkin.rest`, `LoadedAnimTrack.rest`). На ревью найдено: identity вместо покоя деформировал скин с ненулевыми bind-TRS. Не сделано: Animator-API для объектных фейдов и слоёв; морф-таргеты (#153) — отдельный PR. Фоллоу-апы (доступность и API, слои, отложенное, перф, ragdoll, дерево / motion matching / warping) — в разделе «Частично — что достроить» → **Анимация (фаза E, фоллоу-апы)** и в `docs/animation-design.md` §5, «Дальше».
✅ **2026-10-03 — сцена-first фасад + честный свет (проверено).**
`GameWorld::spawn_gltf/add_directional_light/set_ambient/add_orbit_camera`
(`SpawnError`), пример — ~25 строк без engine (`ornis_runner::run_native`
одной строкой вместо матрёшки); autoplay — первый *движущийся* клип
(TPose c 76 одинаковыми ключами пропускается — счётчик ключей врал,
смотрит дельту значений); тихий дефолтный свет удалён (мир стартует
тёмным, вьюпорт-режимы — дело редактора, follow-up); физика и
object-install убраны из примера; «лисичка» переименована. MSAA принят
пунктом трека рендера (белые speckles — алиасинг без MSAA, данные чисты).
✅ **2026-10-03 — playback-контролы + load/spawn split (проверено).**
Wire оставляет плееры на паузе (возврат к дизайну §4.5), хосты стартуют
явно: `play/pause/stop[_all]` на `GameWorld`, сессия жмёт play после
загрузки; `load_asset`/`spawn_asset` + one-shot `spawn_gltf` (диспетч по
расширению, слот под FBX); имена клипов идут сквозь цепочку в плейлисты.
MSAA 4x доделано (pool wiring, шелл на negotiate, гейты зелёные).
Пол остаётся в `app` (зовёт только бинарь — смешения сцен нет).
✅ **2026-10-04 — именованный `Animator`.** Скелетный клип выбирается
явно: `Animator` на корне персонажа (имя → `ClipId`),
`play`/`pause`/`stop`/`set_looping`, ошибка `UnknownClip`. Эвристика
`first_moving_skel_clip` и `play/pause/stop_all_animations` сняты;
курсор `SkelPlayer` появляется только после `play` (`time`/`speed`:
`Seconds`, `weight`: `Clamped01`, флаг `looping`). Object-плееры
остаются на паузе на сущностях, которые называет трек. Пример грузит
стартер через `AssetServer::load::<Scene>`.
✅ **2026-10-03 — шелл библиотекой + viewer (проверено глазом).**
`crates/runner` (`run_native`, окно/GPU/цикл из бинаря), демо переехало
в `cargo run --example anim` (бинарь — только showcase сфер); по пути
починен skills-gap натива: `initialize` не конфигурировал surface,
`render_submit`/`render_present` не декларировали skinned-лейны.
Скриншот: оранжевый манекен в T-позе, освещение корректно.
✅ **2026-10-01 — нативный viewer (`--demo-anim`, `src/demo.rs`).**
Стартер-персонаж с первым клипом вместо сфер + `--frames N` для
smoke-прогонов; по пути пойманы два незадекларированных чтения
`SkinnedMesh`/`Skeleton`/`JointPose` в `render_submit`/`render_present`
(демо доказало ценность: сферы их не трогали).
✅ **2026-10-01 — CUBICSPLINE (проверено).** Generic `Interpolation<T>`
с вариантом `Cubic` (тангенты — per-second деривативы glTF), Hermite в
`sample()` (Vec3 напрямую, Quat покомпонентно + normalize, slerp-фолбэк
на вырождении, zero-фолбэк отсутствующих тангент); сборка в лоадере
(тройные выходы → ключи + оба лейна, `skipped_cubicspline` — только
битые); конвертеры зеркал; 62 gltf + 51 animation тестов.
✅ **2026-09-27 — GPU-скининг D закрыт (проверено, `ab9035b`).**
`SkinningMode`, `JointLimit`-newtypes, палитра через `WgslStruct` +
скин-стейдж через DSL, CPU-фолбэк, паритет картинки CPU vs GPU;
скоуп кадров: FogState/FogDensity, SoupHash-дедуп, ExactWorker-пул.
✅ **2026-09-22 — хендлы удалены (вердикт проверен).**
Позиция энтити ≠ identity, дедуп по значению сильнее, reload —
replace; сервер/события/dirty живы.
✅ **2026-09-22 — загрузка сцен из UI**: File → Load… (`editor.js`,
server-side path) шлёт `load_scene {path}` — `.ron` и `.glb`/`.gltf`.
✅ **2026-09-22 — `ornis-assets` (P0 контентного спринта):** desc-типы +
`Scene` переехали из render под корень (`git mv`, без алиасов);
`ColliderDesc` + явные рецепты; проекция `MeshDesc→тело` из бинаря в
`physics::colliders::body_for` (Sphere-хак удалён, Box/Cylinder строятся,
скорость сохраняется); gltf-wiring (`scene_from_gltf`) + `AssetServer`
с consumption dirty-set в тике сессии (replace-семантика, identity gap
зафиксирован); мёртвый `render::transform::Transform` удалён.

### e. Качество (продолжение)

Покрытие workspace уже **83.32%** (см.
`docs/quality/coverage-2026-08-25.md`; 45.77% от 2026-08-01 — историческая
базовая точка). Полный прогон mutants для `ornis-core` завершён с
98.8% mutation score среди тестируемых мутантов; для physics зафиксирован
первый большой прогон и отдельные T8–T14 ограничения. Остаются ночные
fuzz-прогоны (растить corpus, краши → регрессионные тесты),
criterion/performance-профилирование и flamegraph/dhat на perf-спринте.

### f. Дальше по старому плану

Deferred/Forward hybrid рендер и B1-R7 уже реализованы; подробности и
пиксельные проверки записаны в [`docs/rendering/render-graph.md`](docs/rendering/render-graph.md).
Остаются NUMA-aware allocation → кроссплатформенные прогоны
(Linux/Windows CI, miri) → документация API и релизная упаковка.
Внешние физические движки не подключаем (см. «Не делать» ниже).

**Rust → WGSL:** принято направление на типизированный shader-context и
собственный промежуточный IR (`Rust AST → Shader IR → WGSL writer → naga`).
План миграции и целевая архитектура:
[`docs/rendering/rust-to-wgsl-architecture.md`](docs/rendering/rust-to-wgsl-architecture.md).

### h. Runtime mesh editing — `MeshData` (решение 2026-09-16, реализовано 2026-09-17)

Ядро портировать не надо: `manifold-rust` (чистый Rust-порт Manifold,
crates.io, Apache-2.0 — разрешён `deny.toml` без исключений) уже даёт
booleans / `extrude` / `revolve` / `level_set`. Объём работ — только
Ornis-сторона. Решения: имя канонического типа — `MeshData` (не `CpuMesh`:
ложная симметрия с `GpuMesh`; `TriMesh` занят физикой); scope первой
итерации — полный редактор (booleans + экструд, фаска, subdivision);
реалтайм — честный (каждый кадр когерентный preview ≤0.5–1 мс, точный
boolean сходится фоном за N кадров, подмена по `seq`).

✅ Реализовано (проверено: `cargo test -p ornis-mesh-editor` 19/19,
`clippy --all-targets -D warnings` чисто, `fmt --check` чисто;
`cargo test -p ornis-render` зелёный, старый `scene.ron` грузится):
1. Крейт `crates/mesh-editor` (+ `members` в workspace): `MeshData`
   (валидация + `unit_box`/`from_positions`/`with_computed_normals`),
   мост ↔ `MeshGL` (f32, weld/`merge`, CCW, проверка `status()`),
   `EditOp`/`BooleanKind`, `MeshDirty`-флаги, `EditableMesh`
   (transform O(n) / extrude с боковыми стенками / midpoint-subdivide /
   commit-cancel), `ExactWorker` (dedicated thread, newest-wins `seq`,
   boolean + BevelAll через Minkowski-сумму со сферой — скругление всех
   рёбер с ростом габаритов на `r`), `FrameStats`,
   `to_physics_arrays` под `TriMesh::from_indexed`. Ядро без `wgpu`.
   Фаски 3D в ядре нет (только 2D `offset`), subdivision — midpoint.
2. `crates/render/src/mesh_upload.rs`: `to_vertices` (чистая, тесты) +
   `upload_mesh_data` (Result, без паники); тангенс — ортогональный
   фолбэк (`any_orthonormal_vector`, не MikkTSpace — в доках).
   Ребро одностороннее render→mesh-editor, цикла нет.
3. `MeshDesc::Custom { positions, indices }` (additive, старые файлы
   грузятся): парсинг-тесты в `wasm/scene_api.rs`, `editor-backend`
   менять не пришлось (generic `set_component`). В `extract_render_data`
   Custom пока скипается — общего per-entity GPU-upload супов нет.
4. In-crate provenance в `mesh-editor/src/lib.rs`; `///`/`//!` везде.
Закрыто: per-entity Custom upload perf — дедуп по `SoupHash`
(`mesh_upload::SoupCache`, конверсия один раз на фрейм) со счётчиками
`ExtractionStats::{custom_cache_hits, custom_cache_misses}`, staging
reserve reuse, бюджет супа в `///` на `custom_vertices`, замеры
`cull_frame_upload_timed`/`sort_by_depth_timed` (GPU-буферы остаются
per-entity — см. `renderer::upload_custom_mesh`); трединг exact —
конфигурируемый пул `ExactWorker` (`WorkerConfig`/`ExactPoolSize`,
default 1 = прежнее поведение, parity-тест 1 vs 4 threads по
seq-newest-wins семантике), `Seq`/`PositiveUsize`/`ExactPriority`
newtype-типы, `FrameStats` расширен timings без ломки API
(`exact_queue_us`, `exact_threads`, `observe_exact_result`).
✅ Закрыто 2026-09-27 — undo / бюджет рефита / критерий подмены
(проверено: `cargo test -p ornis-mesh-editor` 38/38,
`clippy --all-targets -D warnings` чисто, `fmt --check` чисто):
`undo.rs` — `UndoStrategy::{Ops, Snapshots{max_bytes}}` (дефолт Ops:
интент-лог + пре-оп вид на запись; обоснование — топологические опсы
неинвертируемы из интента, чистый replay без снимка состояние не
вернёт), `UndoStack` (push/pop, cap-eviction, coalescing
drag-Transform, redo-стек, `UndoError`), `UndoDepth` вместо bool,
`EditableMesh::apply_op/undo/redo` без ломки `commit`/`cancel`;
`refit.rs` — `RefitBudget{max_ms: Millis, max_tris}` (default 2мс/65536),
`decide`/`decide_with_elapsed` → `RefitDecision::{RefitNow, Defer}`,
`to_physics_arrays_gated` (проверка ДО аллокации, `RefitDefer`
со счётчиками вместо паники); подмена — канонический `exact::Seq`
(newest-wins ordering) + `PreviewStats` (инвариант ≤1мс в типе:
приватное поле + `try_new`) + `FrameStats::preview_coherence`,
`decide_swap` → `SwapDecision::{KeepPreview, SwapExact(Seq)}`
(равенство seq = свежий: посчитан ровно из показываемого снимка;
stale не затирает newer preview),
`EditableMesh::submit_exact/poll_exact` (stale считает в
`dropped_exact_seq`, тайминги — через `observe_exact_result`).
Адаптеры Rapier/Jolt не делались (явно исключены).
- **Опсы, вторая волна (зафиксировано 2026-09-30, не начато):**
  decimate (QEM — топ-приоритет: кормит LOD, физические прокси и
  будущие мешлеты; синергия с D6 sizing map) → mirror/symmetrize
  (дёшево) → adjacency-слой (half-edge; без него inset/loop-cut/knife —
  костыли) → inset/loop-cut. UV-unwrap НЕ строить (плохой ROI —
  покрывается box-project/triplanar в рендере). Инвариант §h в силе
  для каждого опса: когерентный preview ≤1мс + точный exact фоном;
  опс без preview-истории не принимать.

### g. Unified Scheduler (IDEAS §28, долгосрочно)

Эволюция render graph в «третий путь» (scheduler как у Bevy + lifetime/aliasing
как у Frostbite): кеш `GraphLayout` → пасс как типизированная система →
бюджет памяти как ограничение → один scheduler без extract-фазы. Не
вытесняет приоритеты a–d: первые этапы (S0–S1) дёшевы и могут идти
параллельно с «a» — **S0–S6: см. Приложение C** (S1–S6 ✅; Приложение C
закрыто целиком).
**Контракт шедулера** (5 правил: доступы-данные, единый
`compute_levels`, тайбрейк регистрацией, `order_before` только разбивает
уровни, новый фронтенд лишь со вторым потребителем) —
`docs/rendering/unified-scheduler.md`. Пост-S5 hardening (2026-08-21):
принуждение объявленных доступов в debug-сборках, кеш уровневого плана с
битсет-конфликтами (`ornis_core::SystemAccess`), мягкий `try_order_before`
(`OrderError`) в ядре и графе. **Веха интеграции** (после S6,
вместе с приоритетом «a»): кадр через верхний `Schedule` над
`Resources`-миром (`Res<Device>`/`Res<Queue>`/время); физика и рендер —
системы-домены (внутренние острова/уровни — внутренность); критерий:
главный цикл (натив и wasm) исполняет render-кадр через `Engine`, а
render extraction остаётся явной переходной boundary-стадией до полного
cross-domain scheduler. Общий `FixedTime`/fixed schedule уже является
host-level orchestration для подключённых physics systems; полноценные
системы gameplay и остальные cross-domain consumers ещё впереди.
Physics живёт в production editor-only и native showcase циклах;
browser-side physics остаётся за serialization boundary. Полный unified
runtime без отдельной extract-фазы — будущая цель, не текущий статус.

**Спайк cube-scheduler (IDEAS §24.3, не начат):** источник — Taelin et al.,
«BendRT: A Parallel Runtime for CPUs and GPUs» (§The Task Cube):
фиксированная решётка lock-free FIFO-колец 128×128, фазы grow/work вместо
work-stealing, отдельный executor рядом с rayon-`run_levels`
(`crates/schedule`), не замена. Условия приёма: равные сплиты (контракт
пейпера; skewed-нагрузка молча теряет параллелизм — stealing нет) +
confluence 1-vs-N. Обязательное условие честности спайка — замер на
**нерегулярной** нагрузке (острова физики) против rayon, а не только
uniform-микробенч (пейпер: divergent проигрывает 16 тредам). «CPU и GPU
никогда не вместе» из пейпера не импортируем (конфликт с G8) — берём
только CPU-половину. При успехе — executor-choice как R7 макро-трека
(однородное → куб, динамическое → rayon).

> **Прогресс 2026-08-28:** `ornis_core::Engine` с `Time`/`FixedTime`/`InputState`
> исполняет native showcase и browser-side `RenderWorld` frames; общий
> backend-neutral `RenderExtract` находится в `ornis-render`, а native и WASM
> используют `RenderFrame3D`/`FramePlan`. Engine bounded fixed schedule теперь
> является общим host-level accumulator'ом; editor-only `EditorWorld` и
> native showcase исполняют physics sync/step/sync-out через него. Native
> winit и WASM orbit adapters записывают input в ресурс. Остаются полноценные
> gameplay consumers, расширение orchestration на остальные домены и единый
> cross-domain runtime; serialization boundary между сервером и браузером
> сохраняется намеренно.
>
> **Прогресс 2026-09-06 (роспуск оболочки FramePlan, стадия 1):** hot-path
> снапшот layout переехал в `FrameExecutor::ensure_layout` (`Arc<FrameLayout>`
> по `FramePlan::generation`); мёртвые `FramePlan::execute`/`PassContext`
> удалены, `PassBuilder` — тест/паритет-воронка (`SystemSet` — единственный
> prod-путь). Пул/бюджет/лайфтаймы и `FramePlan` как реестр деклараций пока
> сохраняются; детали — `docs/rendering/unified-scheduler.md`.
>
> **Прогресс 2026-09-07 (роспуск оболочки FramePlan, стадии 2+3 — d2/d3):**
> динамическая половина (`PoolInput`/`TransientPool`/`FrameLayout`/
> `PoolSlot`/`ResourceLayout`/`PassLayout`/`format_bytes_per_pixel`/
> `budget_exceeded`/`assert_pass_access_declared`/`Budget`/`BudgetExceeded`/
> `TextureSpec::external` + `SizePolicy`/`FrameIds`-cовместимые импорты)
> вынесена в `crates/render/src/transient_pool.rs` и реэкспортирована
> из `lib.rs`. `SystemSet` становится единым реестром деклараций
> (resources/passes/ordering/budget/pool/generation) и единственным
> prod-источником `PoolInput` для исполнителя (`FrameExecutor::ensure_layout`
> теперь принимает `&SystemSet`, а не `&mut FramePlan`). `FramePlan`
> остаётся как имperative/parity-фронтенд с собственным `TransientPool`
> (cold-path `FramePlan::layout()` для инструментов и тестов);
> `FramePlan::pool_input` помечен `#[allow(dead_code)]` — параллельный
> API к `SystemSet::pool_input` для будущих cold-path потребителей.
> Декоратор `Debug` для `SystemSet` — ручной impl: `TypeId` и
> `Box<dyn FnMut>` не `Debug`, поля `ids`/`systems` скипаются с подсчётом
> длины. `cargo check --workspace --all-targets` чисто;
> `cargo test -p ornis-render` 104/104; `cargo clippy --workspace
> --all-targets -- -D warnings` чисто. Следующий шаг (стадия 4) —
> удаление `FramePlan` или свёртывание в алиас (решение владельца).
>
> **Прогресс 2026-09-07 (роспуск оболочки FramePlan, стадия 4 — d4):**
> `FramePlan` удалён полностью. `SystemSet` — единственный реестр
> деклараций и единственный prod-потребитель `TransientPool`. Что
> мигрировало:
> - `crates/render/src/frame_exec.rs` тесты: `imperative_resources`/
>   `imperative_passes`/`imperative_wiring` теперь принимают/возвращают
>   `&mut SystemSet` / `SystemSet` (вместо `&mut FramePlan`/`FramePlan`),
>   `FramePlan::new(size)` → `SystemSet::new()` + `set_surface_size(size)`.
> - `crates/render/tests/scheduler_parity.rs`: паритет-оракул
>   `Schedule` vs `SystemSet` (вместо `Schedule` vs `FramePlan`);
>   литералы имён ресурсов (`"r0".."r7"`) вместо `format!("r{i}")`,
>   потому что `SystemSet::create_resource` принимает `&'static str`
>   (контракт типизированного реестра).
> - `crates/render/src/system.rs::tests`: добавлены 6 тестов уровня
>   реестра, переехавших из `frame_plan.rs::tests`: `unknown_resource_panics`,
>   `explicit_ordering_rejects_backward`, `explicit_ordering_unknown_name`,
>   `try_order_before_reports_errors_without_panicking`, и debug-only
>   `sneaky_pass_undeclared_access_panics` / `declared_pass_access_passes_enforcement`.
>   `read_before_write_panics` живёт в `transient_pool::tests` (прямой
>   `PoolInput`) — там, где инвариант и сидит.
> - `crates/render/src/transient_pool.rs::tests`: добавлены 14 тестов
>   уровня пула с прямым `PoolInput`: `lifetime_window_basic`,
>   `transient_slot_reuse_same_spec`, `overlapping_resources_need_distinct_slots`,
>   `read_before_write_panics`, `imported_resource_may_be_read_first`,
>   `disabled_pass_culls_its_resources` (двойная проверка — через
>   реестр и через прямой `PassNode { enabled: false }`),
>   `independent_branches_share_levels`, `explicit_ordering_splits_shared_level`,
>   `layout_tables_walk_for_each_pass` (бывший `execute_delivers_live_…`),
>   `mermaid_is_a_valid_projection`, `debug_dump_lists_structure`,
>   `clear_value_is_carried_to_layout`, `layout_is_cached_until_mutation`,
>   `generation_bump_invalidates_cache`, `build_snapshot_matches_cached_layout`.
>   `ResourceNode`/`PassNode` получили `#[derive(Clone)]` для повторного
>   использования в тестах (внутренний тип, без API-воздействия).
> - `crates/render/src/lib.rs`: `pub mod frame_plan` снят;
>   `pub use frame_plan::FramePlan` снят. Реэкспорты типов пула через
>   `transient_pool` сохранены (публичный API рендера стабилен).
> - `crates/render/src/frame_plan.rs` (806 строк) удалён.
> - Комментарии в `gpu_resources.rs`, `wasm/src/lib.rs`,
>   `schedule/src/lib.rs`, `frame_exec.rs`, `system.rs`,
>   `transient_pool.rs` обновлены на актуальные имена.
> Гейты: `cargo check --workspace --all-targets` чисто;
> `cargo test -p ornis-render` 104/104 (lib 100 + integration 4);
> `cargo clippy --workspace --all-targets -- -D warnings` чисто.
> Минус 806 строк; единственный реестр деклараций; паритет-оракул
> усилен (та же `SystemSet`, типизированный и императивный пути
> проверяются на одном типе).
>
> **Финал 2026-09-21 (unified scheduler закрыт, сверено с кодом):**
> нативный кадр идёт целиком через staged `Engine`-расписания
> (`PreUpdate → Input → Gameplay(fixed) → PostFrame`):
> `RenderMesh → RenderSubmit → RenderPresent → RenderFlush`
> упорядочены декларациями (уровни `[[Mesh,Submit],[Present],[Flush]]`,
> тесты-пины в `crates/render/src/gpu_resources.rs`); upload-системы
> читают лейны напрямую по канону `extract_render_data`, снимка в
> schedule нет (X4). `Time`/`FixedTime`-публикация и clear транзиентов —
> осознанная императивная граница кадра (системы видят только
> `&Resources`; `crates/core/src/engine.rs`), `script_tick` —
> PostFrame-система раз в кадр (fixed tick умножал бы JSON-кодек на
> число сабстепов; `crates/core/src/script.rs`). Намеренно вне единого
> DAG только transport-границы: server↔browser serialization boundary
> (IDEAS §28) и wasm через `frame_upload` (`gpu_resources` native-only:
> wgpu web-типы `!Send/!Sync`). Решением владельца 2026-09-21:
> write-only `UnifiedRenderExtracted` удалён (читателей было ноль),
> в `install_gpu_resources` свет сцены переживает GPU-install
> (`insert_render_lights_default`, тест-пин), внеплановый
> `frame_upload` в нативном кадре оставлен (единый API кадра).

### i. Editor as a game (модель Godot) — план

> Зафиксировано 2026-09-28. **Статус 2026-12-04:** E0 (`crates/editor`:
> маркеры, `install_editor`, фильтры, метки в снапшоте), E1 (picking
> click/hover в реплике), K2 (2D-камера, сетка, орто-пиккинг, режим
> вьюпорта), E2 (команда `select`, единый выбор дерево/вьюпорт,
> outline-оверлей в composite-пассе реплики), E3 (ручки гизмо как
> `EditorOnly`-сущности, gizmo-first picking, drag с локальным preview и
> commit через `set_component`/`Mutation`, move/rotate/scale в world/local,
> один шаг undo) и E4 (play/edit-флип режимов с событием `mode_changed`,
> сетка плоскости в `crates/editor/src/grid.rs`, привязки с шагом
> translate/rotate/scale в панели инструментов) готовы.
> Оговорка E3 (2026-11-09): scale умножает *локальную* компоненту оси
> (world-ручка у повёрнутой сущности масштабирует свою ось, а не мировую —
> мировой scale не представим диагональным scale без сдвига), а rotate в
> `Local` композится как `delta·R` (свип вокруг локальной оси).
> Outline регистрируется только в single-sample планах: в MSAA-плане нет
> single-sample depth, поэтому выбор там не подсвечивается (wasm работает
> на Fxaa). Тезис ниже — исторический; фронтенд по умолчанию —
> `editor-v2/` (issue #214), `editor/` остаётся легаси.
> Вьюпорт-домен редактора
> (селекция, picking, гизмо, сетка) живёт в движке как системы поверх
> authoritative-мира; панели/инспектор остаются вебом (нативный UI-стек
> удалён решением `29e3547` — не возвращаться, см. «Не делать» ниже).
> Легаси-фронтенд `editor/` удалён (#268): панели редактора — Rust на
> Dioxus (`crates/editor-web`), дублирования знания о сцене в JS больше
> нет; сцена приходит одним источником правды — `/api/scene`, editor-хром
> реплицируется бесплатно. В ревью: инспектор из схемы компонентов
> (#310) и файловый шов редактора (#311).

**Архитектура:**
- Новый крейт `ornis-editor` (не модуль в app: свой домен, свои
  потребители). DAG в одну сторону: `binary → app(session) → editor →
  {core, assets, gameplay, render}`. Цикла нет: editor'у нужен
  `Engine`+ленты, а не `GameWorld`. `editor-backend` остаётся транспортом
  и не толстеет. Пикинг бьёт по рендер-инстансам (декор без коллайдеров
  тоже селектится), а не по телам физики.
- Один мир + маркер `EditorOnly`: гизмо/селекция/сетка — обычные сущности
  authoritative-мира и потому реплицируются в браузер бесплатно. Класс
  багов «забытый фильтр» давится централизацией: physics sync-in
  пропускает `EditorOnly`, save итерирует с фильтром, снапшот везёт
  метки (реплика рисует селекцию). Обязательный тест — save/load
  round-trip не содержит editor-сущностей.
- Editor crate работает на ОБЕИХ сторонах границы: authoritative —
  полностью; WASM-реплика — pick + отрисовка гизмо из реплицированного
  состояния на своей orbit-камере (серверу камера не нужна — и это
  сознательно: сервер остаётся camera-agnostic).
- Гизмо-драг пишет `Transform` через `Mutation` — инструменты редактора
  становятся `MutationProducer`ами почти бесплатно.

**Срезы (каждый — независимо мержимый, со своим гейтом):**
- **E0 — скелет:** крейт, `EditorOnly`/`Selected`/`Hovered`, `install_editor`,
  проводка в `app(session)` authoritative-мира; фильтры sync-in/save/
  снапшот + round-trip-тест. Без picking.
- **E1 — picking:** клик вьюпорта → луч из камеры → пересечение с
  CPU-стороной render-экстракции → `Selected` + команда вверх по WS.
  B3-триггер fires здесь: interim — Möller–Trumbore в editor (30 строк)
  по экстрагированным мешам, при выносе `geometry` — переезд на его
  запросы без смены API.
- **E2 — селекция end-to-end:** метки в снапшоте, outline на реплике,
  инспектор через существующий `set_component` (уже работает).
- **E3 — transform-гizmo:** ручки-оси как editor-сущности, drag → `Mutation`,
  паритет «драг == ручной set_component» тестом.
- **E4 — режимы и сетка:** play/edit-флип наборами систем, сетка/привязки,
  editor-камера остаётся клиентской (orbit), сервер camera-agnostic.

**Не-цели:** DOM-панели в движок не тащим; второго мира под chrome нет
(ссылки на recyclable id через границу — хрупко); `editor-backend`
не раздуваем.

### j. UI runtime: tech radar (согласован 2026-09-30)

> Редактор — веб навсегда (доставка: webview-шелл `wry`, разработка:
> Chrome). Игровой UI — webview-оверлей сейчас; нативный рантайм —
> по спайкам ниже. Логика панелей редактора — уже Rust (Dioxus,
> `crates/editor-web`, #268): это осознанное решение, радар пересмотрен
> при переходе фронтенда. Ревью радара — раз в квартал.

- **adopt:** `taffy` (layout; Yoga отклонён — C++ в сборке +
  фрагментированные биндинги), `parley` (текст; запасной —
  `cosmic-text`, переключение дешёвое), `usvg` (SVG-парсинг, конкурентов
  нет), `wry` (шелл; tauri/CEF тяжелее, Ultralight проприетарен).
- **trial:** `vello` + `vello_svg` (единственный честный риск —
  зрелость; gated спайком), Blitz-зависимость (HUD-спайк, не форк),
  SMIL-подсет поверх usvg.
- **assess (смотрим, не зависим):** Ladybird, Ultralight, cosmic-text.
- **hold (см. «Не делать» ниже):** форк Blitz/stylo, порт WebKit
  (невыкидываемый JSC — `ScriptWrappable.h`, ~800k+ строк), UI-стек
  с нуля (дубль taffy/parley/vello/usvg), NURBS-ядро, `dynamic_lod`,
  RmlUi (Rust-биндингов нет — только как FFI-проект, не «взять»).

> Вердикты спайка ⓪ (2026-10-02, измерено на Tahoe aarch64):
> WebGPU в WKWebView **отсутствует** (`navigator.gpu` missing при
> WebKit 26.x) — WASM-вьюпорту в шелле нужен другой путь (нативное
> wgpu-окно + оверлей, либо стриминг кадров); фокус-аборт winit
> (`windowDidResignKey`, winit#4203/wry#1477) лечится child-view
> (`build_as_child` + `set_bounds` на resize — шелл уже переведён,
> 5+ переключений фокуса переживает).

> **Пересмотр 2026-11-15 (macOS 26, WebKit 22625.2.8.11.9): предпосылка
> устарела.** В WKWebView на macOS 26 `navigator.gpu` **есть** и
> `requestAdapter()` возвращает адаптер, то есть WASM-вьюпорт в шелле
> больше не блокирован версией WebKit. Практическое следствие: без
> собранного `editor-v2/pkg` (артефакт `cargo xtask editor`) страница идёт
> по WASM-пути и падает на импорте модуля — это дефект сборки, а не
> окружения, и он показывается отдельной плашкой с командой, а не красным
> холстом. Нативный путь (`--native-viewport`) остаётся спайком с открытым
> вопросом перфа: он ещё не измерен на M1, а WASM-путь теперь может
> оказаться достаточным. Ручной прогон нашёл два блокера, исправленных там
> же: потерянная `}` в init-скрипте (страница теряла `window.ornisShell`) и
> непрозрачные предки вьюпорта (слой закрыт фоном `.viewport-panel`/`body`).
>
> **Пересмотр 2026-12-04 (macOS 27.2.1, WebKit 22625.2.8.11.9): предпосылка
> #275 всё ещё в силе.** Замер именно в WKWebView (offscreen `WKWebView`
> с той же логикой пробы, что `crates/shell/src/probe.rs`): `navigator.gpu`
> **отсутствует** — и для голого бинаря, и для того же бинаря в `.app`-бандле
> с `CFBundleIdentifier`. Значит, WASM-вьюпорт в шелле заблокирован самим
> webview-хостом, а не версией WebKit в бандле, и путь «нативное окно /
> стриминг кадров» (#275) остаётся нужным. Расхождение с замером
> 2026-11-15 не разобрано: тот замер мог быть сделан в Chrome, где
> `navigator.gpu` есть всегда. Подробности и метод — в issue #275.

### k. 2D-игры как вырожденный 3D (план, подход Unreal Paper2D)

> Зафиксировано 2026-10-01, не начато. Тезис: отдельного 2D-движка
> не строим и `*_2d`-дубли компонентов не заводим (путь Balaur:
> `body2d/collider2d/shape2d/sprite/tilemap` — не наш); 2D-игра — это
> 3D-сцена с орто-камерой и планарной физикой. Рендер уже держит
> `Plane`/текстуры (`GpuTexture`/`TextureCache`, шейдерный сэмплинг),
> орто-проекция есть только в тенях; SI-солвер и так Box2D-класса
> (манифолды до 4 точек, warm-start, speculative), а `SixDof` умеет
> per-axis `Locked/Limited/Free` — planar-лок выражается им.

**Срезы (каждый — независимо мержимый, со своим гейтом):**
- **K0 — спрайт + орто-камера:** `MeshDesc::Quad`/sprite-материал
  (неосвещённый квад, сэмплинг по ролям уже есть) + `CameraDesc::Ortho`
  с веткой в `camera_view_projection`; пиксельный паритет-тест орто.
- **K1 — планарная физика:** `RigidBody`-режим «плоскость» (лок Z +
  угловой лок кроме yaw через существующие лимиты) + 2D-шейпы как
  тонкие 3D (круг → цилиндр малой глубины, бокс → плоский бокс);
  гейт — drop-settle в плоскости + тот же Strong-Confluence
  (`RAYON_NUM_THREADS=1` vs `=32`) и канон-снапшот без регресса.
- **K2 — редактор:** 2D-сетка, pan-and-zoom, пиккинг в плоскости
  (ложится на B3-триггер click-to-select); tilemap/flipbook — контент
  поверх K0–K1, не ядро. Статус: фаза A и фаза B (K0a уже в master:
  `PickProjection::from_camera`, живой 2D всегда орто через
  `PlaneCamera::camera_view_params`, рендер через `camera_view_projection`)
  сделаны в `editor/k2-plane-editing`; `PlaneProjection` удалён
  (StandIn больше не нужен).

**Не-цели:** отдельный 2D-солвер/рендер, порт Box2D; виртуальный
текстуринг и NURBS сюда не относятся (см. B3-шаг 3 и «Не делать»).

### l. Мультиплеер (необходимость зафиксирована, не начато)

> Зафиксировано 2026-10-01. Отсутствие сетевого слоя — серьёзный пробел:
> `GameWorld<Authoritative/Replica>`, serialization boundary, fixed 60 Hz
> accumulator, Strong Confluence и `MutationBus` уже дают фундамент, но
> самого netcode (обмен инпутами, rollback, десинк-детект, запись сессий)
> нет. Предусловие — детерминизм authoritative-пути (Strong Confluence +
> G8 для гибрида CPU+GPU): без него rollback невозможен в принципе.

**Обязательное условие перед реализацией — изучить практику других движков,**
чтобы не повторить критические ошибки (полу-состояния, смешение транспорта
и симуляции, wall-clock в тике, состояние вместо инпутов на проводе):
разобрать `docs/PLAN-networking.md` и rollback-модуль Balaur, input-only
подход Photon Quantum, анти-паттерны Amethyst (бесконечный рерайт вместо
релизов), replication/RPC-практики Godot и экосистему Bevy
(renet/lightyear) — и только потом фиксировать дизайн.

**Срезы v1 (малые сессии, lockstep/rollback — не MMO-репликация):**
- **L0 — delivery model:** сетевые arrivals входят в симуляцию раз в тик
  в начале кадра в порядке прибытия и записываются; реплей идёт без сети.
- **L1 — rollback:** снапшот-рестор + пересимуляция, обмен только инпутами,
  per-tick digest для ловли десинка.
- **L2 — запись сессий:** `record/replay --verify` для баг-репортов
  (образец — Balaur Recordings-панель).

**Вне скоупа v1:** полноценная репликация состояния, RPC, WebRTC,
браузерный WebTransport-бэкенд, raw UDP (покрывается QUIC-датаграмами).

### m. Макро-трек: вывод доступов и executor-choice (IDEAS §1)

> Зафиксировано 2026-10-01. Позиция: «невидимость данных, явность
> оркестрации» (см. уточнение §1). Шедулер не прячем: уровни и регистрация
> остаются явными.
>
> **#246 (2026-11-03): макрос автопараллелизации циклов по лейнам удалён.**
> В production его никто не вызывал. Актуальный путь — `#[smart_system]` v2
> (доступ из типов параметров; попольный доступ — #112). **R1 и остаток R3
> закрыты как неактуальные** — они описывали zip и сверку синтаксического
> access-const того макроса, а не `#[smart_system]`.

**Срезы (каждый — независимо мержимый, со своим гейтом):**
- **R1 — `zip` 3+ лейнов.** ❌ **закрыт как неактуальный (#246).**
  Обобщение zip имело смысл только для удалённого макроса (в параллель
  уходили не больше двух лейнов). `#[smart_system]` выбирает сущности по
  затронутым полям `Pack`, без zip-цепочки.
- **R2 — `e.field`-доступ через `#[entity]`-реестр** (поле → компонент):
  из кадра уходят типы лейнов, остаётся `e.position`. Не начат. Полевой
  доступ `u.field` у `#[smart_system]` — это v2b (#112), не этот срез.
- **R6 — `Send`/`Sync`-проверка компонентов.** ✅ 2026-10-05 на удалённом
  макросе (статический ассерт на тип лейна). Ассерт и его trybuild-гейт
  ушли вместе с макросом (#246). Для `#[smart_system]` граница на типах:
  `PackLane: Send + Sync`.
- **R3 — вывод access-множества + сверка с декларацией шедулера.**
  Extraction (const рядом с функцией, гейты в `entry_points.rs`) жил в
  удалённом макросе и удалён вместе с ним (#246). **Остаток R3** — проводка
  сверки этого const с `System::access()` на регистрации — ❌ **закрыт как
  неактуальный (#246)**: `#[smart_system]` не сверяет отдельный разбор тела
  с декларацией, а сам строит `System::access()` из типов параметров и
  затронутых полей (v2 / v2b).
  > **Пересмотр 2026-10-09 (RAT-31, IDEAS §32): вывод из тела функции
  > отклонён.** Синтаксический анализ тела всегда догоняет новые формы
  > кода (helper, `if let`, `match`, `.map`, alias): доступ следует из
  > **типов параметров**, как `SystemParam` в Bevy. Новый `#[smart_system]`
  > (v2): функция для одного объекта (`u: &mut T`/`&T`, `T: Pack`;
  > `Res<T: PlainResource>` → read, `ResMut<T: ResMutResource>` → write,
  > `EventWriter<E>`/`EventReader<E>` → write (draining is a write);
  > `&Resources`, `Res<SmartStore>` и `ResMut` для `SmartStore`/`Resources` —
  > compile error). В v2 доступ к лейнам задаётся целым бандлом
  > (`Pack::pack_lane_ids`); вывод по отдельным `u.field` — v2b.
  > Пакетные gather/scatter (v2b) сделаны; перед переносом горячей системы
  > измерять регрессию относительно ручного lane-guard цикла.
  > `physics_push` остаётся ручной системой (см. v2b выше). Мульти-лейновый
  > захват (`Pack::pack_get_mut`) держит по guard'у на поле в порядке
  > объявления; канонический порядок лейнов между разными `Pack`-видами
  > (сортировка `TypeId`) — v2b, вместе с батчевыми gather/scatter.
  > Гейты v2: `crates/core/tests/smart_system.rs` (loop, filters, levels,
  > events) + `smart_system_rejects_*` trybuild cases.
  > **v2b — сделано (2026-10-18, #112).** Доступ по полям: каждое `u.field`
  > — свой лейн (`writes_lane` только для записываемых полей), тело видит
  > `&T`/`&mut T` по полю; гварды лейнов берутся один раз за прогон в
  > каноническом порядке (по имени поля); сущности — владельцы всех
  > затронутых обязательных полей, порядок — по entity id. Тело, которое
  > трогает только `Option`-поля, — ошибка компиляции (разреженные лейны
  > перечисляют только существующие записи). Замеры и гейты — в
  > PROJECT_REVIEW «Актуализация 2026-10-18». **`physics_push` всё ещё не
  > переведён** (см. там же): он вставляет `Position`, если его нет, а
  > pack-тело не может вставлять отсутствующие записи.
- **R4 — структурные опсы** (`add`/`remove`/`spawn`) → auto-defer / ошибка
  в параллельном контексте.
  > **Сделано (2026-11-04, #115), пересмотрено по ревью (2026-11-05).**
  > Две очереди по границам расписаний + параметр `StructuralWriter<K>`:
  > `spawn`/`insert`/`remove`/`despawn` откладываются, а применяются на
  > границе своей стадии.
  > - `StructuralWriter<FixedStep>` → `FixedStructuralQueue`, дренируется
  >   **после каждого fixed-тика** (в цикле `run_frame` и в
  >   `Engine::run_fixed_step`). Тик `k+1` видит опсы тика `k` при любой
  >   нарезке кадров, поэтому результат не зависит от FPS и catch-up;
  >   replay/rollback, которые гоняют только `run_fixed_step`, получают
  >   то же применение. Между тиками очередь пуста и в снимок не входит.
  > - `StructuralWriter<FrameStep>` → `FrameStructuralQueue`, дренируется
  >   раз за кадр между `PostFrame` и `Last` (новый вариант `Stage::Last`).
  > - При регистрации системы проверяется пара «стадия ↔ вид writer'а»:
  >   fixed вне `Gameplay` и frame внутри `Gameplay` — паника с именем
  >   системы. Иначе момент применения зависел бы от кадровой сетки.
  >   Проверка двухуровневая. При регистрации она стоит в единственной точке
  >   входа `Schedule::add_system`/`prepend_system`, поэтому её не обходят ни
  >   `add_fixed_system` (все три фазы + builder), ни
  >   `*_schedule_mut(..).add_system(..)`, ни `prepend_system`. Перед каждым
  >   кадром (`run_frame` и `run_fixed_step`) движок заново сверяет системы с
  >   ролью, которую хранит **сам**: `*_schedule_mut` отдаёт `&mut Schedule`,
  >   так что расписание можно заменить целиком, унести `mem::take` или
  >   переставить роль `with_plan_role(Standalone)` — роль внутри `Schedule`
  >   лишь подсказка. Валидация кэшируется по (число систем, роль). Вне
  >   движка `Schedule::new()` — `PlanRole::Standalone` (границу выбирает
  >   хост); движок такую роль не уважает.
  > - Порядок детерминирован: queue-writer-системы декларируют
  >   `writes::<своя очередь>()` → конфликт → уровни в порядке регистрации
  >   → строго последовательный enqueue. `Res`/`ResMut` очередей и
  >   дубликаты writer'а одного вида — ошибки компиляции (trybuild);
  >   fixed и frame writer в одной системе допустимы (разные singleton'ы).
  > - `enqueue`/`drain`/`restore` непубличны: `StructuralQueue` — sealed-трейт
  >   с публичными `len`/`is_empty`, запись идёт через `QueueRef::enqueue`
  >   (`pub(crate)`), который строит только `StructuralWriter`. Публичный
  >   enqueue позволил бы обойти объявление доступа: система с `&Resources`
  >   взяла бы очередь как ресурс и набила её без `writes::<…>()`.
  >   `Stage` помечен `#[non_exhaustive]`.
  > - `remove::<T>()` паникует **на месте вызова**, если `T` — lock-free
  >   лейн (deferred-путь требует `write_lane`), а не при apply.
  > - Гейты: паритет «generated = ручной lane-цикл»,
  >   `structural_fixed_boundary.rs` (spawn виден следующему тику; нарезка
  >   `1+1+1` vs `0+1+0+2` даёт одинаковую **потиковую** трассу;
  >   `run_fixed_step` дренирует и совпадает с `run_frame`),
  >   `structural_frame_boundary.rs` (граница кадра, `Last`-задержка,
  >   стражи регистрации, `spawn_deferred`, `remove` на lock-free),
  >   `structural_defer.rs` (порядок/FIFO/`remove`/`despawn`), confluence
  >   1-vs-32 на отдельных `rayon::ThreadPool` с проверкой
  >   `current_num_threads()`.
  > - **Ограничение `spawn`:** id выдаёт аллокатор store под `&self` в
  >   момент вызова, поэтому между вызовом и apply сущность живая, но
  >   пустая, а id и generation зависят от того, в какой тик/кадр попал
  >   вызов. Для строгого порядка — `spawn_deferred`, который резервирует
  >   id при apply и отдаёт `PendingEntity` (резолвится после границы,
  >   `resolve` до неё паникует). Обычный `spawn` оставлен для случаев,
  >   когда хендл нужен сразу.
- **R5 — захваченное изменяемое состояние** → `atomic`/`reduce`-трансформация
  (у удалённого макроса это был warning; на `#[smart_system]` не перенесено).
- **R6 — `Send`/`Sync`-проверка компонентов.**
- **R7 — executor-choice** (после успеха cube-спайка из §g: однородное
  с доказанной равномерностью → куб, динамическое → rayon).

Гейт каждого среза удалённого макроса: юнит-тесты + паритет
«сгенерированный код побитово = ручной lane-цикл» + confluence 1-vs-32.
`#[smart_system]` этот 1-vs-32 не закрывает: обход сущностей
последовательный, без rayon. Ветвящееся обновление проверяется как
детерминизм двух последовательных прогонов
(`sequential_smart_system_branching_is_deterministic`).

**Порядок реализации — волнами (R-номера — стабильные ID, не порядок):**
- **Волна 1 (строгость + ценность): R6 → R3.** R6 был закрыт на удалённом
  макросе (2026-10-05); ассерт ушёл с ним (#246), у `#[smart_system]`
  `PackLane: Send + Sync`. Остаток R3 (сверка синтаксического const с
  `System::access()`) закрыт как неактуальный (#246): доступ строит сам
  `#[smart_system]`. Опора §28 — `SystemAccess` в ядре.
- **Волна 2 (красота): R1 → R2.** R1 закрыт как неактуальный (#246).
  R2 — `#[entity]`-прокси поверх готового `FieldPath`/`FieldMeta`
  (2026-09-27), не начат.
- **Волна 3 (строгость): R4 → R5.** R4 закрыт (2026-11-04, #115, см. §m).
  Остаётся R5 — atomic/reduce-трансформация захваченного состояния
  (очередь структурных опсов до `Last` готова).
- **Волна 4: R7** — только после успеха cube-спайка из §g.

### n. Пользовательские структуры в GPU DSL `#[kernel]` (план, 2026-10-13)

Сейчас (после #85) валидатор `crates/macros/src/kernel_types.rs` пропускает
только `f32`/`u32`/`i32`/`bool`, glam-векторы/матрицы и массивы из них;
пользовательские структуры отвергаются — понижение в WGSL не умеет
переносить раскладку полей. Это ограничение реализации, не решение
владельца: для частиц, лучей, контактов структуры нужны.

- `#[derive(GpuStruct)]`: генерация WGSL `struct` из Rust-структуры
  (поля только из allowlist, вложенные `GpuStruct` разрешены).
- Проверка выравнивания/размеров по правилам WGSL (uniform vs storage
  address space), `compile_error!` с подсказкой паддинга; совместимость
  с `bytemuck::Pod` для загрузки в буферы.
- Валидатор `#[kernel]` принимает типы с `GpuStruct`; доступ к полям,
  литералы-конструкторы, передача в функции.
- Гейт: trybuild на ошибочные раскладки, naga-валидация сгенерированного
  WGSL, паритет CPU↔GPU на тестовом ядре; обновить доки shader-lang
  (сейчас там написано, что struct-типы отвергаются).

## ❌ Не делать / отложено (решения владельца)

- **Нативный UI** — удалён (`29e3547`): доведение собственного
  UI-движка до production сопоставимо с командой браузерного движка;
  редактор живёт в браузере. Не возвращаться.
- **BendRT как compute-бэкенд** — не портируем (решение 2026-09-23, разбор в
  IDEAS §24.3: ownership/пулинг уже есть, musttail nightly-only, единый CPU/GPU-source
  требует своего компилятора); открыт только спайк cube-scheduler для однородных фаз,
  активной работы нет.
- **Формальная верификация** — отложено бессрочно; вместо неё
  proptest + mutants + fuzz.
- **Внешние физические движки (Rapier/Jolt/PhysX-адаптеры)** — не делаем
  (решение 2026-10-01): фокус на своём SI/AVBD/XPBD; трейт `PhysicsEngine`
  остаётся швом для тестов и bench-сравнений, prod-адаптеры не поддерживаем.
- **Второй рендер-бэкенд** — не делаем (решение 2026-10-01, та же причина:
  фокус на своём wgpu-рендере); трейт `RenderBackend` остаётся швом для
  `render_probe` (пиксельные гейты) и тестов, prod-замен не поддерживаем.
- **NUMA-aware allocation** — не делаем (решение 2026-10-01: не наш скоуп —
  нет ни многосокетных таргетов, ни MMO-шардов); при появлении шардов —
  переоткрыть отдельным решением.

---
## Приложение B — Рендерер и физика: план работ

> Архивный план, сверенный с реализованными фазами B1-R7 и G1-G7;
> незавершённые пункты явно отмечены ниже.

### B1. Рендерер (`crates/render`) — план

- **R1.** Решить судьбу G-buffer/Lighting-путей: в коде есть структуры
  `GBufferTextures`/`LightingPass`/`CompositePass`, но README помечает
  Deferred/Forward hybrid как ❌. Либо довести gbuffer-путь до активного
  (G-buffer → lighting pass → composite), либо удалить как спекулятивный
  каркас. Быстрый шаг: поставить README-статус точно по коду.
  - **→ Решено (2026-08-10, design note):** доводить gbuffer-путь
    до активного гибрида, не удалять. Способ — render graph (см. R7).
    README-статус «Deferred/Forward hybrid» актуализировать по коду
    (гибрид уже работает императивно).
- **R2.** `Renderer3D` под живой ECS: поднять бюджет с `max_objects=256`,
  перейти на инстансинг через `InstanceData`, поддержать динамические
  меши/трансформы без пересоздания буферов.
- **R3.** Материалы: масштабировать OpenPBR-бюджет (`max_materials=64`),
  вынести параметры в общий descriptor set, готовить пайплайн под
  переключение материалов без rebind.
- **R4.** Свет: ~~только направленные (до 4)~~ — сделано: directional/
  point/spot + shadow maps. Текущие лимиты (2026-10-06): 8 источников
  в uniform `LightingUniform`, тени — 4 слоя 1024² (directional/spot)
  + 2 куба 512² (point), солнце — одна ортопроекция ±12 м без каскадов;
  лишнее отбрасывается со счётчиком. Масштабирование → **R8**.
- **R5.** Довести backend abstraction до plan-capable API: native и WASM
  уже используют один `Renderer3D` + `RenderFrame3D` путь, а
  `RenderBackend::render_scene` сохраняется как compatibility/plugin API и
  reference path без дублирования pass logic.
- **R6.** Связать рендер с ECS-сценой в браузере: snapshot уже
  восстанавливается в browser-инстанс `GameWorld` (до 2026-09-19 —
  shared library-level `RenderWorld`) и проходит
  `Engine`/`RenderExtract`/`SystemSet`; остаются ввод/камера из браузера в
  движок и live event transport (перекликается с «b. Живой ECS в браузере»).
- **R7.** Render Graph — слой оркестрации пассов (design/implementation note,
  2026-08-10). Гибрид forward/deferred уже работает императивно в
  `renderer.rs` (gbuffer 5 MRT → lighting → forward → composite); render
  graph делает выбор техники конфигурацией графа. Оговорка wgpu: барьеры
  и layout transitions wgpu делает сам — берём lifetime ресурсов
  (gbuffer → transient), пул текстур, culling пассов; memory aliasing на
  уровне драйвера недоступен (пул объектов вместо него). План — лёгкий
  immediate-граф (Frostbite/Ponies&Light), фазы:
  0 — каркас `render_graph` (юнит-тесты на lifetime ресурсов), 1 —
  обёртка 4 существующих пассов как узлов (попиксельная проверка через
  `render_probe`), 2 — gbuffer в transient-пул (замер пиковой памяти GPU
  через profiler), 3 — первый новый узел (SSAO/блум), 4 — переключатель
  forward/hybrid/deferred как конфигурация графа.
  Разбор: [`docs/rendering/render-graph.md`](docs/rendering/render-graph.md);
  идея: IDEAS.md §27.
  **Статус (2026-08-11, подтверждено ревью): фазы 0–4 выполнены** —
  каркас `render_graph.rs` + исполнитель `graph_frame.rs` (`GraphExecutor`,
  `RenderGraph3D`; 4 пасса как узлы, pass-тела на `GbufferTargets`).
  Фаза 2: `texture_budget()` — legacy 8 постоянных текстур vs пул 7
  слотов, −20,0% на 1280×720; мёртвые depth-текстуры удалены; пул
  стабилен 16 кадров. Верификация `render_graph_probe`: legacy vs graph
  пути пиксельно идентичны, 9 ресурсов → 7 слотов пула.
  Фаза 3 — блум как первый новый узел: каскад down0(½, bright-pass 0.7)→
  down1(¼)→down2(⅛)→up1→up0 (ADD поверх Load), composite смешивает bloom
  перед tonemap; bloom-off пиксельно = legacy, bloom-on: 267 103 px
  изменены, слоты 7→10 (+3 уровня), бюджет +3,8 MB. Фаза 4 —
  переключатель техники как конфигурация графа: `Technique { Forward,
  Deferred, Hybrid }` → `RenderGraph3D::new_with(format, size, technique,
  bloom)`; узлы gbuffer/lighting/forward добавляются по флагу,
  composite-шейдер смешивает по `mode` uniform (0/1/2), в forward-only
  пасс сам владеет depth, блум читает живую HDR-текстуру. Probe:
  deferred-only == legacy (0 отличий), forward-only: 137 164 px отличий,
  2 слота / 10,6 MB (−62%), свой блум активен; hybrid без регрессий.
  Тесты 30/30, quality PASS. Статус-описание: §9
  `docs/rendering/render-graph.md`.
- **R8.** Кластерное освещение + масштабируемые тени (решение
  2026-10-06). Цель — множество источников света **и** теней:
  до 4096 источников в сцене (storage-буфер вместо массива на 8 в
  uniform), до 128 на кластер, 32+ одновременных теней из атласа с
  бюджетом по важности, 4 каскада для солнца. Кластеры (3D-сетка
  16×9×24, отбор источников compute-пассом на GPU), а не тайлы — одна
  сетка обслуживает deferred, forward прозрачного и туман. Фазы:
  1 — свет в storage-буфер, 2 — сетка и GPU-отбор, 3 — шейдинг через
  кластеры, 4 — атлас теней с бюджетом и кэшем статики, 5 — CSM,
  6 — отладка (heatmap), метрики, бенч 1000 источников.
  **Статус 2026-12-22**: фазы 1–5 ✅ (1–3: #130, `renderer/clusters*`,
  флаг `RenderBackendConfig::clustered_lights`, off = бит-в-бит; 4:
  атлас теней #161; 5: CSM #121); фаза 6 в #306 — `ClusterHeat`,
  статистика кластеров неблокирующим readback'ом и бенч 1000 источников;
  вид тайлов атласа и 32 тени в бенче ещё ждут #161.
  Разбор, гейты и риски:
  [`docs/rendering/clustered-lighting.md`](docs/rendering/clustered-lighting.md).

### B2. Физика (`crates/physics`) — план работ

> **Статус п1/п2/контакты на 2026-09-03:** п1 incremental broadphase **✅ готов** (`UniformGrid::body_cells`/`prev_meta`, dirty-set, retained clean-clean, honest `BroadPhaseStats`, heuristic >50% → full rebuild); п2 narrow cache **✅ готов** (`NarrowCacheEntry`, `detect_collisions_into_with_cache`, первый substep, ±1e-4, fast-path >0.5 м/с, HashMap) + SAT cache **✅ готов, lock-free ✅ 2026-09-05** (общий `DashMap` для parallel+sequential, axis-only reuse + расширенный EPS ~1 мм/~0.26°; `perf_probe`: narrow −12…−18% на parallel-сценах, без регресса) (`SatCacheEntry`, `obb_sat_cached`/`box_manifold_cached`); **box↔capsule ✅** + fully analytic TOI ✅ (conservative advancement).

> Архитектура сверена с реальными исходниками **Box3D** (`github.com/erincatto/box3d`,
> soltimeer 3D-преемник Box2D, Catto, июнь 2026) и **Jolt** (`github.com/jrouwe/JoltPhysics`):
> multisolver = joint-солверы + широкий (SIMD) контактный солвер + manifold-солвер,
> стадии WarmStart→Solve→IntegratePositions→Relax→Restitution, warm starting,
> split impulse (velocity/position раздельно), constraint graph → острова + sleeping,
> speculative CCD, мягкие констрейнты.
> В текущем коде G1-G7 уже реализованы: orientation, manifolds, split impulse,
> islands/sleeping, joints, linear CCD/shapecast, CPU/SIMD/GPU paths. Следующий
> практический риск — масштабирование broadphase и оставшиеся ограничения G7;
> исторические описания стартового состояния ниже сохранены как хронология.
>
> Отдельная сверка broadphase с актуальными исходниками Box3D/Jolt показывает,
> что следующий риск — не только подбор `UniformGrid` cell size: зрелые
> реализации используют persistent proxies, fat AABB, static/dynamic layers и
> active/moved-body queries. Зафиксированные выводы и ссылки:
> [`docs/quality/broadphase-reference-2026-08-29.md`](docs/quality/broadphase-reference-2026-08-29.md).

| Этап | Что делаем | Основание (реальный код) | Статус |
|---|---|---|---|
| **G1** | **Ориентация + угловая динамика**: `RigidBody` с `orientation: Quat`, `angular_velocity`, инерцией (тензор), интеграция (semi-implicit Euler) + вращение; коллизия с учётом ориентации (sphere↔OBB, OBB↔OBB по SAT, капсула по оси тела) | Box3D `b3BodyState` (linear+angular velocity), Jolt `Body` (инерция) | ✅ Реализовано |
| **G2** | Контактные манифолды (несколько точек на пару) + кэш + warm starting. **G2a**: структуры (до 4 точек), OBB↔OBB vertex-face манифолд, солвер по точкам с warm-start кэшем импульсов. **G2b**: стабильность покоя — отдельная стадия WarmStart, накопление импульсов, внешние итерации по всем манифолдам, стабильный 4-точечный манифолд. | Box3D `b3ContactConstraintWide`/`ManifoldConstraint` (симметрический `cached_manifold`), Jolt `mContactPoints` | ✅ G2a+G2b реализованы |
| **G3** | Split impulse: раздельные velocity/position проходы + мягкие констрейнты (`b3MakeSoft`-аналог) | Box3D стадии `IntegrateVelocities`/`IntegratePositions`, `b3Softness`; Jolt `ContactConstraintPart` | ✅ Реализовано (остаток по стекам ≥4 закрыт в G4) |
| **G4** | Constraint graph → острова + sleeping (awake/static кэш). **+ Block solver (b2Solve22-аналог) для точек манифолда**: скалярный PGS + NGS расходится в rocking-моде на длинных цепочках (измерено в G3) — лечится одновременным решением связанных точек и островно-кохерентным sleep/wake (per-body sleeping уже есть из G3) | Box3D `b3ConstraintGraph`/`b3SolverSet`/`sleepVelocity`, Jolt islands | ✅ Реализовано |
| **G5** | Joints: ball (spherical), revolute; через под-солверы | Box3D `spherical_joint`/`revolute_joint`, Jolt `ConstraintPart/*` | ✅ Реализовано |
| **G6** | CCD (speculative контакты + TOI `b3SolveContinuous`) и честный `shapecast` | Box3D `B3_SPECULATIVE_DISTANCE`, `b3SolveContinuous` | ✅ Реализовано |
| **G7** | Производительность: wide/SIMD-контактный путь + параллельные таски (граф-раскраска, CAS-блоки). **GPU-перенос wide-контактного солвера через существующий `CommandSync.dispatch_gpu`** (паттерн «команды туда, где живут данные», AABB/контакты в residency `GpuOnly`) — осмысленно только после G4 (острова = единица независимого dispatch; sleeping сокращает сам объём работы). Требует осознанного решения про детерминизм: GPU float не даст bit-identical результатов CPU-пути (конфликт с Strong Confluence; варианты — GPU только для визуально-массовых тел или fixed-point) | Box3D `solver.h` (WideContact, per-block syncIndex, bepu-inspired) | ✅ CPU (острова+rayon, сон) + SIMD-wide (`wide.rs`) + GPU (`gpu.rs`, feature `gpu`). Детерминизм: CPU-путь остаётся Strong-Confluence; GPU — опт-ин, волны контактов (детерминирован между прогонами), не бит-идентичен CPU (документировано) |

**Качество на каждом этапе (обязательный гейт):** сценарии (стек из N бокстов стоит N сек без дрифта; сфера спокойно покоится; sleep/пробуждение корректны), proptest-инварианты (после settle нет проникновения; сохранение импульса; детерминизм `RAYON_NUM_THREADS=1` vs `=32`); fuzz (нет NaN/паник); mutants на солвер. Согласуется с философией Strong Confluence.

**G8 — single-platform детерминизм CPU+GPU (план, зафиксировано 2026-10-01, не начато):**
гарантия «тот же бинарник + то же железо + тот же драйвер/браузер → тот же
результат» при задействованных CPU и GPU одновременно, без потери перфа.
Кроссплатформенная бит-идентичность (один хэш на ARM и x86, единый `libm`,
запрет FMA/FTZ везде) сознательно НЕ требуется — это снимает самые дорогие
налоги. Условия: single-writer (батчи уже идут поверх disjoint bodies —
`gpu/si_batches.rs`, не сломать; никаких float-`atomicAdd` в одну точку),
роутинг CPU↔GPU — чистая функция состояния (острова + фиксированный порядок
combine, без тайминг-зависимых фолбэков «GPU не успел — досчитал CPU»),
фиксированная геометрия диспатчей, в сим-пути нет `HashMap`-итераций,
wall-clock и энтропии; CPU-сторона остаётся Strong-Confluence. Гейт:
N прогонов одного сценария с форсированным GPU-роутингом при
`RAYON_NUM_THREADS=1` vs `=N` — хэш состояния после K шагов обязан совпасть.
Не-цели: бит-идентичность CPU vs GPU на разных машинах, переживание
обновления драйвера, fixed-point (только если спайк покажет нужду).

**Логика порядка**: G1 (ориентация) — фундамент, без него невозможны ни joints, ни настоящие манифолды; G2-G3 — стабильность/качество; G4 — производительность; G5-G6 — поверхность; G7 — peak-производ.

**G1 (2026-08-07, реализовано; остатки дочищены в тот же день)**: добавлены `orientation: Quat`, `angular_velocity`, инерция (диагональный тензор через `Shape::inertia`), `torque`; полуимплицитная интеграция линейной + угловой динамики (вращение кватерниона через `from_scaled_axis`); коллизии с учётом ориентации: sphere↔OBB (в локальном фрейме), OBB↔OBB (полный SAT по 15 осям), капсула по оси тела, **sphere↔capsule**; resolve: угловой импульс (world-инерция через `mul_inv_inertia`) **и вращательная позиционная коррекция** (эффективная масса c rotation + slop/релаксация). **`shapecast` реализован** (консервативный свип пере-юзом узкой фазы, 64 шага). Тесты: 11 (к прежним +4 добавлены `sphere_capsule_collision`, `shapecast_hits_body`). **Остаток → G2**: пара box↔capsule (и капсула↔бокс) всё ещё `None`.

**G2b (2026-08-08, решён)**: бокс на статичном полу улетал (энергетическая инъекция, y≈1020 за 4 с). Оказалось три наложенных дефекта. (1) **Warm start без отдельной стадии**: кэшированный импульс никогда не применялся к скоростям, но прибавлялся к аккумулятору каждый проход — накопление росло бесконечно. Исправлено паттерном Box2D: стадия `WarmStart` (применить кэш один раз) + velocity solve с накоплением от уже применённого, 8 итераций, реституция как velocity bias (с порогом 1 м/с), накопленное трение с клампом ±µ·λn. (2) **Нестабильный манифолд**: углы обоих боксов давали до 8 кандидатов на 4 контактных зоны, дедуп по 3D-близости их не склеивал, набор точек мигал кадр к кадру — теперь dedup в касательной плоскости (4 стабильные точки), а warm-кэш хранит мировые координаты точек и матчится по близости (≤5 см, one-to-one), а не по индексу. (3) **Выпадение манифолда при микро-наклонах**: строгий тест «угол внутри бокса» (eps=1e-3) при наклоне ~0.002 рад отбрасывал все 8 углов → fallback в 1 центральную точку → бокс вставал на ребро и раскачивался; SAT при микро-наклонах выбирал шумные edge-edge оси. Исправлено: speculative margin (глубина до −0.01) + касательный slack 0.05 в генерации точек, face-preference (1e-3) в SAT — edge-ось побеждает только с заметным запасом. Также: внешние Гаусс-Зейдель итерации по всем манифолдам (раньше — вложенные per-manifold, стек не сходился), инвалидация warm-кэша при `remove_body` (swap_remove сдвигает индексы). Тесты: `box_rests_on_static_floor` разблокирован, добавлены `sphere_rests_on_static_floor` и `two_box_stack_stays_stable` (стек 2 боксов стоит 5 с без дрифта). 15/15, clippy/fmt чисто. Осталось: box↔capsule → G2c.

**G3 (2026-08-08, 🟡 реализовано с остатком)**: split impulse по мотивам Box3D-стадий `Solve`/`IntegratePositions`. Сделано: (1) **Якорный NGS**: позиционный проход хранит body-frame якоря (la/lb) и глубину на момент детекции (pen0) по каждой точке и итерируемо (4 прохода, β=0.2, slop 0.02, cap 0.25) перемеряет ЖИВОЕ separation — коррекции распределяются по всему набору манифолдов, а не одноразовыми толчками; `make_soft(k,cfm)` оставлен как точка расширения, но для контактов CFM=0 — мягкость позиционного прохода сама оказалась резонатором (измерено бисекцией). (2) **Реституция вынесена в одноразовую стадию** (аналог `b3SolverStage_Restitution`): bias = −e·vn0 только на первом подшаге шага, только для НЕсматченных точек, vn0 < −1.0, pen0 ≤ 0.05; импульс не накапливается и не warm-стартится — persistent-контакт никогда не ре-реституирует (иначе NGS подпитывает отскок — накачка). (3) **Кап warm-импульса**: `min(warm, −vn_pre/k_eff)` — устаревший кэшированный импульс в разделяющийся контакт был чистой инъекцией энергии 480 раз/с. (4) **Трение в фиксированном касательном базисе** (t1,t2 от нормали, круговой кламп к µ·λn) — пересчёт касательной по мгновенной скорости проскальзывания «гулял» и водил стеки вбок. (5) **SAT-антиблик**: порог вырождения edge-edge осей 1e-6→1e-3 (при 1e-6 f32-шум давал ложный вердикт «separated» на микро-наклонах — манифолд мигал на 1 подшаг, warm-кэш сбрасывался, тело в свободном падении набирало −0.02 м/с за цикл — тихая накачка), плюс спекулятивный запас 2e-3 на вердикт разделения. (6) **8 подшагов** (было 4) — удар наклонного бокса о ребро со скалярным PGS не сходился (λ≈11.7 при норме ~0.1 концентрировался на одной точке и раскручивал тело до w≈400); на 8 подшагах бокс ложится плашмя идеально. (7) **Sleeping (перенесён из G4)**: тело со скоростями < 0.15 м/с и < 0.15 рад/с в течение 0.5 с засыпает (пропуск интеграции и контактной работы), будится контактом с бодрствующим телом. Это штатный ответ Jolt/Box3D на микроджиттер покоящихся стеков — у нас тоже сработал: `two_box_stack` зелёный. Тесты: 16 passed + `tilted_box_falls_flat` (бокс под 20° ложится плашмя) + `two_box_stack_stays_stable`; clippy/fmt чисто. **Остаток → G4**: `four_box_stack_stays_stable` помечен `#[ignore]` — в цепочках ≥3 контактов скалярный PGS + NGS расходится в rocking-моде (показано: без NGS накачки нет, демпфирование β/warm/CFM не лечит, e=0 ограничивает амплитуду ~0.05) — нужен block solver по точкам манифолда и островно-кохерентный sleep/wake.

**G4 (2026-08-09, реализовано)**: constraint graph + острова + block solver. Сделано: (1) **Block solver нормалей** (аналог b2Solve22 из Box2D/box3D-подхода «решай связанные точки вместе»): для манифолда с ≥2 точками собирается K-матрица манифолда (`inv_mass` + угловые члены через `mul_inv_inertia`) и решается точный LCP перебором активных множеств по убыванию размера (маски до 2^count, K_S·acc'_S = −vn_S + K_{S,all}·acc, валидность: acc' ≥ 0 на активных, vn' ≥ 0 на неактивных); системы ≤4×4 — Гаусс с частичным пивотом (`solve_small`, None при сингулярности < 1e-12), при отказе — fallback в скалярный PGS. Это убило взрывную накачку 4-стека: раньше точечный PGS по очереди качал энергию между 4 точками опоры (rocking-мода), теперь они сходятся совместно. (2) **Острова**: union-find по dynamic-dynamic контактам последнего подшага (`island: Vec<u32>`, статика = u32::MAX). Ключевой инвариант — **заморозка спящих островов**: пары с обоими asleep и одинаковым старым island union'ятся принудительно, иначе блик детекции на 1 подшаг растворял остров и будил его по частям. (3) **Островно-кохерентный sleep/wake**: остров засыпает, только когда ВСЕ бодрствующие члены < 0.15 м/с и < 0.15 рад/с в течение 0.5 с (засыпание обнуляет скорости); `wake_island` будит целиком. (4) **Фикс пробуждения от статики**: спящие пары (и пары с не-dynamic) пропускаются в солвере, `wake_island` вызывается только от бодрствующего DYNAMIC партнёра — до фикса пол «будил» спящие тела каждый подшаг и солвер крутил импульсы в спящее тело («спит со скоростью −0.226»). (5) **12 подшагов** (было 8) — дожало остаточный limit-cycle джиттер верха 4-стека (|v| ≈ 0.16 держал остров над порогом сна; на 12 подшагах стек успокаивается под гейт < 0.08). Тесты: `four_box_stack_stays_stable` разблокирован и зелёный (300 кадров, высоты и дрифт в допусках), 17/17, clippy/fmt чисто. Остаток: islands пока используются для sleep/wake, но не для параллелизации солвера (per-island dispatch) — это материал G7 (вместе с GPU-переносом wide-контактного пути через `CommandSync.dispatch_gpu`).

**G5 (2026-08-15, реализовано)**: joints (ball/revolute) через под-солверы. Сделано: (1) **API**: `JointKind::{Ball, Revolute}` (новый модуль `joint.rs`), `add_joint(body_a, body_b, kind) -> Option<JointHandle>` (отклоняет self-joint и невалидные хендлы, нормализует оси шарнира на создании, будит спящий остров), `remove_joint`; методы добавлены в трейт `PhysicsEngine`. (2) **Ball joint**: 3 линейных equality-констрейнта по мировым осям на якорях (point-to-point, аналог `b3SphericalJoint`): velocity-проход с накоплением без клампа (equality), позиционный проход — Baumgarte β=0.2 с cap 0.25, общий с контактами. (3) **Revolute**: ball + 2 угловых equality-констрейнта по осям ⊥ шарниру (t1/t2 от мировой оси тела A, пересчёт каждую итерацию); вращение вокруг оси свободно. (4) **Warm start** из аккумуляторов прошлого подшага (тот же паттерн, что контактный кэш G2b) — и линейный, и угловой. (5) **Джойнты — рёбра constraint graph**: входят в union-find островов (jointed-пара спит и будится вместе), `remove_body` дропает зависимые джойнты и ремапит индексы swap_remove. (6) Джойнт-солвер чередуется с контактным на гранулярности подшага (12 подшагов ≈ 720 Гц); истинный per-iteration interleaving контактов и джойнтов — осознанно отложен. **Найдены и исправлены два бага**: (а) **латентный баг G1 в `mul_inv_inertia`**: тензор применялся как Rᵀ·v·I⁻¹ без обратного поворота R — правильно I⁻¹_world = R·I⁻¹_body·Rᵀ; был невидим, потому что все тесты до G5 использовали изотропную инерцию (кубы/сферы: I = c·E инвариантно к повороту), а revolute-рукоятка 0.1×2×0.1 анизотропна — баг давал нестабильность вплоть до NaN; (б) **знак позиционной угловой коррекции**: δ, выравнивающий wb на wa, равен −(wa×wb), а не +(wa×wb) (тройное произведение: (wa×wb)×wb = wb·cosθ − wa) — с неверным знаком коррекция превращалась в экспоненциальную накачку (~180° за 300 кадров). Тесты: +4 (`ball_joint_pendulum_holds_anchor` — маятник качается, якорь не расходится > 0.05; `ball_joint_chain_hangs` — цепь из 3 звеньев висит; `revolute_hinge_rotates_about_axis_only` — шарнир вращается о Z, наклон по X/Y < ~1°, якорь на месте; `remove_body_drops_dependent_joints`). 21/21, clippy/fmt чисто. Остаток → G5b (не в плане, по потребности): лимиты/мотор шарнира (`b3RevoluteJoint` limit/motor), per-iteration interleaving с контактами, мягкость джойнтов через `make_soft`.


**G6 (2026-08-15, реализовано)**: CCD (speculative контакты + TOI) и честный `shapecast`. Сделано: (1) **Модуль `distance.rs`**: точные аналитические расстояния между всеми парами фигур (сфера/бокс/капсула) — сознательно НЕ GJK: у нас всего 3 типа фигур, а для OBB точное расстояние получается перебором фич (16 vertex-face + 144 edge-edge кандидата) без итераций и без проблем сходимости GJK на гранях. (2) **`shapecast` через conservative advancement** (`cast_shape`): итеративный свип по точному расстоянию (TOUCH=1e-3, до 24 итераций, ход = dist − TOUCH/2), туннель-фри для стен любой толщины; `CastHit.t` — АБСОЛЮТНАЯ дистанция вдоль свипа, не фракция (путаница фракция/абсолют уже дала один красный тест). (3) **Speculative контакты** (аналог `B3_SPECULATIVE_DISTANCE`): всем функциям узкой фазы добавлен параметр `margin` (per-pair = SPEC_BASE 0.05 + rel_speed·sub_dt), penetration больше не клампится к ≥0 (отрицательная = зазор); `SweepAndPrune::update` строит swept AABB для dynamic тел + инфляцию всех AABB на 0.025; в солвере у точек с зазором velocity-target = pen0/sub_dt (импульс ровно на «долететь до касания за подшаг», не больше — и в скалярном пути, и в block solver, и в warm-cap), реституция пропускает speculative-точки, которые в этом подшаге не долетят. (4) **TOI-проход `solve_continuous`** (линейный аналог `b3SolveContinuous`): тело с предсказанным смещением за подшаг > половины минимального размера кастится вдоль смещения и клампится к первому удару (отступ 1e-3), скорость корректируется (отскок при |vn| > 1 с min-реституцией пары, иначе гашение нормальной составляющей), тело помечается и не интегрируется повторно. Угловой свип в касте не учитывается (linear cast) — осознанный остаток. (5) **Перестройка стадий в порядок Box3D `IntegrateVelocities → Solve → IntegratePositions`** — ключевой структурный фикс этапа: раньше `step()` двигал тела и только потом решал констрейнты, т.е. каждый подшаг был «свободное падение → неупругий снап обратно», что при гравитации квадратично съедало энергию (измерено на маятнике); теперь гравитация гасится контактным импульсом ДО движения позиций, покой не «дышит», а джойнт-маятник держит энергию с точностью < 0.5% за 5 с (было: потеря ~87% за период). `integrate` разбит на `integrate_velocities`/`integrate_positions`, `solve_joints` — на velocity/position стадии, контактный солвер — на `solve_contacts_velocity` (возвращает per-manifold state) + `solve_contacts_position` (NGS после движения). (6) **Jointed-пары не коллидируют** (`joint_pairs: HashSet`, фильтр перед узкой фазой; Box2D `collide_connected = false` по умолчанию): палка шарнира на тангенциальном качании законно заметает углы внутрь корпуса опоры — без фильтра контактное трение работало фантомным тормом (это и была причина затухания маятника 2.5×/период, а не сам солвер); `remove_joint`/`remove_body` корректно обновляют набор пар. Тесты: +3 (`fast_sphere_does_not_tunnel` — сфера r=0.1 на −80 м/с против плиты 0.1 м: смещение/подшаг 0.111 > толщины, без CCD проходила насквозь, теперь садится на плиту; `shapecast_exact_hit_distance` — аналитическая дистанция 3.5 ± 1e-2; `shapecast_thin_wall_no_tunnel` — стена 4 см насквозь, хит на 1.88 ± 1e-2), `revolute_hinge_rotates_about_axis_only` сделан фазо-устойчивым (экстремумы качания вместо финального кадра) и заодно исправлена геометрия якоря (ошибка 1.0 м маскировала затухание до G6). 24/24, clippy/fmt чисто. Остатки: реституция в TOI упрощена (одноразовая, без учёта касательной); joints/contacts чередуются на гранулярности подшага, не per-iteration; angular sweep не учитывается.

**G7 (2026-08-16, полностью):** производительность.
- **CPU-часть**: замеры, фиксы сна, per-island параллельный солвер (rayon), детерминизм (25/25 тестов) — реализовано ранее (2026-08-15).
- **SIMD-wide контактный путь** (2026-08-16): `WideBatch` — SoA-пакет из ≤4 single-point контактов с дизъюнктными телами, решаемых лейнами в порядке глобального GS. Прекомпьютинг K⁻¹, матриц инерции, факторов применения; каждая лейна — скалярное арифметическое выражение, идентичное скалярному пути в пределах ±1 ulp (матричная инерция вместо кватернионных вращений). Встраивание: `build_solver_steps(bodies, manifolds, states) → Vec<SolverStep>` — жадная упаковка последовательных контактов с непересекающимися телами в батчи по 4; шаги исполняются в исходном порядке манифолдов. Реституция: `WideBatch::solve_restitution()` — одноразовый поститерационный пасс на тех же лейнах. Config: `set_wide_solver(bool)` (default true); отключение возвращает чистый скалярный путь для бит-точного воспроизведения. Бенчмарк: `cargo bench -p ornis-physics` на сцене spheres_grid (оценка SPEEDUP wide vs scalar). Тесты: `wide_batch_matches_scalar_single_point` (две независимые пары, точность 1e-4), `batch_groups_disjoint_consecutive_contacts`.
- **GPU-перенос wide-контактного солвера** (2026-08-16, обновлён 2026-08-17): модуль `gpu.rs` (`#[cfg(feature = "gpu")]`). Compute шейдер (4 лейны/workgroup, один батч/диспатч): нормальный + фрикционный импульс, реституция. Шейдер **написан на Rust**: `#[gpu_pipeline(...)]` генерирует WGSL из тела Rust-функции (bindings/builtins/workgroup size — в атрибутах макроса), `#[derive(WgslStruct)]` генерирует WGSL-структуры из Rust-раскладок и compile-time ассертит `offset_of!`/`size_of` против правил WGSL — рукописного WGSL в физике больше нет (идея №4 «CPU↔GPU из одного Rust-кода»). Заодно исправлены расхождения раскладок, накопленные при ручной синхронизации: явный паддинг после `vec3` (WGSL выравнивает `vec3<f32>` на 16 байт) и страйды буферов из `size_of::<T>()` вместо устаревшей константы 2144. `WgpuContactSolver` — wgpu-буферы (body state 32 байта/тело, batch 1248 байт/батч), пайплайн, `upload/download/solve` методы. Пэкер `pack_single_point_batches` — CPU-side упаковка состояний в GPU-батчи (та же стратегия дизъюнктных тел). Интеграция через `solve_contacts_velocity_gpu` (гибрид: single-point → GPU волнами, multi-point → CPU острова; не бит-идентичен CPU). Аттач: `BuiltinPhysicsEngine::set_gpu_solver(solver)`. Детерминизм: GPU-путь не бит-идентичен CPU (разные ассоциации fma/rounding); документировано. Тесты: `gpu_pack_produces_disjoint_batches` (чистый CPU), валидация сгенерированного WGSL через naga (без устройства), `gpu_solver_single_contact_matches_analytic` и `gpu_solver_tracks_cpu_engine` (прогон на реальном адаптере; на CI — mesa/lavapipe, без адаптера — skip). Зависимости: wgpu, bytemuck (feature gate `gpu`), ornis-macros; dev: naga, pollster. `cargo test -p ornis-physics --features gpu` + clippy — отдельные стадии гейта `cargo xtask quality`. Обновление 2026-09-19/20 (`5c0e0c8`, `a688fda`): `WgpuContactSolver` → `GpuSequentialImpulse`, модуль `gpu.rs` → `gpu/{mod,si_batches,avbd}`, изотропная SI-строка — `contact_math.rs` (единый источник CPU/GPU, тест `gpu_contact_row` — побитовое согласие по slip); аттач — `SequentialImpulseEngine::set_gpu_solver` (до 2026-09-19 — `BuiltinPhysicsEngine`). **2026-12-21 (issue #286):** GPU SI-стабильность: контакты упакованы в волны (в волне тела попарно дизъюнктны; ядро читает `batch_base` из uniform, таблица параметров режется на чанки по `PARAMS_CAP`), волны диспатчатся по порядку — детерминированный блочный Gauss-Seidel без гонок между workgroup'ами; `solve_contacts_velocity_gpu` готовит только single-point состояния (один warm start), применяет tall-stack full-support по компоненте связности и отдаёт solved states в position-стадию. Apple M1, 600 шагов: 8×20 mean y 9.4971 против CPU 9.4986 (было −38.91, дрейф 375.9), 8×4 1.4999 против 1.4890 (было 1.29–1.45 при дрейфе 1.1 и один обвал). Бенч `gpu_si_trajectory` проверяет parity и бит-идентичность timed-прогонов; тест `gpu_si_stacks_are_deterministic_and_track_cpu`.
- **Gather/scatter**: инструкции `Vec::with_capacity` добавлены; пулинг аллокаций не реализован (тривиально, даёт <1% прироста).
- **High-stack rocking** (качество, не производительность): 32-стек из PLAN-сцены (pitch 0.82, дефолтные материалы) на aarch64-macOS засыпает целиком к шагу ~66 и держится 1200 шагов, но это край хаотической границы: сдвиг одного бокса на 1e-7 м переводит прогон в разлёт (max |v| ≈ 48 м/с), а x86_64-Linux CI на том же коммите не засыпает за 240 шагов. Поэтому регрессионный тест `tall_stack_32_sleeps_as_one_island_and_stays_asleep` (#454) пиннит устойчивую к ulp-возмущениям позу (перекрытие 1 см, pitch 0.79): сон к шагу 38 при возмущении до 1e-3 м. Остаток того же класса: 32 @0.81 `restitution=0` и 128 @0.82 (дефолт) расходятся (max |v| ≈ 63/67 м/с). Модельная оценка: GS по цепочке из N тел сходится O(N²) (радиус ≈ cos(π/(N+1)); N=32 ≈ 0.9955, т.е. 21 свип снимает ~9% скорости падающего блока — измерено pre/post по уровням), а стек-путь даёт O(N) свипов с капом 3×base. Поднятие velocity-бюджета возвращает сон (32 → 45 свипов, 128 → ~93): настоящее лечение — chain-aware решатель (прямой тридиагональный/multigrid), а не рост итераций; отдельная задача.
- **Извлечение хелперов**: `build_manifold_state` (единый преамбул), `partition_into_islands`, `dispatch_islands_velocity` — переиспользуются CPU и GPU путём. Итог: 25 тестов, clippy/fmt/AST проверено (в среде без Rust toolchain — код написан, полная компиляция при следующем `cargo test -p ornis-physics`).

**Physics API follow-up (2026-08-28):** `RigidBody` теперь имеет
взаимную фильтрацию `collision_layer`/`collision_mask`; broadphase,
narrowphase и linear CCD не создают пары для несовместимых фильтров.
Triggers имеют `Entered`/`Exited` events и не применяют solver/CCD impulses.
Raycast теперь использует точные sphere/OBB/capsule intersections с
корректными surface normals. Angular CCD получил bounded sweep по углу для
box/capsule с binary search первого sampled impact; fully analytic
swept-volume TOI остаётся дальнейшим улучшением.

**Broadphase decision boundary (2026-08-28):** текущий Sweep-and-Prune
остаётся default baseline/fallback. В коде появился opt-in
`BroadPhaseKind::UniformGrid`: deterministic grid candidate pairs,
static/dynamic cell decomposition, large-body escape path и layer/mask
filtering до narrowphase. Dynamic AABB tree остаётся вторым кандидатом для
sparse/heterogeneous worlds. Production default откладывается до матрицы
1k/10k/100k тел, giant floor/tiled floor, sparse world, dense islands и
worst-case broadphase.

**Exploratory benchmark (2026-08-28):** workflow run `33194136814`
(head `4fa10c0813f264d9df7c1b1d66002297ea9c5d28`) показал, что UniformGrid
и Sweep-and-Prune практически равны на 1k тел (1.4075 vs 1.4029 µs), но на
10k tiled-floor тел UniformGrid быстрее примерно в 3.87 раза (288.58 ms vs
1.1167 s). CPU/runner metadata и `rustc` version в raw log отсутствуют; 10k
использовал 10 samples и дал warning о длительном сборе, поэтому результат
фиксируется как направляющий, не как полный baseline. GPU path в этом
прогоне не участвовал. Абсолютные 288.58 ms всё ещё не соответствуют
real-time бюджету 16.7 ms.

**Диагностический benchmark-срез:** benchmark печатает `BroadPhaseStats`
(body count, raw pair tests, layer/mask rejections, static-static skips,
AABB rejections, unique candidates, occupied grid cells и large bodies) и
сравнивает UniformGrid с cell size 1.0/2.0/4.0/8.0/16.0. Это даёт
candidate-pair breakdown; отдельный timing broadphase против solver и 100k
probe для обоих backend'ов ещё впереди. UniformGrid пока остаётся opt-in
provisional candidate, а Sweep-and-Prune — default до этих измерений.

**Cell-size follow-up (2026-08-29):** workflow run `33240643444` на head
`7504d9bbe2b4d75fecb52efd14784f4aac2fdbd4` был остановлен общим лимитом job
в 60 минут, но присланный benchmark output содержит измерения всех шести
конфигураций. На 10k тел: SAP — `1.1130 s`, grid 1.0 — `469.99 ms`, grid
2.0 — `271.36 ms`, grid 4.0 — `196.69 ms`, grid 8.0 — `180.00 ms`, grid
16.0 — `198.59 ms`. `cell_size = 8.0` — лучший проверенный вариант,
примерно 6.18x быстрее SAP и на 8.5% быстрее `4.0`; `16.0` на 10.3%
медленнее `8.0`. На 1k все варианты остаются в пределах шума. Runner
metadata отсутствуют; targeted 100k Grid 8.0 уже измерен, но SAP на том же
probe ещё не запускался, поэтому production default не переключается.

Текущий результат меняет provisional tuning conclusion: для tiled-floor
сцены лучший проверенный cell size — `8.0`, но это end-to-end `step` время,
а не изолированный broadphase timing. Grid по-прежнему создаёт `14161`
candidate pairs против `11781` у SAP на 10k. Targeted 100k probes
`33245718111` (Grid 8.0) и `33251548032` (SAP) сравнили оба backend: около
`8.02 s/step` против `79.49 s/step` в steady state; на первом SAP step было
`5417936560` raw pair tests против `2349246` у Grid. Оба запуска используют
отдельные runner'ы и свежую 100k сцену, поэтому это exploratory comparison.
Далее нужны timing breakdown broadphase/narrowphase/solver и persistent
`DynamicAabbTree`; adaptive cell size пока не реализован.

**Этап B — 2026-09-01 (perf_probe, Apple M1, --release):** broadphase
**1×/кадр** (swept `dt`, клон `broad_active`) + per-body required
substeps **[4..12]** = `ceil(|v|*dt/1/240)` с порогом `max-min>=4` и
pre-filter до SAT через `scratch_pairs`; no-alloc scratch
(`UniformGrid::scratch_pairs`, `Engine::scratch_manifolds/pairs/clamped/parent`,
`detect_collisions_into`), narrow параллельно (rayon `>256` пар).
**tiled 10k: 103.4 → 15.82 мс** (broad 4.86 / narrow 8.01 / solver 2.95,
**63 FPS**), **solver_bench: 74 → 17.07 мс** (−77% от 180 мс baseline),
**many_islands 16.33 мс (61.2 FPS)**, **hetero 16.33 мс**,
**islands_grid 2.81 мс (355 FPS)**, **contact_cluster 3.16 мс (316 FPS)**,
**big_stack 925 FPS**, шум **±1.5 мс**. Бюджет **60 FPS (16.7 мс) достигнут**.
Далее: **п1 incremental broadphase ✅ готов** (2026-09-01: `body_cells`/`prev_meta`, dirty-set, retained clean-clean, heuristic >50% → full rebuild, honest stats; 4.8→~1 мс ожидание), **п2 narrow cache ✅** (2026-09-01: `NarrowCacheEntry` + `detect_collisions_into_with_cache`, первый substep, ±1e-4, fast-path >0.5 м/с bypass) + **SAT cache ✅ 2026-09-03 (16-шард `Vec<Mutex>` try_lock-only, sequential+parallel, 8→2 без регресса 9→89 мс, `obb_sat_cached`/`box_manifold_cached` + par_iter)** к цели **~10 мс / 100 FPS**; **GPU solver 2.9 мс — не бутылка, отложен**. **box↔capsule ✅ 2026-09-01** (оба narrowphase-пути через `box_vs_capsule` + `distance::shape_distance`, analytic TOI `cast_shape` conservative advancement).

**Модульные солверы, Genesis-стиль (2026-09-11, план):** три уровня, каждый —
самостоятельный выигрыш. Референс: Genesis multi-solver (`Simulator` +
`Solver`-подклассы + coupler'ы обмена контактами/силами); наш шов —
`PhysicsEngine`-трейт (та же D1-философия, что `ScriptEngine`/`RenderBackend`).
Кандидат на второй солвер — официальный AVBD (`savant117/avbd-demo3d`, MIT,
Giles SIGGRAPH'25): rigid 6-DOF, per-body 3×3+3×3+cross LDL, primal/dual-цикл,
10 итераций на dt=1/60, warmstart penalty+lambda. Зафиксированные рамки из
обсуждения: детерминизм — только единая математика (shared deterministic
CPU/GPU-код невозможен, authoritative — CPU Strong-Confluence); оркестратор —
мультипликатор, не источник скорости (выигрыш меряем на связках
«солвер+сцена», coupling уже экономии).

- **M0 — CPU-спайк AVBD (предусловие, без DSL-работ):** портировать ядро
  `step()` (сборка 6×6 → LDL → dual-update) на наши тела, прогнать стеки
  против SI: итерации до покоя, стабильность, время. Гейт: отчёт спайка;
  дальше — только если выигрыш (стабильность или итерации/сабстепы).
  ✅ **2026-09-11 — VALIDATED** (`spikes/001-avbd-stack`, код
  `crates/physics/examples/avbd_spike.rs`, throwaway): стек 4 боксов стоит
  300 шагов в SI-гейтах (высоты ±6мм против ±25мм у SI, дрейф 0,
  покой на 11-м шаге); формулировка сверена с официальными
  `solver.cpp`/`manifold.cpp`/`maths.h`. Уроки: dual-правила только портом
  (live-gap + рампинг ×2 дают coupling-неустойчивость); нижний якорь —
  материальный с момента детекции (rB), иначе накачка энергии; порядок
  sweep не влияет. M1 разблокирован.
- **M1 — Engine-level (дешево):** `AvbdEngine: PhysicsEngine` — второй impl
  трейта; обобщения трейта по мере упора непохожей реализации; проверка шва
  «правилом трёх» (прецедент Rhai/Rune/Python). Гейт: quality-гейт целиком +
  Strong-Confluence (1-vs-32) для AVBD CPU-пути + снапшот AVBD-сцен.
  ✅ **2026-09-12 — DONE** (`crates/physics/src/avbd.rs`, тесты
  `crates/physics/tests/avbd_engine.rs` 10/10, clippy `-D warnings` чист,
  physics-сьют 217+10+14 зелёный): обобщений трейта НЕ потребовалось — шов
  держит непохожую реализацию as-is. Стек 4 боксов, маятник Ball, hinge
  Revolute, триггеры enter/exit, contact begin/end/hit, raycast-паритет с
  builtin, run-to-run детерминизм. По дороге дословно портированы: exact
  quat-операторы (`normalize(q+quat(w)*q/2)`, `2*(q*q0^-1).xyz` —
  линеаризации дестабилизируют рычаги), geometric stiffness джойнтов (без
  него spin-up через длинные рычаги), stick-gated anchor refresh, персистентные
 нормали/пары, reverse sweep. M1 gaps закрыты в M2 (2026-09-15, см. ниже):
 sphere-stacking держит 6 сфер без rolling multi-point, fracture на уровне
 Engine, island-wake propagation через живые пары, deep-catch до ~10 м/с
 одиночных ударов, angular CCD закрыт замером. Закрыто после M1: SolverKind/Engine-оркестратор (переключение SequentialImpulse↔AVBD (до 2026-09-19 — builtin↔AVBD) с миграцией
 тел/джойнтов 1:1, рантайм держит Engine; миграция пробуждает — warm-start
 не мигрирует), Prismatic/Fixed/Distance + limits/motors, Wheel (пружина
 подвески + spin-мотор, rigid-degrade), Gear (позиционный ряд, ближе к
 Box2D чем velocity-only у builtin), SixDof (per-axis
 free/locked/limited), sleep (per-body, builtin-паритет 0.15 м/с + 0.5 c,
 пробуждение impact-gated 0.5 м/с / 1 см overlap), substeps
 (fixed-step аккумулятор: произвольный host dt → точные шаги 1/60 с, кап
 4 шага против spiral of death), linear TOI (`cast_shape`-clamp +
 one-shot bounce, jointed-партнёры исключены), sphere-tower
 (corrupted 3-stack + dimple pocket держат на паритете с builtin),
 анизотропный/rolling/torsion friction, exact-exp quat. Урок: pre-touch полоса пар (точки до `GEN_MARGIN`)
  load-bearing для быстрых ударов (frozen-anchor C + ramp = projection
  catch); гейтить создание/огонь по касанию нельзя (туннель + регрессии).
  Strong-Confluence 1-vs-32 для
  AVBD: N/A в M1 (путь single-thread, rayon нет — детерминирован
  конструктивно + run-to-run тест; харнесс `confluence_tests.rs` — про
  ECS-параллелизм; вернёмся в M2 с параллельным broadphase/sweep).
  ✅ **2026-09-15 — снапшот AVBD-сцен закрыт**
  (`crates/physics/tests/avbd_engine.rs::avbd_snapshot_matches_canonical`,
  канон `tests/data/avbd_snapshot.hex`, сгенерирован на ARM64): та же
  гетерогенная сцена 1:1, что builtin `determinism_snapshot_scene` (пол,
  стек 4, сфера, быстрый бокс, маятник Ball), 120 шагов, побитовое
  сравнение полных состояний (pos/quat/vel/angvel); ре-baseline только
  через ignored `avbd_snapshot_regenerate`. В тот же день ре-baseline
  под намеренные изменения солвера (prismatic-assign, separated-damper,
  SAT-signed gap, sleep-support, wake-propagation, imminence-gate,
  параллельный discovery): стек sub-mm, сфера медленнее сеттлится
  (транзиент, сходимость доказана до 1200 шагов), fast-box/маятник
  побитово те же. ✅ Strong-Confluence 1-vs-32 закрыт
  (`avbd_confluence_one_vs_many_threads`: 268 тел, discovery на rayon-пуле,
  sweep однопоточный Gauss-Seidel — бит-идентично).
- **M2 — Intra-engine (средне) → M3:** интерфейс constraint-солвера внутри
  builtin (SI vs AVBD-primal/dual) отложен; вместо него запинен
  Engine-level паритет (`solver_kind.rs::engine_kinds_agree_on_drop_settle`:
  оба оркестрированных солвера сеттлят одну сцену в те же позы покоя;
  толерантность поведенческая, не побитовая — реализации различаются
  конструктивно). GPU-предусловия AVBD закрыты (M2): `Mat3` в `ShaderType`
  (`mat3x3<f32>`, `Mat3::from_cols`, `IDENTITY`/`ZERO`), локальные
  фикс-массивы (включая вложенные под гессиан; эффектные repeat громко),
  `helpers(...)` в `#[gpu_pipeline]` (стыковка `wgsl_source()` впереди
  entry). Пины: `macros/tests/compute_dsl.rs` (6, вкл. naga-валидацию LDL
  3x3), юниты парсинга `helpers`, physics `helpers_stitch_ahead_of_main_and_validate`
  (gpu-фича; локально не линкуется — OOM на 16 ГБ даже с debuginfo=0,
  покроется в CI quality-гейтом `cargo test -p ornis-physics --features gpu`;
  shapes сверены с исходниками и call sites в том же файле, трансляция —
  через `compute_dsl.rs`).
- **M2-остатки AVBD закрыты 2026-09-15:** prismatic limit-chase (assign
  вместо accumulate, 3000 шагов); separated-damper + SAT-signed gap +
  swept creation + sleep-support (hover/bulldozer/deepcatch до ~10 м/с
  одиночных ударов); wake propagation через живые пары (1 см backstop);
  driver baseline для кинематики; imminence-gate (nearpass
  ballistic-exact); angular CCD закрыт замером (туннеля нет до 60 рад/с,
  свип не понадобился); tall tower — 6 сфер drop-settle держит
  (`avbd_tall_tower_drop_settle_holds`, rolling multi-point не понадобился);
  fracture на уровне Engine через contact events (оба солвера,
  `tests/fracture.rs`). ✅ Второй удар после баунса закрыт (пины
  `avbd_bounced_retouch_catches_at_offset`, gear без регрессии):
  бисекция показала, что дело не в скорости, а в латеральном смещении —
  общий мидпоинт центров уходил с контактного патча и гейтил истинные
  углы малого тела в 1.5 м (одно-точечный кетч, туннель), тогда как
  центрированный близнец держал; починка — per-body центры патча
  (каждый гейтит вокруг проекции своего центра; общий мидпоинт оставлен
  только для центральной точки — центроид admitted-множества унаследовал
  его фликер и качал стеки, абляция). По дороге пойманы два настоящих
  класса: (1) no-collide для pin-джойнтов (паритет builtin `joint_pairs`:
  Ball/Revolute/Prismatic/Distance/Wheel; hinge-pin проходит сквозь
  маунт — трение там phantom brake, душило мотор через gear 2:1;
  Fixed/SixDof исключены — их тесты хоронят боксы по построению, а
  джойнт-ряды одни сборку не держат: там контакт структурен);
  (2) вырожденные нормали глубоко закопанных witness'ов (+X на
  top-face перекрытии) — фикс через снап к центрам ОТВЕРГНУТ абляцией
  (ломает покоящиеся сферы), no-collide уже обезвреживает этот класс.
  Снапшот-бит побитово тот же (re-baseline не понадобился —
  доказательство хирургичности).
- **M3 — Multi-solver в одной сцене (дорого):** аналог `Simulator` — общий
  реестр тел + coupling между движками; роутинг по образцу
  `BroadPhaseKind::Auto` (analytic + гистерезис, без трешинга миграций).
  Hard parts: владение телами движками (хендлы, удаление рвёт джойнты),
  общая детекция коллизий между движками, налог coupling в метрике.
  Детерминизм — канонический порядок склейки, как в scheduler narrowphase.
  **Дизайн 2026-09-16 (спайки 001–004, `spikes/`):** роутинг по ОСТРОВАМ,
  а не по телам — контактная компонента всегда шагает в одном солвере,
  cross-пар нет как класса (001 доказал, что staggered kinematic-зеркала
  бульдозят: тихий side-eject; односторонний coupling без переноса веса).
  Фиксированный глобальный реестр (стабильные хендлы, Newton-style
  global↔local), миграция rebuild-ом из снапшота с восстановлением
  mass model (зомби-правило: спящий снапшот несёт inv_mass=0; M2
  `bodies_snapshot` это уже делает), статика живёт в обоих движках
  нативно, джойнты пинят остров (концы всегда в одном солвере —
  cross-joint rows не нужны), гистерезис unanimous-calm→SequentialImpulse /
  immediate-wake→AVBD (003: 19 rebuild за 900 шагов/10 циклов, треша
  нет), покой инвариантен к начальному роутингу (004). Host-правки в
  спящий движок виснут (нужен явный wake-трек в `Engine::step`).
   Налог coupling — счётчик миграций + per-solver тайминги в метрику.
   Вне скоупа v1: cross-solver joints, разные частоты сабстепов,
   O(n²) cross-AABB для больших сцен (v1 наивно, только cross-пары).
   ✅ **DONE 2026-09-16/17** (`cff2a11` — M3 Islands routing на `Engine`,
   оба солвера live; hardening PR #12 — inertia ×4, signed overlap,
   angular frames, `row_live(c,f)`, `diff.dot(*e)`; тесты `solver_split` /
   `solver_lifecycle` / `solver_split_invariants`). Обновление 2026-09-19/20:
   солверы переименованы (`SequentialImpulseEngine`/`GpuSequentialImpulse`/
   `SolverKind::SequentialImpulse`, `5c0e0c8`), физика разложена в
   `sequential_impulse/`|`avbd/`|`gpu/`|`collision/` + `tests/` без смены
   поведения (`a38e51a`, `2da8568`, `a688fda`), диета сьютов −41%
   (`b603224`).    Вне скоупа v1 —
   без изменений: cross-solver joints, разные частоты, O(n²) cross-AABB.
- **XPBD rigid-движок (2026-09-21, `096c4bc`):** standalone
  `XpbdEngine: PhysicsEngine` (`crates/physics/src/xpbd.rs`, отдельный
  файл + 4 юнит-теста, physics-сьют зелёный, clippy/fmt чисто) —
  Macklin–Müller–Chentanez 2016 (`Δλ = (−C − α̃λ)/(w + α̃)`,
  `α̃ = α/h²`), rigid-body расширение Мюллера (обобщённые обратные
  массы, угловые коррекции), сабстепинг Small Steps 2019 (дефолт
  20×1). Контакты-неравенства + реституция/кулоново трение velocity-проходом,
  джойнты Ball/Distance/Fixed/Revolute/Prismatic структурно
  (лимиты/моторы не ведутся, Wheel/Gear/SixDof → `None`); без CCD,
  сна, событий, в оркестратор `Engine`/`SolverKind` не заведён —
  осознанно (см. шапку модуля).
- **D1 — Deformables / Soft Bodies (план, IDEAS §29):** предусловие
  §29 образца 2026-09-01 («когда дойдём — брать XPBD Мюллера») было
  закрыто XPBD-движком выше — compliance-ядро `Δλ` лежит в `xpbd.rs`
  и переиспользуется 1:1. **Обновление 2026-12-07:** §29 пересмотрен:
  цель — один солвер AVBD для rigid+soft (issues #348, #349 и #350);
  XPBD-путь для soft остаётся запасным, не удаляется. Для жидкостей
  (D2 ниже) рекомендация «брать XPBD, не AVBD» не меняется.
  **2026-12-20 (issue #348, S1–S3):** AVBD-деформации на CPU:
  `avbd/deform/` — 3-DOF частицы в общем цикле AVBD (VBD vertex block
  descent, один sweep на итерацию), StVK-мембрана на треугольнике
  (2×3 deformation gradient, PSD-блок через clamp материального
  тензора), изгиб на двугранном угле пары смежных треугольников
  (аналитический градиент угла, Gauss-Newton PSD-блок), Neo-Hookean
  тетраэдры (log-девиатор + квадратичный объёмный штраф, clamp
  `det F`, PSD-проекция блока). Пины частиц — точные hard-констрейнты
  (`inv_mass = 0`), Rayleigh-демпфирование в блоке, BDF1-скорости.
  XPBD-путь soft не тронут и остаётся путём по умолчанию (AVBD для
  soft не включался в `Engine`). Тесты: висящая ткань, сохранение
  длины/площади, восстановление объёма тетр-куба, отсутствие накачки
  энергии, детерминизм, сходимость 5/10/20 sweep'ов против 2000,
  A/B с XPBD по низу сетки (допуск 1 см). Осталось (S4–S6):
  rigid↔particle привязка, `Engine`-интеграция
  (сон/события/снапшоты), A/B-замеры и GPU-перенос (#349, #350).
  **2026-12-21 (issue #349, C1–C4):** контакты деформируемых на CPU:
  `avbd/deform/contact/` — пространственный хэш по частицам,
  треугольникам и рёбрам; vertex–triangle, edge–edge и particle–particle
  self-collision плюс particle–rigid через `shape_distance`; фильтр
  топологических соседей (общий элемент); AVBD-ряды (нормаль push-only
  с `λ`/ramp-штрафом, две касательные строки трения, эллиптический конус,
  warm start по стабильному ключу, one-step damper для импактов) в том же
  цикле итераций, что и rigid sweep; стороны частиц решаются в 3×3 блоке
  VBD, rigid-сторона — существующими 6×6 строками. Isotropic/Planar-DAT
  (C5a/C5b) и attachment-ряды не входят: непроникновение гарантируется
  только для найденных пар и измеряется тестами (fold без пересечений,
  тетр-куб на полу без инверсии), а truncation-гарантия — остаток #350.
  **2026-12-25 (issue #350, M0–M4 и #628):** GPU-перенос деформируемых влит в
  `master` (PR #537/#547/#560/#574/#590): единый vertex roster, element-
  регион (membrane/bend/tet/edge), weighted self-collision и particle–rigid
  coupling на устройстве (включая rigid-конец стороны B во взвешенном
  контакте — #629); массово-пропорциональное демпфирование перенесено
  в #628 (слот `pad[1]` 40-word system-записи, общая `no_std` функция
  `particle_damping_over_h`); non-penetration — M5; путь opt-in и default off,
  подробности — в разделе «Выполнение 2026-09-30» (GPU AVBD rung 3).
  Сущности сейчас нет (поиск `soft|cloth|particle|deform` по крейтам
  пуст; `RigidBody` не подходит — частице не нужны кватернион/инерция).
  Шаги: (1) `SoftBody { particles: Vec<Particle{position, prev_position,
  velocity, inv_mass}>, constraints }` в новом `soft.rs` + distance-ряды
  structural/shear/bend с compliance на существующем ядре;
  (2) верёвка/цепь частиц и висящий грид ткани — первые сцены-гейты
  (растяжение под нагрузкой, драпировка без PBD-перенатяга);
  (3) volume preservation (тетраэдры) для мягких тел;
  (4) deformable↔rigid через `shape_distance` (частицы как сферы),
  self-collision — вне скоупа v1; (5) обновление рендер-сетки из частиц
  каждый кадр (кросс-крейт `render`/`app`). Гейт каждого шага:
  юнит-тесты + отсутствие регресса physics-сьюта; разрывы топологии
  (рвущаяся ткань) — отдельная фаза, не D1.
  ✅ **Шаги 1–2 DONE 2026-09-22** (`soft.rs`: `Particle`/`SoftBody`/
  `DeformConstraint`/`DeformKind` + билдеры `chain`/`cloth_grid`,
  интеграция в сабстеп `XpbdEngine`, 5 тестов: топология билдеров,
  дегенеративные ряды, верёвка держит длину <2%, ткань драпируется при
  structural-растяжении <8%; lib-сьют 146 зелёный, clippy/fmt чисто).
  ✅ **Шаг 3 DONE 2026-09-22** (глобальный volume-ряд по замкнутой
  триангуляции, XPBD-balloon: `C=(V−V0)/V0`, градиенты из смежных граней;
  `soft_cube` с программной правкой winding + поле `damping` — без него
  BDF1 не гасит колебания; тест: сплющенный куб реинфлейтится к V0±5%.
  По дороге пойман настоящий баг: `step()` выходил досрочно при пустых
  rigid-телах, и soft-сцены стояли — D1.1-тесты проходили вхолостую;
  теперь гейт `bodies && soft_bodies`. Lib-сьют 147 зелёный, clippy чист).
  ✅ **Шаг 4 DONE 2026-09-22** (deformable↔rigid: частицы как сферы
  `contact_radius` против `shape_distance`, неравенства `λ≥0` с якорем на
  rigid-стороне, inelastic+frictionless; тест: куб падает на пол и лежит
  на `contact_radius` без туннеля. По дороге два бага: (1) зазор мерился
  от центра частицы, а не от поверхности — касание читалось как
  проникновение на радиус (фикс: `SoftContact.off` — witness-оффсет);
  (2) `damping` как доля за сабстеп давал терминальную скорость,
  зависящую от числа сабстепов — переделан в rate 1/s (`exp(−d·h)`),
  timestep-независимый. Урок: жёсткий volume + мягкие рёбра без демпфа
  зацикливаются в высокую форму — балансировать жёсткости и гасить путь
  к равновесию. Lib-сьют 148 зелёный, clippy чист).
  ✅ **Шаг 5 DONE 2026-09-22** (рендер-сетка: `SoftBody.surface` —
  рендерная топология (у ткани 2 CCW-тройки на ячейку, у куба зеркало
  volume-поверхности, у цепей пусто) + `positions_snapshot`; мост
  `SoftSyncIn/SoftSyncOut` в `crates/app/src/physics_runtime.rs` — отдельный
  `XpbdEngine` в `PhysicsRuntime` (оркестратор частиц не знает),
  sync-in/out по образцу rigid-пути, soup пишется в `MeshDesc::Custom`,
  трансформ пинится в identity (частицы уже мировые — существующий
  extraction-путь рисует без изменений в рендере). Тест:
  сущность-ткань → 60 кадров → Custom повторяет частицы, пин на месте,
  extraction даёт 1 custom_mesh с identity-матрицей. По дороге урок:
  висящая штора в покое — точное равновесие, прогон солвера доказан
  маятниковым пинком, а не гравитацией. Bin-тесты engine_runtime 10/10,
  physics lib 149, clippy чист).
  D1 закрыт целиком (вне скоупа остались: self-collision, разрывы
  топологии, line-рендер цепей).
  ✅ **Остатки D1 DONE 2026-09-22** (три параллельных потока): (1)
  self-collision (`soft_self.rs`: uniform-grid hash, cell=2r, скип
  связанных констрейнтом пар и пин-пин, неравенства без lambda; хук в
  итерации сабстепа); (2) разрывы (`SoftBody.tear_strain` + отдельный
  проход `apply_breakage` вне итераций — рвутся только structural-ряды,
  surface-дырки без дупликации частиц, holes-not-splits честно
  задокументированы); (3) рендер цепей (`soft_render.rs`: tube-soup
  parallel-transport фреймами + `RopeMesh`-компонент и ветка в
  `sync_soft_out`; рендер-крейт не тронут). Lib-сьют 159, bin
  engine_runtime 11/11, clippy/fmt чисто.
- **D1-остатки — hardening XPBD/soft ✅ DONE 2026-09-29** (два параллельных
  агента + роутинг, верифицировано: lib 398 + app 11, clippy/fmt чисто):
  доки приведены к коду (устаревшие «No self-collision / frictionless»
  удалены); `layer/mask` на soft-стороне (`can_couple_with` — зеркало
  `can_collide_with`); трение Кулона в soft↔rigid (velocity-пасс поверх
  BDF1, `soft_friction` дефолт 0.5); warm-start `λ` вместо мультипоинта
  (сфера-частица держит покой); CCD-кламп частиц через `cast_shape`;
  сон (паритет 0.15 м/с + 0.5 c) + `SoftContactEvent{Begin|End}` +
  `drain_soft_contact_events`; разрывы со сплитом частиц (BFS от пинов,
  пины не дублируются); persistent `λ` в self-collision; soft заведён в
  `Engine`/`SolverKind`-роутинг (дизайн b: `SolverKind::Xpbd`, вне XPBD —
  парк в dense-порядке, хендлы стабильны, `soft_solver` из `PhysicsRuntime`
  удалён, coupling soft↔rigid впервые реально работает). Острова для
  soft и полный сплит частиц shear/bend — следующий шаг.
  Было до закрытия: soft-контакты discrete only без CCD, одно
  witness-сопряжение на пару, inelastic+frictionless, без `layer/mask`,
  без сна/событий; разрывы holes-not-splits; self-collision без lambda;
  soft в отдельном `XpbdEngine` вне `Engine`-роутинга; шапки `xpbd.rs` /
  `soft.rs` врали про «no self-collision / no render upload».
  Осталось честно открытым: limits/motors/springs XPBD-джойнтов,
  Wheel/Gear/SixDof → `None`, острова для soft, shear/bend через разрыв
  продолжают сшивать губы.
- **D2 — Жидкости: Position Based Fluids (план, IDEAS §29):** тот же
  XPBD-ядро `Δλ = (−C − α̃λ)/(w + α̃)` из `crates/physics/src/xpbd.rs`,
  но констрейнт плотности `C = ρ/ρ₀ − 1` с Poly6/Spiky-ядрами +
  XSPH-вязкость/завихренность (Macklin–Müller 2013; после пересмотра
  §29 2026-12-07 рекомендация для жидкостей та же: «брать XPBD
  Мюллера, не AVBD»). Шаги: (1) `fluid.rs` +
  `FluidBody { particles, rest_density, smoothing_radius }`; (2) соседский
  поиск расширением `soft_self.rs`-грида (сейчас `cell=2r` под
  self-collision — вернуть пары для SPH-сумм); (3) density-пасс в том же
  сабстеп-цикле + двусторонний coupling с rigid (сейчас
  `discover_soft_contacts` — только частицы-как-сферы, давление в обе
  стороны — следующий шаг); (4) рендер через существующий soup-путь
  `sync_soft_out → MeshDesc::Custom` (сначала screen-space/metaballs,
  marching cubes позже). Бюджет: 1–5k частиц на CPU, дальше — `gpu/` +
  compute-DSL. Гейт каждого шага: юнит-тесты + отсутствие регресса
  physics-сьюта.
- **D3 — Газы/дым (план, отдельно от XPBD):** SPH-газом не надо —
  расточительно. Либо эйлеров semi-Lagrangian грид (Stam) для дыма, либо
  читерный curl-noise + спрайты. Это отдельный грид-модуль + рендер
  прозрачности, которого в `crates/render` пока нет. `Schrödinger's
  Smoke` (Chern et al. 2016, эйлеров, `v = ∇arg ψ`) и Clebsch/impulse-родия —
  экзотика (требуют MAC-сетку + комплексный солвер + рендер объёма, дают
  в основном красивый дым). Адаптивная сетка — Losasso et al. 2004
  (октодерево, мелко у поверхности/вихрей), `OpenVDB` (Museth 2013,
  продакшн-стандарт), `SPGrid`/Taichi sparse под гибриды; цена —
  T-junction ghost-значения, ребалансировка каждый кадр, сложный
  multigrid-прекондиционер (поэтому в real-time чаще uniform-грид +
  частицы, не полный AMR).
- **D4 — Гибриды (план, после D2):** `FLIP` (Zhu–Bridson: P2G → давление
  на временной сетке → G2P с `v += Δv_grid`), `APIC` (Jiang: аффинный
  дескриптор `C` вместо скорости), `MPM` (MLS-MPM, Hu: частицы несут
  деформацию `F`, сетка решает импульс с конститутивной моделью — один
  солвер на песок/снег/плавление/разрушение сменой модели). Для Ornis:
  частицы остаются, добавляется фоновая MAC-сетка только как scratch на
  шаг + P2G/G2P; фазовые переходы — сменой жёсткости/модели. Чистый Эйлер
  отдельно имеет смысл только под дым/газы (D3).
- **D5 — IPC-семейство с гарантиями (план, после D2):** классический IPC
  (Li et al. 2020: барьерный контакт + точный CCD + Ньютон с line search)
  — не realtime (минуты на кадр), в лоб не берём: конфликтует с нынешним
  discrete-подходом (speculative margin + TOI-clamp), требует Hessian
  assembly + CCD внутри каждой итерации. Кандидаты по нарастанию цены:
  (1) **ABD — Affine Body Dynamics** (Lan, Kaufman et al. 2022: тела как
  аффинные 12-DOF, барьер IPC сохранён, шаг realtime) — ложится четвёртым
  `SolverKind` рядом с SI/AVBD/XPBD, первый шаг трека; (2) **Rigid-IPC**
  (Ferguson et al.) — дешевле полного deformable, но не 60 FPS;
  (3) **GPU-варианты** (GIPC и наследники: полный IPC до интерактивных
  rates) — требуют GPU-инфраструктуры шире нынешней `gpu/` + точного CCD
  в цикле. Полный deformable-IPC — только офлайн/GPU-перспектива.
  Гейт (1): стек-боксы и hinge-пины без единого пересечения на
  CCD-стресс сценах + отсутствие регресса physics-сьюта.
- **D6 — Physics-guided cloth LOD + мешлеты (план, Zhang et al.,
  SIGGRAPH '25):** разрешение ткани заранее из физики, а не из пресима
  или динамического ремешинга (ремешинг последователен, не GPU-friendly,
  даёт осцилляции — замер §5.3.2 статьи): `λ ∼ (B/K)^{1/4}`
  (Cerda–Mahadevan) + дистанция перехода `Lw` (Vandeparre/wrinklons) →
  sizing map → Poisson + Delaunay. Продолжение в духе Nanite: sizing map
  как physics-driven LOD-селектор мешлетов вместо screen-space метрики —
  sim-сетка грубая и равномерная (дешёвый XPBD-шаг), render-сетка из
  мешлетов (~64–128 tris) с предпросчитанной иерархией, `Lw`-переход шьёт
  границы заранее. Оговорки: кластеризация фиксирована в UV-пространстве
  ткани (иерархия под деформацией каждый кадр не перестраивается);
  render-LOD не лечит locking грубой sim-сетки — нужна двухуровневость
  (Müller–Chentanez «Wrinkle Meshes» 2010: coarse-sim + constrained
  fine-patch; зародыш уже есть — `surface` отделена от constraint-топологии
  в `soft.rs`); анизотропия (§4.1.2: уток мелко, основа крупно) —
  прямоугольными кластерами вдоль нитей. Шаги: (1) `r_opt` из уже лежащих
  compliance (`Structural`/`Shear`/`Bend` у `DeformConstraint` — те же
  `B`/`E`, переписать в физические единицы); (2) sizing map как поле на
  ткани + нерегулярный `cloth_grid`-билдeр; (3) партиция `surface` на
  мешлеты + LOD-ступени; (4) селектор уровня по sizing map в
  `sync_soft_out`. Гейт: cantilever/stretch-тесты статьи (рис. 16/18 —
  6 складок против 7 у fine, а не 4 у coarse).

### B3. Геометрия (`ornis-geometry`, будущий листовой крейт) — план

> Зафиксировано 2026-09-28, не начато. Мотивация двойная: диета физики
> (самый раздутый угол — `collision/` + запросы) и гигиена DAG: когда
> рендеру понадобятся пересечения (picking/viewport-select), он не должен
> зависеть от `ornis-physics`. Целевой DAG: `physics → geometry ← render`,
> `mesh-editor → geometry`. Только `glam` + `bytemuck` в зависимостях.
> Статус-кво на дату записи: рейкаст/шейпкаст ест только физика (три
> движка + `queries.rs`, вне physics — ноль использований); суп
> `MeshDesc::Custom` конвертируется трижды тремя конвертерами
> (`mesh_upload::to_vertices`, `MeshData`, `to_physics_arrays`).

- **Шаг 1 — швы сейчас, без крейта.** `TriMesh::from_indexed` уже шов;
  запросы (`raycast`/`shapecast`/shape-локальные пересечения) держать
  чистыми свободными функциями, сгруппированными в `collision/`
  (так и есть). Тройную конвертацию супа зафиксировать как долг:
  общий soup-тип (позиции + индексы + опциональные нормали/uv —
  по сути нынешний `MeshData` как interchange-hub) убьёт её при выносе.
- **Шаг 2 — триггер: click-to-select во вьюпорте редактора.** Первый
  запрос, касающийся обоих доменов. По триггеру — вынос: примитивы +
  `Ray`/`RaycastHit`, shape-локальные пересечения, `distance*`/`gjk`,
  BVH (median-split из trimesh — тот же понадобится рендеру под
  кластеры), сэмплинг heightfield, суп-хаб. В физике остаются солвер,
  острова, джойнты, сон, CCD-оркестрация (дергает геометрию как
  библиотеку) и связка плотность→масса (Mirtich-как-функция может жить
  в геометрии, масса — в физике). Критерий из AGENTS.md: шов готовится
  под будущую волатильность, упаковка режется по триггеру.
- **Шаг 3 — мешлеты сразу в `geometry`, текстурный LOD — нет.**
  Виртуализированная геометрия (кластеры ~64/126, cone-culling данные,
  кластерный BVH, построение + селекция + чистая математика
  screen-space error) — общая: рендер рисует, физика колизится о
  кластерный BVH/прокси, picking и culling едят тот же BVH.
  Динамическое разрешение текстур (virtual texturing/mip streaming) —
  другой домен, живёт в рендере (`TextureCache`); общее только метрика
  и бюджет. Крейт `dynamic_lod` НЕ создавать (grab-bag: низкая когезия
  кластеров и тайлов); если понадобится единый бюджетник — тонкий
  селектор чистыми функциями поверх метрики, без знания о кластерах
  и текстурах.
  **Как рисуются мешлеты (решение 2026-10-10).** Основной путь —
  GPU-driven на обычном compute, без mesh shaders: compute-проход
  отсекает кластеры (frustum, cone, затем occlusion по Hi-Z), сжимает
  видимые в буфер и пишет аргументы для `draw_indexed_indirect`. Это
  работает на всех бэкендах wgpu, включая WebGPU, служит запасным
  путём и продолжает RAT-35 (GPU frustum culling + indirect) и
  IDEAS §33 (волны и корзины). Не опираться на `multi_draw_indirect`:
  на Metal это эмуляция циклом (wgpu #2148). Mesh shaders (task/mesh,
  Metal 3 и т. п.) — опциональный бэкенд поверх тех же данных мешлетов
  за фичей. Включать его, когда в wgpu стабилизируются mesh shaders,
  с тестом «тот же набор видимых кластеров, что у compute-пути».
  Данные мешлетов (кластеры, bounds, конусы, иерархия LOD) не зависят
  от выбора пути.
- **Шаг 4 — SDF в `geometry` (зафиксировано 2026-09-30).** SDF —
  естественный interchange: analytic-примитивы под `Shape`-набор
  (sphere/box/capsule/cylinder/cone/torus/plane) + CSG (`min`/`max`/
  `smin` — гладкие бленды там, где B-rep булеаны мрут на касаниях) +
  запекание в меш (marching cubes/surface nets → готовый
  `MeshDesc::Custom`-суп). Зародыши уже размазаны по коду:
  `distance*` в физике (знаковые дистанции без единого типа),
  heightfield (частный случай сэмплированного поля), `level_set` из
  manifold (§h). Едят обе стороны: физика (запросы, бейк коллайдеров),
  рендер (превью). Ограничение: sphere-tracing в узкую фазу солвера
  не тащить (дорого на сабстеп) — для физики SDF бейкается в меш,
  analytic остаётся для запросов/пикинга.
- **Шаг 5 — кривые: Безье да, NURBS-ядра нет (2026-09-30).** Кривые
  Безье — дешёвый path-компонент (камера, траектории, дороги/реки),
  экструзия профиля вдоль кривой, tube-геометрия; консьюмеры gameplay
  и анимация уже стоят. Живут в `geometry` (параметрика — геометрия).
  Полноценное CAD-ядро (B-rep NURBS-тела, trimming) НЕ строить
  (уровень OpenCASCADE, человеко-десятилетия): нужны только
  evaluation+tessellation — и то по требованию первого импорт-
  консьюмера (STEP нет даже в плане, glTF NURBS не везёт);
  lathe/loft-инструменты — через Безье-патчи без NURBS.

## Выполнение 2026-09-30 (волны D1 + старый фон)

Верифицировано прогоном (`cargo test`/`clippy -D warnings`/`fmt --check`):

- **D1 ✅ закрыт целиком** (см. D1-остатки выше: доки, `layer/mask`,
  трение, warm-start `λ`, CCD, сон/события, сплит разрывов, persistent
  `λ` self-collision, `SolverKind::Xpbd`-роутинг).
- **100k active ✅ −43%**: flat-шарды singleton-манифолдов
  (`sequential_impulse/contacts.rs/islands.rs`, eligibility ≥2048 пар
  без джойнтов, ниже гейта — старый путь побитово); зонд
  `probe_100k --grid --cell-size 8 --bodies 100000`: ~770 → ~440–510
  мс/шаг (solver 80–85% шага, broad ~4 мс не трогали); tiled 10k и
  settled-путь без регресса, поведение доказано бит-в-бит (временный
  md5-тест flat vs islands, удалён).
- **GPU AVBD rung 2 ✅ уже был** (`bd3bad1`: `avbd_row_kernel`,
  плотный 6×6 LDL, round-trip с допуском); волной закрыт только док-долг
  («rung 1» → «rung 2» в `avbd/mod.rs`).
  **Rung 3 ✅** (#296, #347): CSR-свип, residual и интеграция позы на
  устройстве, contact rows из live poses в упакованной device scene —
  нормаль push-only, анизотропное трение (эллиптический конус на
  упакованном `t1`-фрейме) и rolling/torsion-пары; все 11 типов суставов
  (Ball/Fixed/Revolute/Prismatic/Distance/Rope/Spring/Wheel/Motor/SixDof/
  Gear; лимиты и моторы на устройстве, у Gear ряд, dual и фаза
  обновляются на устройстве: `cs_main_scene_gear_phase` в той же
  submission, readback применяет фазу в `gear_mem`, при CPU-фолбэке фаза
  считается на CPU); `gpu_scene_supported()` принимает любой тип сустава.
  Оба dual-update на устройстве:
  `cs_main_scene_dual` — контакты и суставы одним диспатчем над
  `max(pairs, joints)` полосами. Device-resident loop всего `ITERS`-шага
  (#296): все colours, оба dual'а и все итерации кодируются в одну
  submission, позы и dual state остаются в device-буферах, хост читает их
  один раз за шаг. Подключение — opt-in `AvbdEngine::set_gpu_multi_solver`
  (фича `gpu`), **по умолчанию выключено**; неподдерживаемая сцена или
  сбой диспатча оставляют авторитетный CPU-свип и считаются в
  `gpu_fallback_steps` (legacy rung-1 заглушка `set_gpu_avbd` никогда не
  диспатчит; её убирает #630).
  PR D #434 дал до device-loop'а медиану/разброс (включая время
  создания pipeline и загрузки модуля ядра):
  M1 **21.3–23.1 ms** против CPU **0.42–0.64 ms** (**34–51× slower**), Linux/
  lavapipe **4.475 ms** против **0.958 ms** (**4.67× slower**), fallback
  **0/605**. После device-loop'а (M1, парный A/B, 3 раунда): device-шаг
  **5.2–5.8 ms** (медиана **5.5**) против **21.6–26.4 ms** (медиана **21.8**),
  ~4× быстрее; parity-дрейф тот же (180 шагов: позиция **0.017566 m**,
  кватернион **0.005578**), fallback **0/605**. CPU в тех же прогонах
  0.65–1.84 ms (нагрузка машины), поэтому отношение шумное; device-шаг всё
  ещё **~6.5–8.4× slower** CPU на 33 телах, default off.
  Профиль шага: было **submit+wait ~70%** / staging ~30% / readback ~1%,
  стало **submit+wait ~94%** / staging ~6% / readback ~0%: одно ожидание
  одной submission. Критерий включения GPU по умолчанию: медиана полного
  device-шага стабильно ниже CPU-шага на репрезентативной сцене (не одна
  выгодная раскладка), fallback 0 и parity-гейт зелёный на M1 и Linux/lavapipe;
  до этого путь остаётся opt-in.
  **Масштабирование (#296, M1/Metal, `gpu_avbd_trajectory`, сетка N×4,
  медиана 5×120 шагов после settle, 0 fallbacks):** 101 тело — CPU 5.40 /
  GPU 11.49 мс/шаг (2.13×); 501 — 37.87 / 21.90 (0.58×); 1 001 — 105.74 /
  69.38 (0.66×); 2 001 — 483.95 / 142.53 (0.29×); 4 001 — 908.00 / 311.00
  (0.34×); 10 001 (сокращённый прогон 20×3) — 9084.42 / 2593.31 (0.29×).
  Кроссовер между 100 и 500 телами (~300 интерполяцией), на высоких
  стопках — ~1k; при n ≥ 1k GPU быстрее во всех измеренных сценах.
  Причина: CPU `solve_body` перебирает все пары на каждое тело
  (O(n·pairs)), GPU идёт по CSR-диапазонам (O(n+rows)). Машина общая,
  абсолюты шумные — надёжнее отношения внутри прогона. На 1k 180-шаговый
  дрейф 0.206 м при лимите 0.05, но локальная одношаговая ошибка 2.4e-4 м
  (хаотическое накопление, не расхождение решателя) — отсюда #584.
  **PR #584 (issue #524):** масштабируемая одношаговая метрика
  `ParityError` в `avbd/parity.rs` — RMS по ростеру + worst-body max по
  позиции, геодезическому углу поворота и скоростям; RMS гейтится
  `ParityLimits::LOCAL_STEP` (позиция 1e-3 м, поворот 1e-3 рад,
  линейная/угловая скорость 0.1), worst только репортится. На M1: 4×8
  (33 тела) local pos RMS 2.5e-5, worst/limit 0.025; 250×4 (1 001 тело)
  local pos RMS 1.47e-4, worst/limit 0.157; lavapipe 4×8 gate 0.111,
  1k (10 шагов) gate 0.108. Длинный дрейф-гейт малой сцены сохранён.
  **GPU-деформируемые тела #350 (M0–M4 влиты, PR #537/#547/#560/#574/#590):**
  M0 (#537) — деформируемые частицы в едином vertex roster, `dof_kind` в
  system-записи, 3×3-блок и sphere-контакты на `cs_main_multi`, CPU
  colour-ordered референс; M1 (#547) — element-регион (32-word записи +
  per-particle CSR), distance/edge-элементы на top-left 3×3, пины и
  зарезервированные element-дуалы (primal-only: `pen` = stiffness,
  `lam` = 0), 180-шаговый chain-паритет с 0 fallback'ов; M2 (#560) — StVK
  мембрана и двугранный изгиб на устройстве (32×32 cloth parity); M3
  (#574) — Neo-Hookean тетраэдры (tet-cantilever parity, 10k device-шагов
  без NaN); M4 (#590) — weighted vertex–triangle/edge–edge soft rows,
  particle–rigid контакты, трение и warm start, per-colour compaction
  индекс-листа, mixed pole parity gate; #629 добавляет 6-DOF rigid-сторону B
  во взвешенных контактах (рычаг `rb`, 6×6 lever-строки и anchor residual на
  устройстве, `b_count == 0` маркирует rigid-сторону без роста pair-записи).
  Демпфирование на устройство перенесено
  (#628): `c/h` в диагональ top-left 3×3 и `c/h·(x − prev_x)` в residual из
  `pad[1]` записи частицы, `GpuDeformUnsupported::Damping` снят, parity с
  colour-ordered референсом и 180-шаговая смешанная сцена с 0 fallback'ов;
  non-penetration — M5; GPU по-прежнему default off.
- **Cross-solver joints ✅ v1** (`joint.rs`/`split.rs`/`lib.rs`):
  `pin_body_solver` + coupling-пасс (`couple_cross_joints`: PBD-проекция
  4 релаксации + velocity-импульс, канонический порядок, mass-restore),
  Ball/Distance, остальные — явный `Unsupported`
  (`cross_joint_status()`); `solver_cross_joints.rs` 5 тестов.
  Вне скоупа подтверждено: сабстеп-частота coupling, O(n²) cross-AABB
  (кросс-контактов нет — таблицы не видят друг друга).
- **Rapier-адаптер ✅ (2а)** (`adapter_rapier.rs`, фича `rapier`,
  opt-in, `rapier3d 0.36.0` + 23 транзитива, deny чист): маппинг 8 `Shape`,
  степ, ray/shapecast, Ball→`SphericalJoint`, триггеры-сенсоры; 9 тестов,
  паритет drop-settle поведенческий (не побитово). Jolt — документированный
  follow-up (в реестре посторонние крейты, `jolt-physics` — C++-обёртка).
  ⚠️ Цена: `cargo outdated --exit-code 1` теперь показывает ещё и
  `glam 0.30/0.31/0.32` (пины `nalgebra 0.35`/`glamx` в поддереве rapier,
  `cargo update` бессилен) поверх предсуществующего `manifold-rust
  0.13.1→0.15.0`; гейт и раньше был красным — решение за владельцем
  (принять исключение / поднять rapier / снять зависимость).
  `rustqual` Score 90.4→90.1 (+20 violations, из них 7 новых),
  `baseline.json` осознанно не тронут — follow-up владельцу.
- **Shootout 2026-09-30 ✅** (`benches/engine_shootout.rs`, criterion,
  `boxddd 0.4.0` за фичей `box3d`, без новых outdated-линий, deny чист):
  одинаковые сцены (gravity −9.81, dt=1/60, боксы half 0.4 / масса 1,
  friction 0.5; restitution 0.3 ornis/Rapier vs 0.0 Box3D — оговорка).
  Box3D быстрейший на спящих сценах (sub-мкс), Rapier держит стек-28
  (дрейф −0.48) при ~1–5 мкс/шаг. Наш SI: tiled 10k ~5–28 мс (не спит,
  доминируют broadphase+trigger), islands на уровне.
- **Стеки ✅ (point 1, 2026-09-30)**: найдена механика обрушения —
  кастрированный крышкой warm-start (покоящаяся пара: относительное
  сближение ≈0 → крышка пропускает ≈0, опора пересобирается с нуля) +
  per-island даунскейл итераций. Gated-режим tall-stack (острова с ≥6
  манифолдами, ниже — старый путь побитово): полный кэшированный импульс
  для нерасходящихся контактов + бюджет итераций по глубине цепочки.
  Стек-28: обрушение (dy −21.9) → стоит (dy −0.33, dxz 0.001 — лучше
  Rapier −0.48), засыпает; h6/h10/h15 стоят. Регресса 10k/сна нет.
  Находка: `adapter_rapier.rs` в 150–2500× медленнее raw Rapier на
  settled-сценах (per-step mirror round-trip душит сон) — follow-up
  чинить адаптер.   Jolt не взлетел (`jolt-sys 0.1.5`: build.rs хардкодит
  `Visual Studio 16 2019` + только Windows-либы) — follow-up апстрим.
- **Сон ✅ (point 2)**: pristine exact-rest острова копят сон в 6x
  быстрее (~2–3 шага вместо ~13), end-of-step rebuild broadphase только
  при триггерах, frozen-пары выкинуты из narrow-входа; всё двигавшееся —
  legacy-путь побитово (снапшот цел). 10k steady ~55→~27 мс (−51%),
  100k active ~516→~146 мс (−72%, asleep 4096→104096/104096).
- **Адаптер Rapier ❌ снесён** (решение 2026-09-30): цена (23 крейта в
  локе, +3 строки outdated, поддержка трейта, 9 тестов в мягких допусках,
  враньё по времени) против гипотетической пользы. `rapier3d` оставлен
  как bench-зависимость shootout (нативный путь, нулевая поддержка);
  `RapierEngine` + тесты + путь `rapier_default`-через-адаптер удалены.
  2026-10-01: зависимости `rapier3d`/`boxddd` из `Cargo.toml` убраны
  полностью (пустые фичи `rapier`/`box3d` оставлены под будущий
  bench-возврат); rapier-аудит при этом сохранён как внешняя точка
  отсчёта (см. отчёт субагента в чате 2026-09-30).
- **Контактные хуки ✅ (2026-10-01)**: шов в SI-пайплайне в духе Rapier
  `filter_pair`/`modify_solver_contacts` — `ContactHooks: Send + Sync`
  (`sequential_impulse/hooks.rs`): `filter_pair` после broadphase,
  `modify_contact` (normal/friction/restitution/surface_velocity +
  read-only impulse/approach/penetration) перед velocity solve;
  `None` ⇒ бит-в-бит legacy (снапшот цел), с хуками — scalar island-путь.
  Тесты: односторонняя платформа, конвейер, contact force, no-op снапшот.
- **Добор parity с Rapier (программа 2026-10-01, по rapier-аудиту):**
  P1 QueryPipeline (cast/intersect/project + фильтры), P5 шейпы
  (compound + RoundShape + half-space), P2 хуки до гранулярности Rapier
  (solver-флаги на пару, intersection-фильтр), P4 rotational CCD +
  bullet-режим, P6 rope/spring + motor-модели (+multibody — вердикт),
  P8 contact-force пороги + serde-снапшот мира.   Волна 1: P1+P5
  параллельно; дальше последовательно (все трогают solver-ядро).
  ✅ Волна 1 закрыта 2026-10-01 (верифицировано: 451 тест, clippy/fmt
  чисто): P1 — `query_pipeline.rs` (cast_ray+normal, intersect
  ray/point/aabb, project_point+feature, cast_shape, intersect_shape,
  `QueryFilter`, 16 тестов, read-only без пробуждений); P5 — `Compound`
  (рекурсия, deepest-child), `Round` (peel первым, margin по скруглённой
  поверхности), `HalfSpace` (только static, large-body escape), дегенераты
  с явными отказами,   `ColliderDesc`-проекция обновлена.
  ✅ P2 закрыт 2026-10-01 (верифицировано: 459 тестов): `SolverFlags`
  (COMPUTE/READ_ONLY/SKIP, `From<bool>` обе стороны), READ_ONLY пишет
  манифолд без импульсов, `filter_intersection_pair` для сенсоров,
  библиотечный `OneWayPlatform`, `retain_points` на `ContactView`,
  no-op бит-идентичность сохранена.
  ✅ P4 закрыт 2026-10-01 (ядро было в дереве, верифицировано: 465
  тестов): нелинейный свип (`pos+quat` по доле, Липшиц `span`,
  угловые сабслайсы 30°/max 16, бинарный добор), bullet (`ccd_enabled`,
  обход travel-gate), `max_ccd_substeps` (дефолт 32, `Capped`-кламп,
  счётчик `last_ccd_caps`); бокс 65 рад/с в стену 0.04 м держится.
  ✅ P6 закрыт 2026-10-01 (верифицировано: 485 тестов): `Rope`
  (one-sided, слабина бесплатно) и `Spring` (implicit/explicit) во всех
  трёх солверах; обобщённый `JointMotor` (Velocity/Position/Servo ×
  Acceleration/Force-based, legacy-путь бит-идентичен); cross rope
  роутится, cross spring — явный `Unsupported`; multibody-вердикт:
  Featherstone не строится (цепочки из существующих джойнтов покрывают,
  reduced-координаты не переиспользуют contact/island/sleep).
  ✅ P8 закрыт 2026-10-01 (верифицировано: 495 тестов):
  `ContactForceEvent { a, b, force, point }` (степ-пик импульса,
  opt-in порог на теле, дефолт off, drain в каноническом порядке) +
  `WorldSnapshot` v1 (RON, версионный гейт, round-trip бит-идентичен,
  AVBD/XPBD/Islands — явный `Unsupported`); новых зависимостей нет
  (`serde`/`ron` уже были), `deny` чист, overhead ниже шума.
  ✅ Программа parity с Rapier закрыта целиком (P1/P2/P4/P5/P6/P8).
- **Добор из Box3D-аудита (программа 2026-10-01, решение владельца):**
  character controller — не физика, скип; recording/replay — не
  физика, скип; остальное берём: R1 rapier-сценарии как oracle-тесты,
  R2 movers, R3 motor joint 6-DOF, R4 hull-инструментарий, R5
  tree-ускоренные запросы, R6 Featherstone multibody (полноценный
  reduced-coordinate articulated-body солвер — строить обязательно,
  вердикт P6 «не строить» отменён владельцем как ошибочный), R7 sub-step
  count параметром шага.
  Волна 1: R1+R4 параллельно; дальше последовательно.
  ✅ Волна 1 закрыта 2026-10-01 (верифицировано: 511 тестов): R1 —
  `tests/rapier_scenarios.rs` (13 сценариев black-box, 10 green +
  3 ignore; найдены лимиты R1-L1 restitution при глубокой пенетрации
  и R1-L2 зависание на тяжёлом цилиндре 200:1 — чинить отдельно);
  R4 — `collision/hull_tool.rs` (cylinder/cone/rock/from_points,
  clone_and_transform с зеркалами, MAX_VERTICES=256, детерминированный
  LCG-рок, явные `MeshError`).
  Статус лимитов R1 (2026-10-05, PR #31). R1-L1 ✅ снят: порог
  глубины 5 см для реституции убран; отскок разрешён, пока у пары
  нет кэшированного нормального импульса (`compute_restitution_bias`).
  Тесты `restitution_rebound_follows_e_squared` и
  `zero_restitution_does_not_bounce` сняты с `#[ignore]`. R1-L2 ✅
  закрыт (#452): зависание `step()` было снято раньше (EPA в `gjk.rs`
  обрывается на 64 гранях или когда горизонт длиннее числа граней;
  тест `epa_cylinder_box_overlap_returns`), а недержание стека 200:1
  вылечено hard-contact путём острова по отношению масс
  (`HARD_RATIO_MIN` в `sequential_impulse/contacts.rs`): при ratio ≥ 50
  warm start применяет полную опору покоящегося контакта, а бюджет
  velocity-итераций масштабируется отношением (кап 8×). Обычные
  сцены (ratio < 50) остаются на прежнем downscale-пути
  бит-идентично. `known_limit_heavy_cylinder_on_light_box_stack_holds`
  снят с `#[ignore]`.
  Открыто. Вращение при плоском ударе гранью: SI-солвер даёт |ω|≈10.9
  рад/с боксу, упавшему плашмя без начальной ω (determinism-сцена,
  e=0.3, удар −32 м/с) — артефакт порядка sequential impulses по 4
  точкам манифолда; лечить block solver на 2–4 точки для этого пути
  или симметричным накоплением. Отдельная ветка.
  ✅ R2+R7 закрыты 2026-10-01 (верифицировано: 526 тестов):
  `KinematicMover` (привязка к kinematic-телу, plane-solver carry
  пассажиров со slop, CCD-travel штатно, wake через существующие гейты,
  муверы — transient driver-state) + `step_with_substeps(dt, 1..=64)`
  (вне — явный `StepError`, `step(dt)` бит-идентичен дефолту 12).
  ✅ R3 закрыт 2026-10-01 (верифицировано: 540 тестов):
  `JointKind::Motor` (свободный 6-DOF drive, бюджеты клампят накопление,
  `correction=0.3` — паритет Box2D, поза — дело servo) во всех трёх
  солверах; кросс — явный `Unsupported`; миграция/снапшот lossless.
  ✅ R5 закрыт 2026-10-01 (верифицировано: 547 тестов): запросы через
  живое broadphase-дерево (read-only view, freshness-проба, явный
  fallback в брутфорс); лучи ~1.0x (честно без выигрыша), shape-касты
  ~16x; паритет brute-vs-tree побитово.
  🟡 R6 реализован в v1, верификация 2026-10-04 (физика-трек):
  `articulated.rs` — `FeatherstoneEngine` (ABA, O(n), reduced
  coordinates, детерминизм — rerun бит-в-бит), отдельный opt-in движок
  рядом с SI/AVBD/XPBD; вердикт P6 в `joint.rs` переписан. При
  проверке найдены и исправлены два бага floating-root: мировые
  скорости корня шли в пропагацию детям без поворота в link-frame
  (повёрнутый корень «вращал» свою скорость каждый шаг и не падал), и
  tether масштабировался композитной инерцией поддерева вместо
  артикулированной (явная неустойчивость на офсетных цепях) + двойной
  поворот angular_velocity в tether; тест fixed-vs-floating сравнивал
  двойной маятник с удерживаемой базой (физически разные механизмы) —
  переписан на weld, допуск ужесточён до 1e-3; добавлен регресс
  `rotated_floating_chain_free_falls_rigidly`; убраны отладочные
  `ORNIS_ABA_DEBUG`-хуки. 16 unit-тестов зелёные. Лимиты v1 (честно,
  не закрыто): только revolute/fixed/floating-base (прочие
  `JointKind` — явный `Unsupported`); нет контактов/коллизий
  (`shapecast` всегда «нет попадания», raycast работает); оркестратор
  `crate::Engine` о движке не знает (нет кросс-роутинга с SI-миром);
  лимиты revolute — жёсткий clamp, не силовые строки; нет сна; один
  ABA-солв на `step` без сабстепов (жёсткие серво — малый dt);
  joint-фреймы только трансляционные. Закрыть R6 полностью =
  контакты + интеграция в `Engine`.

---
## Приложение C — Unified Scheduler (IDEAS №28): план реализации

> **Актуальная оговорка (2026-08-27):** S0–S6 описывают завершённую
> инфраструктурную ветку scheduler/render-plan. `ornis_core::World` и
> `Engine` теперь являются frame host'ом для native и browser-side render
> extraction; `RenderWorld`/`RenderExtract` вынесены в `ornis-render`, а
> `RenderFrame3D`/`FramePlan` используются обоими render loops. Общий
> `Engine` fixed host уже подключает physics systems в editor-only и native
> showcase; полный cross-domain runtime с gameplay/input consumers всё ещё не
> подключён.

> План по [`IDEAS.md`](IDEAS.md) §28 («третий путь» между Frostbite
> FrameGraph и Bevy 0.19: один scheduler + автоматический lifetime/aliasing +
> типизированные ресурсы в сигнатурах). Режим «в долгую»: каждый этап —
> самостоятельный выигрыш, откатываемый и не зависящий от следующего (§28,
> «эволюционный путь»). Горизонты — оценки, не обязательства. Хронологическая
> таблица ниже отражает срез 2026-08-18; актуальная оговорка 2026-08-27
> находится перед C0. Приоритеты a–d (редактор, живой ECS, скриптинг, ассеты)
> остаются выше; S0–S1 дёшевы и могут идти параллельно с «a».

### C0. Отправная точка (снимок 2026-08-18)

> Это исторический срез до выполнения S1–S6. Актуальные статусы и
> оставшиеся пробелы указаны в таблице этапов и в блоке интеграции
> `World` ниже; старые имена файлов в этом срезе сохранены только
> для объяснения хронологии.

Из §28 уже частично есть (работает, протестировано):

| Компонент §28 | Что есть в коде | Где |
|---|---|---|
| Lifetime-окна ресурсов | `first_use..last_use` по enabled-пассам | `frame_plan.rs` (`FramePlan::compute_layout`) |
| Пул/aliasing непересекающихся ресурсов | greedy first-fit interval partitioning по слотам с равным `TextureSpec` | там же |
| Culling пассов | `set_pass_enabled`: disabled-пасс выпадает из layout, ресурсы не получают слотов | `frame_plan.rs` |
| Метрика памяти | `FrameExecutor::texture_budget()` — сумма байтов пула | `frame_exec.rs` |
| Пиксельная верификация | `render_probe` (legacy vs graph по техникам) | `crates/render/examples/render_probe.rs` |

Пробелы, которые закрывает план:

1. `build()`/`compute_layout()` выполняется **каждый кадр**
   (`graph_frame.rs:492` в `RenderGraph3D::render`; ещё `layout_dump` :452) —
   аллокации и сортировка на горячем пути (§28, шаг 1 эволюции).
2. Пасс — builder + **строки**: тело пассов — `match pass.pass().name.as_str()`
   в `RenderGraph3D::render` (`graph_frame.rs:472`), `unreachable!` на
   неизвестном имени. Read/write — рантайм-данные, а не типы сигнатуры.
3. Порядок пассов — порядок вставки; «read-before-write» проверяется
   паникой в рантайме (`compute_layout`), конфликт двух писателей не
   проверяется вовсе.
4. Бюджет — метрика пост-фактум: `build()` не знает бюджет и не умеет
   отказывать внятно (§28.3).
5. Рендер живёт в отдельных контейнерах (`RenderGraph3D` поверх
   `RenderGraph`+`GraphExecutor`, `RenderContext`): нет «одного мира»,
   автопараллелизма пассов и единого scheduler'а с ECS (§28.2).

### Этапы

| Этап | Горизонт (по §28) | Суть | Статус |
|---|---|---|---|
| **S0** | недели | Базлайн-метрики: стоимость `build()` на кадр, память пула по техникам | ✅ `perf-baseline-2026-08-27.md` + `crates/render/tests/data/golden_probe_1280x720.png` + `golden_full_scene_probe_matches_snapshot` (Apple M1 1280×720, 76k nonblack) — texture budget/probe архивированы |
| **S1** | недели | Кеш `GraphLayout` с инвалидацией по сигнатуре | ✅ верифицировано CI (PR #4: fmt/clippy/bca/test/doc/wasm зелёные, 2026-08-19) |
| **S2** | месяцы | Пасс = типизированная система (`Reads`/`Writes` в типах), роспуск `match` по именам | ✅ S2a+S2b верифицировано CI (2026-08-19, прогон 32270386050) |
| **S3** | месяцы | Layout из типов; `PassBuilder` → deprecated-шим; конфликт писателей — ошибка | ✅ верифицировано CI (2026-08-19, прогон 32284997326); конфликт писателей снят (порядок = регистрация) |
| **S4** | месяцы | `Budget` как вход планировщика: валидация на `build()`, укладка в бюджет | ✅ верифицировано CI (2026-08-19, прогон 32337861190) |
| **S5** | кварталы | Один scheduler: ресурсы рендера в ECS, автопараллелизм по доступам, без extract | ✅ S5a/b/c ✅ CI + закрытие: **единый `compute_levels`** для графа и ядра (дубли устранены), bench записи на lavapipe (compile-checked; числа — ручной прогон на любой машине), регресс-гейт по построению (parallel opt-in). Extract-free `Res<Device>`-мир — вместе с приоритетом «a» |
| **S6** | годы | Решение: роспуск `RenderGraph` как структуры данных либо фиксация «почему нет» | ✅ ратифицировано 2026-08-19: реестр + `mermaid()`-проекция; полный роспуск отклонён (4 причины); ✅ подтверждено после d4 (2026-09-07): `FramePlan` удалён, `SystemSet`+`TransientPool` остаются render-aware проекцией над общим `bitset_level_plan` (3 причины — см. `docs/rendering/unified-scheduler.md`, раздел «S6 — пересмотр после d4») |

Порядок S0→S4 строгий; S5 требует S2–S4; S6 — только по итогам S5.

### S0 — базлайн-метрики

Цель: зафиксировать числа до любых изменений (паттерн G-этапов физики).
Шаги:

- criterion-бенч `compute_layout` на трёх графах: Forward+блум (7 пассов),
  Deferred+блум (8), Hybrid+блум (9) — метрики: время вызова, аллокации.
- Таблица `texture_budget()` по всем техникам × {блум on/off} ×
  {720p, 1080p, 1440p}.
- Probe-диффы всех техник — 0 отличий (точка отсчёта для регрессий).

Гейт: числа в `docs/rendering/unified-scheduler.md` (новый файл) + ссылка
отсюда; бенч входит в `cargo bench -p ornis-render`.
Критерий выхода: таблицы сняты и записаны.

### S1 — кеш GraphLayout (§28, «ближайшее»)

Цель: убрать `compute_layout` с горячего пути кадра.
Шаги:

- `RenderGraph` хранит `layout: Option<GraphLayout>` + `dirty: bool`;
  мутации (`set_surface_size`, `set_pass_enabled`, любой вызов builder'а
  у `add_pass`) ставят `dirty`.
- `build()` → `layout() -> &GraphLayout`: пересчёт только при `dirty`;
  сигнатура кеша по сути = `(surface_size, множество enabled-пассов,
  ресурсы+спеки, read/write множества)` — но вместо хеша-ключа проще
  честный dirty-флаг: мутаций графа в steady-state нет.
- `RenderGraph3D::render` (`graph_frame.rs:492`) и `layout_dump` (:452)
  используют кеш.

Гейт:

- юнит-тест: N кадров без мутаций → ровно один `compute_layout`
  (счётчик за cfg(test)-хуком или injectable-часы);
- инвалидация: resize / `set_pass_enabled` / новые ресурсы → пересчёт;
- probe: пиксельно 0 отличий на всех техниках;
- bench: время кадра до/после (числа — в док S0).

Откат: `layout()` деградирует в пересчёт каждый вызов — эквивалент
сегодняшнего поведения.

**Статус (сверка 2026-08-27; код и основной quality-гейт проверены CI):**

- **S0**: бенч `crates/render/benches/layout_bench.rs` — группы
  `layout/compute/*` (Forward 7 / Deferred 8 / Hybrid 9 пассов, блум,
  1920×1080) и `layout/cache_hit/*`; числа — в
  [`docs/rendering/unified-scheduler.md`](docs/rendering/unified-scheduler.md);
  значения сняты в baseline `docs/quality/perf-baseline-2026-08-27.md`;
  полная матрица texture budget/probe остаётся отдельным ручным прогоном.
- **S1 (реализовано)**: `RenderGraph.cached: Option<GraphLayout>` +
  dirty-флаг на всех мутаторах (`set_surface_size`,
  `create/import/external`-ресурс, `add_pass`, `set_pass_enabled`,
  `PassBuilder::{read,write,write_clear}`). Кеш-доступ — новый
  `layout() -> &GraphLayout` (пересчёт только при dirty); `build()` —
  owned-снимок кеша (клон, для тестов); `invalidate()` — явная
  инвалидация; `layout_computations()` — счетчик пересчётов (диагностика).
  `RenderGraph3D::render`/`layout_dump` переведены на `layout()`;
  добавлены `RenderGraph3D::{graph, graph_mut}` для бенчей/проб.
  От сигнатурного хеша из §28 осознанно отказались в пользу честного
  dirty-флага: мутаций графа в steady state нет, хеш дороже и сложнее в
  поддержке. Benchmark-числа S0/S1 зафиксированы в
  `docs/quality/perf-baseline-2026-08-27.md`; ручной GPU probe остаётся
  дополнительной верификацией. Тесты (5 новых): `layout_is_cached_until_mutation`,
  `every_mutation_invalidates_cache`, `build_snapshot_matches_cached_layout`
  (render_graph), `layout_cache_reused_across_frames` (graph_frame,
  уровень RenderGraph3D). `layout_dump` теперь `&mut self` (единственные
  внешние вызовы — `render_graph_probe`, биндинги уже `mut`). Остаток:
  полная матрица texture budget и ручные probe-диффы на GPU; основной
  benchmark и CI-гейт уже записаны.

### S2 — пасс как типизированная система (§28.1)

Цель: «добавить пасс = написать систему с правильной сигнатурой»; доступы —
в типах, диспетчеризация — без строк.
Шаги:

- Трейт `GraphPass` с типовыми множествами доступа: `type Reads:
  ResourceSet`, `type Writes: ResourceSet`. `ResourceSet` — трейты на
  кортежах ZST-маркеров `Read<R>` / `Write<R>` (в духе ZST-лейнов, идея
  №2.1). Принципиально **без syn-разбора имён** — урок хрупкости
  строкового матчинга методов в макросе (урок удалённого макроса
  автопараллелизации, #246).
- Зависимости выводятся из множеств: read-after-write / write-after-write →
  порядок; на этом этапе порядок остаётся явным списком (insertion order),
  `.before()/.after()` — не раньше S5.
- Конфликт двух писателей одного ресурса без порядка — диагностика
  (в S2 — ошибка в `build()` с именами систем; в S3 — по возможности
  compile-time).
- Миграция существующих пассов (gbuffer, lighting, forward,
  bloom_down0/1/2, bloom_up1/up0, composite) с `match` по именам в
  `RenderGraph3D::render` на `impl GraphPass`; ветка `unreachable!`
  умирает.

Гейт: существующие тесты графа зелёные (render_graph + graph_frame);
probe 3 техники × {блум} = 0 отличий; grep-гейт: в исполнителе нет
строковых имён пассов.
Откат: старый `match`-путь за feature-флагом до конца S3.

**Статус S2a (2026-08-18, код + тесты написаны, компиляция при ближайшем
`cargo xtask quality` — среда без toolchain, прецедент G7):**

- Инфраструктура — новый модуль `crates/render/src/system.rs`:
  `GraphResource` (идентичность ресурса = тип: `NAME`/`kind()`/
  `spec(fmt)`), ZST-маркеры `Read<R>`/`Write<R>`/`WriteClear<R, C>`
  (`ClearBlack/White/Transparent` как ассоциированные константы),
  `AccessSet`/`ViewsFor` на кортежах 1..=6 (macro_rules; `Views` =
  кортеж `&TextureView`), трейт `GraphPass { Reads, Writes, name(),
  run(SystemViews, &mut Frame) }`, `SystemSet` (реестр `TypeId →
  ResourceId` + стёртые раннеры; `add_system` выводит проводку из
  типов: read/write/write_clear автоматически), `Frame` (контекст
  кадра). Без syn и строк — анти-цель Приложения C соблюдена.
- Мигрированы пассы со статичными доступами (6 из 10): `GbufferPass`,
  `LightingPass`, `BloomDown1/2Pass`, `BloomUp1/0Pass` (модуль
  `graph_passes.rs`);
  12 типизированных ресурсов (`Albedo`..`Bloom2`), спеки/имена/порядок
  `ResourceId` 1:1 со старой проводкой. `RenderGraph3D::render`:
  диспетчеризация typed-систем по `PassId`, fallback-`match` сжат с 10
  веток до 3.
- Тесты (+6): сбор доступов (порядок/цвета), паритет типизированной и
  builder-проводки (layout-дампы), external-output не пулится, паника
  на незарегистрированный ресурс; в graph_frame —
  `typed_wiring_matches_imperative_reference` (3 техники × {блум on/off}
  против дословной копии старой проводки).
- **S2b (спроектировано 2026-08-19, не реализовано)**: у
  `forward`/`bloom_down0`/`composite` доступы условные (зависят от
  `Technique`/блума). Отброшены: (a) «вариантные типы» — точность без
  дублирования тел; (b) «instance-фильтр» — union доступов врёт
  планировщику (продлевает lifetime мёртвых слоёв, ломает тесты
  пулуализации). Принят синтез — **вариантные режимы + типизированный
  fetch**: конфигурация = singleton-тип, реализующий трейт-таблицу
  фактов (множества доступов + const-ручки + сборка входов 3–6 строк),
  тело пасса одно, generic по режиму (`Composite<M: CompositeMode>`,
  6 режимов; `Forward<OwnsDepth|SharedDepth>`;
  `BloomBright<DeferredInput|ForwardInput>`); опционально
  `views.read::<R>()`/`write::<R>()` — доступ по типу ресурса вместо
  позиционных кортежей (первый шаг: резолв через `Resolver` +
  debug-assert членства — compile-time membership упирается в
  когерентность/специализацию; API стабилен, внутренности ужесточаются
  позже без смены кол-сайтов). Комбинаторика переезжает из кода в
  таблицу режимов: новая опция = строка-факт, не новое тело.
  Эволюция спроектирована и на известные пределы: скриптинг (фаза 6) —
  data-фронтенд `DynamicPass` («манифест + граница»: доступы данными
  до первого исполнения, `validate` при регистрации, обращение вне
  манифеста — ошибка; множества заморожены при регистрации —
  планировщику без разницы, layout/пул/S5 не меняются); масштаб —
  роли/алиасы (пасс пишется против роли, граф разрешает её в ресурсы
  при построении: таблица линейна по измерениям, не мультипликативна;
  composite → пасс-рецепт, режимы-поведения остаются только у forward)
  + бюджетный гейт S4 как предохранитель. Внедрение поэтапное по
  триггерам: data-фронтенд — с первым скриптовым пассом (фаза 6),
  роли — с третьим измерением конфигурации (~SSAO, таблица режимов
  у ~10).
- **S2b реализовано и верифицировано CI (2026-08-19; найдено и исправлено по мере прогонов: E0423 на путях-конструкторах → `new()` у семейств; неявный `Sized` на generic-параметрах структур → супер-трейт `Sized` у трейтов режимов; состав composite-регистрации — replace_migration промахнулся мимо new_with из-за комментариев и попал в тест-эталон, восстановлен; clippy: Default/dead-code)**: `Forward<OwnsDepth |
  SharedDepth>`, `BloomBright<FromDeferred | FromForward>`,
  `Composite<6 режимов>`; тела по одному на семейство, входы composite —
  в `inputs()` режимов (мёртвые слои биндятся на живой вид, выбор по
  `SHADER_MODE`); fetch — единый `SystemViews::get::<R>()` с
  debug-assert членства (пара read/write не понадобилась: у forward
  depth читается в одном режиме и пишется в другом, а тело одно);
  `run_conditional_pass` и `unreachable!`-ветка по именам удалены —
  исполнитель свободен от строковых имён пассов. Паритет: тест
  `typed_wiring_matches_imperative_reference` (дословная старая
  проводка) — oracle всех 6 конфигураций.
  Детали и код-скетч —
  [`docs/rendering/unified-scheduler.md`](docs/rendering/unified-scheduler.md).

### S3 — layout из типов; builder в шим

Цель: единственный источник правды о доступах — типы систем; резких
ломок API нет.
Шаги:

- `compute_layout` потребляет `Reads`/`Writes` из типов; `PassBuilder`
  остаётся как совместимый шим, генерирующий те же данные (deprecated,
  с подсказками миграции).
- Рантайм-проверки «first touch must be write» переносятся на регистрацию
  систем (для builder-пути — сохраняются).
- Golden-тесты layout'ов: число слотов/лтаймы для фиксированных техник —
  против текущих чисел (слоты 7/10 — из B1-R7), чтобы миграция на типы
  не изменила пул тихо.

Гейт: golden-тесты; обновлён `docs/rendering/render-graph.md`
(сигнатуры пассов, пример «как объявить свой пасс»).

### S4 — бюджет памяти как first-class (§28.3)

Цель: планировщик принимает `Budget { gpu_textures: bytes,
transient_pool: bytes, … }` и либо укладывается, либо внятно отказывает.
Шаги:

- `Budget` — параметр `build()`; пик пула ≤ бюджета, иначе ошибка с
  конкретикой: «пассу X нужен ресурс Y (Z MB), бюджет исчерпан — уменьши
  размер / отключи пасс».
- Стратегия пулуализации: текущий greedy first-fit (детерминированный)
  остаётся дефолтом; опционально — минимизация пика (interval partitioning
  + цветовое кодирование; для дерева фаз с фиксированным порядком —
  полиномиально, NP-трудность общего случая обходим ограничением задачи).
- `texture_budget()` (`graph_frame.rs:75`) из метрики становится
  проверяемым ограничением в тестах.

Гейт: proptest — случайные подмножества enabled-пассов: пик никогда не
превышает бюджет либо ошибка с именем ресурса; юнит — бюджет превышен →
ошибка, а не паника/OOM.
Откат: `Budget::unbounded()` → поведение S3.

### S5 — один scheduler, без extract-фазы (§28.2)

Цель: рендер — ECS-системы над лентами (`Res<Device>`, `Res<Queue>`,
`Res<SurfaceConfig>`), один мир, автопараллелизм по непересекающимся
доступам; CPU↔GPU — команды через `command_sync`, а не второй мир.
Подэтапы (каждый с собственным гейтом):

- **S5a**: device/queue/surface и пул текстур — singleton-компоненты в
  ECS; `RenderContext` разбирается на систем-параметры; `RenderGraph3D`
  худеет до конфигурации. Гейт: probe 0 отличий, тесты графа зелёные.
- **S5b**: автопараллелизм независимых пассов (rayon) по множествам
  доступов — паттерн «острова» из физики (G4/G7). Гейт: детерминизм
  Strong Confluence (`RAYON_NUM_THREADS=1` vs `=32`), probe 0 отличий.
- **S5c**: `.before()/.after()`-ордеринг поверх выведенных зависимостей.
  Гейт: bench против S1-пути на 9-пассовом графе — без регрессии.

Предпосылки: S2–S4, `command_sync` (уже есть), опыт GPU-пути физики G7.
Барьеры/layout transitions — wgpu делает сам (оговорка B1-R7): наш слой
отвечает за порядок, lifetime, пул и бюджет, не за синхронизацию.
GPU-бит-идентичность не обещается (урок G7 — документированная норма).

### S6 — решение о роспуске графа — ✅ ратифицировано (2026-08-19)

**Решение (вариант «реестр + отладочная проекция»)**: `RenderGraph`
понижен в статусе — из публичного способа объявлять пассы (это теперь
типы, S2–S5) во внутренний реестр объявлений + движок вывода layout +
носитель рантайм-состояния. Публичная ценность графа как артефакта —
**отладочная проекция**: `GraphLayout::mermaid()` рендерит уровни/пассы/
ресурсы/потоки, GitHub отрисовывает нативно (```mermaid в PR-ревью).
Компиляторная метафора: типы — исходный язык, `AccessDesc` — IR,
`RenderGraph` — таблица символов + планировщик, `GraphExecutor` —
бэкенд; builder — «ассемблер», задокументирован шимом с S3.

**Полный роспуск (builder → cfg(test), реестр в SystemSet, удаление
типа) отклонён**, причины:

1. **Паритет-оракул**: эталон-тест — дословный старый продакшн-код на
   builder'е; роспуск либо убивает его, либо оставляет «музейный»
   второй движок layout с двойной поддержкой навсегда, либо деградирует
   до golden-снапшотов без независимости.
2. **Роспуск иллюзорен**: остаток графа — кеш (S1), бюджет (S4), пул
   текстур, external views, culling — рантайм-состояние, которое не
   бывает проекцией типов; при роспуске оно переезжает, а не исчезает.
3. **Цель §28.1 уже достигнута**: у builder/culling/order_before ноль
   продакшн-потребителей (ревизия 2026-08-19) — ратифицируем факт,
   нечего «дораспускать».
4. **Цена/риск**: большой рефакторинг всей страховочной обвязки
   (паритет, golden, proptest, probe, бенчи) при нулевом
   функциональном выигрыше.

Дверь открыта: если фаза 6 (data-фронтенд) потребует консолидации
реестров — у неё будет второй живой житель и естественная форма
(`AccessDesc` как валюта). Контракт шедулера (5 правил) —
`docs/rendering/unified-scheduler.md`.

Уточнение (2026-08-23, после бэклога #4 аудита): с выносом механики в
`crates/schedule` вопрос «ликвидировать граф» распался на два разных.
**Граф-планировщик ликвидирован** — в `render_graph` не осталось своих
уровней/конфликтов/рёбер/`OrderError` (`layout_levels` — адаптер вызова
`bitset_level_plan`). Причины #2 и #4 выше относятся теперь только к
**оболочке**: доменное состояние (пул, лайфтаймы `[first_use, last_use]`,
бюджет S4, external views, encoders) и debug-проекция
`mermaid()`/`debug_dump()`; её сворачивание в набор систем с
типизированными ресурсами — задача Фазы C плана аудита
(`docs/quality/audit-2026-08-22.md`, §7), а причина #1 («музейный второй
движок layout») снята — движок один.

Доводка имени (2026-08-23, тот же день): оболочка получила
Фаза-C-долговечные имена — `render_graph.rs` → `frame_plan.rs`
(`RenderGraph` → `FramePlan`, `GraphLayout` → `FrameLayout`),
`graph_frame.rs` → `frame_exec.rs` (`GraphExecutor` → `FrameExecutor`,
`RenderGraph3D` → `RenderFrame3D`, `GraphIds` → `FrameIds`),
`graph_passes.rs` → `frame_passes.rs` (`GraphPass` → `FramePass`,
`GraphResource` → `FrameResource`, `ResourceKind::GraphOwned` →
`FrameOwned`); пример — `frame3d_probe`. Карта имён —
`docs/rendering/unified-scheduler.md` (блок «Переименование» в шапке).
Датированные разделы этого документа (S1–S6) пишут именами своего дня.

Срез 1b (2026-08-23, тот же день): из перечисления доменов оболочки в
уточнении выше обобщена mermaid-половина debug-проекции — доменно-
нейтральный проектор `ornis_schedule::MermaidDiagram` (уровни
подграфами, потоки рёбрами, строковые id/метки от фронтенда). Поверх
него два адаптера: `FrameLayout::mermaid()` (байтовый формат прежний,
пинится golden-тестом `mermaid_is_a_valid_projection`) и новая
`Schedule::mermaid()` (системы `S{i}` подграфами уровней, рёбра
`order_before` — стрелками). На оболочке остаются `debug_dump()`
(пул/слоты/спеки — домен) и runtime-домен из причины #2; причина #4
(цена/риск обвязки) не затронута — обвязка нетронута, формат не менялся.

Пересмотр после d4 (2026-09-07): `FramePlan` удалён полностью (−806
строк), `SystemSet` — единственный реестр деклараций рендера, движок
уровней один (`ornis-schedule::bitset_level_plan` общий для
`core::Schedule` и `TransientPool`). Решение S6 подтверждено: дальнейший
роспуск `SystemSet` в `Schedule` отклонён (доменное состояние пула /
разные пространства ключей / encoder-исполнение — детали в
`docs/rendering/unified-scheduler.md`, раздел «S6 — пересмотр после
d4»). Сближение с `Schedule` — через валюту `AccessDesc` и
паритет-оракул, не через ликвидацию типа.

### Anti-цели и оговорки

- **Не greenfield**: никакого нового крейта «scheduler» с нуля — только
  эволюция существующего графа (§28, «эволюционный путь»).
- **Не дублировать wgpu**: барьеры и переходы layout'ов уже делает wgpu;
  наш планировщик — порядок, lifetime, пул, бюджет.
- **Без syn-строк**: доступы — трейты и ZST-маркеры, не разбор имён
  методов в макросе (хрупкость удалённого макроса автопараллелизации, #246).
- **Детерминизм**: Strong Confluence гарантируется на CPU-путях; GPU —
  опционально, не бит-идентичен (норма G7).
- **Каждый этап откатываем** и не блокирует приоритеты a–d.

### Общий гейт каждого этапа

`cargo xtask quality` (fmt, clippy −D warnings, bca, test, audit, deny) +
probe-диффы (0 отличий для эквивалентных конфигураций) + обновление
этого приложения статусами и числами по факту (паттерн B1-R7/B2).
