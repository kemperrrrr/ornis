# Дизайн системы анимации (объектная + скелетная)

> Статус: фазы A–E в коде (`crates/animation`): веса, кроссфейд и маски слоёв
> — для скелета и для объектных треков (см. §5). `CUBICSPLINE` (Hermite по
> glTF 2.0) тоже в коде, не в будущих фазах. Дерево (`SkelTree`), motion
> matching, distance matching/warping и ragdoll (срезы 1–6) — сделаны,
> сверка §5 (2026-11-26, `2894db0`).
> Стык с glTF-лоадером описан в §4; соседние треки работают параллельно.
> Стиль ссылок — `файл:строка` от корня репозитория.

## 0. Что уже есть (точки опоры)

- `crates/render/src/scene.rs:39-46` — `TransformDesc { translation, rotation (x,y,z,w), scale }`.
  Единственный placement, который видит рендер.
- `crates/render/src/scene.rs:50-91` — `MeshDesc` (Sphere/Box/Plane/Cylinder/Custom);
  `as_custom` (`scene.rs:100-108`) — единственный путь нестандартной геометрии.
- `crates/render/src/extraction.rs:332-342` — экстракция читает три лейна
  (`TransformDesc`, `MeshDesc`, `MaterialDesc`); некомплект скипается, стаба нет.
  `model = T·R·S` собирается в `extraction.rs:378-382,429-433`,
  rotation нормализуется (`normalized_rotation`, `extraction.rs:673-681`).
- `crates/render/src/renderer.rs:198-205` — `InstanceData { model_matrix, normal_matrix, material_index }`:
  объектная анимация укладывается в существующий инстансинг без изменений шейдеров.
- `crates/core/src/gameplay.rs:46-52` — `Position(Vec3)` (gameplay-перемещение),
  `Velocity` (`gameplay.rs:31-37`); `physics_push` (`gameplay.rs:268-296`, fixed)
  и `transform_update` (`gameplay.rs:305-351`, frame, сейчас residual=0) пишут
  только `Position`, никогда `TransformDesc`.
- `crates/app/src/lib.rs:202-249` — `BodyToTransformSystem`: единственный писатель
  `TransformDesc` сегодня; читает `RigidBody`, пишет `Position` + `TransformDesc`
  (доступы — `lib.rs:209-215`). Кадр: `GameWorld::frame` (`crates/app/src/game_world.rs:135-138`)
  = `run_frame` + `frame_upload`; вставка сцены — три лейна (`game_world.rs:141-152`).
- Скедулер: `SystemAccess` (`crates/core/src/schedule.rs:168-177`),
  `reads_lane/writes_lane` (`schedule.rs:197-207`), enforcement на границе
  `read_lane/write_lane` (`smart_store.rs:285-320`, проверки `schedule.rs:415-439`).
  Стадии `PreUpdate → Input → Gameplay(fixed) → PostFrame → Last` (`crates/core/src/engine.rs:265-310`),
  порядок `run_frame` (`engine.rs:794-833`; между `PostFrame` и `Last` применяется очередь
  отложенных структурных опсов — R4, #115); fixed-кап `DEFAULT_MAX_FIXED_STEPS_PER_FRAME=8`
  (`engine.rs:11-15`).
- `crates/core/src/mutation.rs:37-48` — `Mutation::Set` (JSON через реестр);
  `apply_mutations` (`mutation.rs:89-100`) — только между кадрами, не из систем.
  `MutationProducer` (`mutation.rs:178-182`), `MutationBus` (`mutation.rs:191-277`),
  `MutationTick` (`mutation.rs:286-306`) — раз в кадр, `PostFrame`, читает `Time`.
- Residency: `DataResidency { CpuOnly, GpuOnly, Both }` + `ResidencyTracker`
  (`crates/core/src/command_sync.rs:13-88`) — переиспользовать для skinning-буферов.
- Аплоад мешей: `upload_mesh_data` (`crates/render/src/mesh_upload.rs:85-106`),
  `custom_vertices` (`mesh_upload.rs:147-151`), per-frame кеш по `soup_hash`
  (`mesh_upload.rs:159-197`). CPU-скиннинг ляжет на этот же путь.
- Слот лоадера: `PROJECT_REVIEW.md:2184` — `.gltf → MeshLoader` (пока пусто;
  `gltf`/`Skeleton`/`skin` в `crates/` отсутствуют — проверено grep).
- Хранилище: `SmartStore` (`crates/core/src/smart_store.rs:119-123`) —
  hot-лейны (`RwLock<ComponentStore>`, dense `data/entities`, `component_store.rs:36-44`),
  cold-лейны (`smart_store.rs:180-238`), `Pack` (`smart_store.rs:363-384`).

## 1. Объектная анимация

### 1.1. Данные

- `AnimClip` — **холодный** компонент/ресурс (клип меняется редко, сэмплируется часто):
  имя, длительность, `loop: bool`, треки `Vec<AnimTrack>`.
  `AnimTrack { entity: Entity, rest: JointTrs, translation: KeyTrack<Vec3>, rotation: KeyTrack<Quat>, scale: KeyTrack<Vec3> }`,
  где `rest` — авторский TRS узла (RESET, фаза E).
  Ключи: `(time: f32, value)` отсортированы; интерполяция — lerp для T/S, slerp для R.
  Хранить в cold-лейне (`register_cold`, ср. `smart_store.rs:180-192`) или ресурсе
  `Assets<AnimClip>`; решение — cold-лейн на сущность-плейлист + ресурс-таблица для
  разделяемых клипов (как `materials` dedup в `extraction.rs:580-593`).
- `AnimPlayer` — **горячий** лейн на анимируемой сущности:
  `{ clip: ClipId, time: f32, speed: f32, weight: f32, playing: bool }`; `weight` — фаза E:
  поза `rest + weight·(поза − rest)`.
  `Clone + Send + Sync` (требование `smart_store.rs:114-116,144-149`).

### 1.2. Сэмплирование и куда пишется

- Система `anim_sample`, **только `Stage::PostFrame`** (variable `Time`, не `FixedTime`):
  визуальная поза не должна умножаться на число fixed-сабстепов
  (тот же аргумент, что у `MutationTick`, `mutation.rs:279-286`).
  Читает `Time::elapsed_seconds/delta_seconds` (`engine.rs:23-64`), продвигает
  `player.time += dt * speed`, сэмплирует трек, пишет результат.
- **Куда пишется — решение:**
  - рендеримые сущности (есть `MeshDesc`): писать **`TransformDesc.translation/rotation`**
    напрямую (scale — только если трек его содержит, иначе не трогать, чтобы не
    затирать размер из `EntityDesc`). Причина: экстракция читает только
    `TransformDesc` (`extraction.rs:332-342`); `Position` рендер не видит.
  - зеркало в `Position`: писать тогда и только тогда, когда лейн уже существует
    на сущности (как делает `body_to_transform`, `app/src/lib.rs:231-239`:
    `get_mut` → обновить, иначе `insert`). Не создавать `Position` ради анимации —
    иначе раздуваем лейн и ломаем `position_count`/снапшоты (`gameplay.rs:72-78`).
  - сущности без `MeshDesc` (чистый gameplay-маркер): писать `Position`.
- **fixed vs frame:** объектная анимация — frame-only. Исключение — root motion,
  влияющий на геймплей/физику: он идёт не через `anim_sample`, а через существующий
  fixed-путь (`Velocity` → `RigidBody`, `app/src/lib.rs:150-198`): сэмплер пишет
  displacement в `Velocity`, интеграция остаётся в `physics_push`/солвере.
  Визуальный остаток (качание без перемещения) — в `TransformDesc` поверх.
- Порядок: после `body_to_transform`. Сущность с `RigidBody` — физика авторитетна:
  `anim_sample` пропускает такие сущности (проверка наличия `RigidBody` в лейне),
  кроме root-motion-канала (см. выше). Явное ребро
  `order_before("body_to_transform", "anim_sample")` для детерминизма уровней
  (механика рёбер — `schedule.rs:506-539`).

### 1.3. Доступы `anim_sample`

```text
reads:  Time, SmartStore
reads_lane:  AnimPlayer, AnimClip (или ресурс клипов), RigidBody (только наличие)
writes_lane: TransformDesc, Position (условный mirror — декларировать оба,
             писать по наличию лейна; enforcement требует writes_lane для записи,
             schedule.rs:410-439)
```

Конфликты: WaW с `body_to_transform` по `TransformDesc`/`Position` → разные уровни,
порядок — явным ребром. С `audio_listener_sync` (уже упорядочен после
`body_to_transform`, `crates/audio/src/bridge.rs:110`) — добавить ребро
`anim_sample → audio_listener_sync`, чтобы слушатель слышал финальную позу.

## 2. Скелетная анимация

### 2.1. Данные (новые лейны)

- `Skeleton` (hot, на корне скелета): `{ parents: Vec<i32>, inverse_bind: Vec<Mat4>, joint_names: Vec<String> }`.
  Топология неизменяема после загрузки; хранить `parents`/`inverse_bind` в `Arc<...>`
  внутри компонента, чтобы клонирование лейна (`ComponentStore: Clone`) не копировало массивы.
- `JointPose` (hot, на корне): `Vec<Mat4>` — локальные→модельные матрицы суставов,
  выход сэмплера, вход скининга. Длина = числу суставов; кап `MAX_JOINTS=128`
  (uniform/storage-лимит будущего GPU-пути; превышение — ошибка загрузки, не тихий дроп).
- `SkinnedMesh` (hot, на меше): `{ skeleton: Entity, joints: Vec<[u16; 4]>, weights: Vec<[f32; 4]>, positions/normals/uvs/indices (Arc) }`.
  Веса нормализованы при загрузке (`sum=1`, иначе нормировать; нулевая сумма → `(1,0,0,0)` на joint 0).
  Лимит — 4 влияния (glTF-стандарт `JOINTS_0/WEIGHTS_0`).
- `SkelClip` (cold): `{ duration, tracks: Vec<JointTrack> }`,
  `JointTrack { joint: u32, t: KeyTrack<Vec3>, r: KeyTrack<Quat>, s: KeyTrack<Vec3> }`.
- `SkelPlayer` (hot): как `AnimPlayer` + `clip: ClipId`; бленд двух клипов — фаза E
  (сделано, поле `weight`).

Отдельный `joints-лейн` на каждый сустав-сущность — **отклонено**: суставы как сущности
раздувают аллокатор и экстракцию (каждый сустав — не рендеримая сущность, но попадает
в итерацию `transforms`, `extraction.rs:351`); плоский `JointPose`-вектор на корне
дешевле и дружит с одним GPU-буфером.

### 2.2. Сэмплер-система `skel_sample` (`PostFrame`)

1. Прочитать `SkelPlayer.time`, сэмплировать каждый `JointTrack` (lerp/slerp).
2. Композиция `local = T·R·S` (та же конвенция, что `Transform::matrix`,
   `render/src/transform.rs:35-39`), затем проход по `parents`:
   `model[j] = model[parent] * local[j]`, корень — `* TransformDesc` сущности.
3. Записать `JointPose` целиком (swap вектора, не поэлементно — один `write_lane`).
4. Финальные skinning-матрицы `joint_matrix[j] = model[j] * inverse_bind[j]` —
   считать в скининг-проходе, не в сэмплере (сэмплер — поза, скининг — вершины).

Доступы: `reads Time, SmartStore; reads_lane: SkelPlayer, SkelClip, Skeleton, TransformDesc;
writes_lane: JointPose`. Уровни: после `anim_sample` (разные лейны — параллельны,
но явное ребро для стабильности mermaid), до скининга.

### 2.3. CPU vs GPU скининг (решение с учётом residency)

- **Фаза 1 — CPU-скининг** (единственный путь до GPU-фазы):
  система `skel_skin_cpu` (`PostFrame`, после `skel_sample`) читает `JointPose` +
  `SkinnedMesh`, считает `v' = Σ w·M[j]·v` (позиции и нормали — `M` для нормалей
  через inverse-transpose 3×3, как `normal_matrix` в `extraction.rs:387`),
  кладёт результат в per-frame `custom_cache`-подобный буфер и публикует через
  существующий `CustomMeshEntry`-путь (`extraction.rs:51-64`): вершины уже
  в мировых координатах, `instance.model_matrix = IDENTITY`.
  Плюс: ноль изменений шейдеров/пайплайнов; минус: upload каждый кадр
  (`create_buffer_init` цена, ср. `mesh_upload.rs:90-99`).
- **Фаза 2 — GPU-скининг:** `joint_matrix` публикуется как storage-буфер
  (один на скелет, `MAX_JOINTS` записей), вершинный шейдер делает
  `Σ w·M[j]·v` для позиций и тангентов; нормали — `Σ w·inverse_transpose(M[j])·n`
  (тот же вырожденный fallback, что CPU). Residency-протокол (`command_sync.rs:13-88`):
  `skel_sample` → `mark_cpu::<JointPose>()`; render-submit при `needs_cpu_to_gpu`
  заливает буфер и `mark_both`; CPU-скининг при `Both` пропускается.
  Пока GPU-пути нет — весь `SkinnedMesh`-лейн `CpuOnly` по умолчанию
  (`ResidencyTracker::get`, `command_sync.rs:62-67`), что честно отражает реальность.
- Выбор пути — per-skeleton флаг, не глобальный: маленькие скелеты могут оставаться
  на CPU (меньше latency одного кадра), толпа — на GPU. Эвристика по умолчанию:
  CPU при `joints ≤ 32 && vertices ≤ 4k`, иначе GPU (когда появится).

Экстракция: `SkinnedMesh`-сущности **не** идут в shared `instances`
(размер нельзя запечь в `model_matrix`, ср. `extraction.rs:401-441`) —
только в `custom_meshes`-лейн с флагом `skinned: bool` (расширение `CustomMeshEntry`,
аддитивно). `max_mesh_params` их игнорирует (как `Custom`, `extraction.rs:472-474`).
Неполный скелет (нет `Skeleton`/`JointPose`/`SkelClip`) — скип со счётчиком
в `ExtractionStats` (новый `skipped_bad_skin`, рядом с `skipped_bad_custom`,
`extraction.rs:290-311`), без стабов.

## 3. Интеграция с schedule

| Система | Стадия | reads | reads_lane | writes_lane |
|---|---|---|---|---|
| `anim_sample` | PostFrame | `Time`, `SmartStore` | `AnimPlayer`, клип, `RigidBody` (наличие) | `TransformDesc`, `Position` |
| `skel_sample` | PostFrame | `Time`, `SmartStore` | `SkelPlayer`, `SkelClip`, `Skeleton`, `TransformDesc` | `JointPose` |
| `skel_skin_cpu` | PostFrame | `SmartStore` | `JointPose`, `SkinnedMesh` | (публикация в frame-payload, не лейн; либо `writes` на `Mutex<SkinUpload>`-ресурс) |

- Все три — `engine.schedule_mut()` / `add_stage_system(PostFrame)` (ср. `MutationTick`,
  `mutation.rs:340-343`). Никаких fixed-систем: поза — variable.
- Рёбра: `body_to_transform → anim_sample → skel_sample → skel_skin_cpu →
  audio_listener_sync`. Регистрация в этом порядке + `try_order_before` страховка
  (паттерн `gameplay.rs:187-190`, `audio/bridge.rs:110`).
- Уровни выводит планировщик из доступов (`Schedule::levels`, `schedule.rs:569-574`);
  конфликты только по `TransformDesc`/`Position` (anim vs body) — skel-системы
  по своим лейнам параллельны со всем остальным.
- Детерминизм: сэмплирование — чистая функция `(clip, time)`; `time` из
  `Time::elapsed_seconds` (монотонно, `engine.rs:55-64`). Параллелизм внутри системы —
  только через `capture_access_frame` / `AccessFrameCapture::install`
  (`schedule.rs`), ручной `rayon::scope` без capture запрещён.
  Макрос `#[smart_pipeline]`, который раньше ставил эту пару сам, удалён (#246).
- GameWorld: `frame` без изменений — экстракция после `run_frame`
  автоматически видит финальные позы. Регистрация — через
  `Engine::add_stage_system(Stage::PostFrame, …)` (словарь `GameStage`
  удалён 2026-09-22, остался только `CoreStage`).

## 4. Стык с glTF-треком (что должен дать лоадер)

Лоадер (слот `PROJECT_REVIEW.md:2184`) — единственный, кто парсит glTF; анимация
потребляет только готовые лейны. Контракт загрузки:

1. **Меш:** `positions`/`indices` (+ `NORMAL`/`TEXCOORD_0` если есть, иначе как
   `custom_mesh_data`: нормали пересчитать, uv — box-проекция, `mesh_upload.rs:108-134`)
   → `SkinnedMesh` (+ `MeshDesc::Custom`-совместимый soup для CPU-фолбэка).
2. **Скелет:** `skins[0]` → `Skeleton { parents (из `nodes` иерархии),
   inverse_bind (из `inverseBindMatrices`, при отсутствии — identity),
   joint_names, rest (TRS узла скина) }`; `skeleton` — сущность-корень (обычно glTF-`node` со `skin`).
3. **Веса:** `JOINTS_0` (u8/u16 → u16) + `WEIGHTS_0` → `joints`/`weights`,
   нормализовать; >4 влияний — оставить топ-4 с перенормировкой + warn в stderr
   (паттерн `RenderLights::from_scene`, `extraction.rs:153-168`: лог раз при загрузке,
   не per-frame).
4. **Клипы:** `animations[]` → `SkelClip` каждый: `input` (times) + `output`
   (translation/quaternion/scale) по `channel.target.path`; интерполяция:
   `LINEAR`, `STEP` и `CUBICSPLINE` (Hermite по glTF 2.0). Импорт —
   `crates/gltf/src/anim.rs` (`LoadedKeyTrack::cubic`; битые каналы —
   `skipped_cubicspline`); сэмплер — `crates/animation/src/lib.rs:154-162`
   (`Interpolation::Cubic`, базис `hermite_*` в `:292-322`); стык —
   `crates/app/src/anim_wiring.rs:203-219` (`with_interpolation`).
   Объектные треки (анимация `node` без `skin`) → `AnimClip`/`AnimTrack`
   с привязкой к сущности лоадера; `AnimTrack::rest` ← TRS узла (RESET, фаза E).
5. **Сущности:** лоадер создаёт: корень (`TransformDesc` из node-TRS + `Skeleton` +
   `JointPose::identity` + `SkelPlayer` на клип 0 paused) и меш-сущности
   (`SkinnedMesh { skeleton: root }`). Маппинг `node_index → Entity/joint`
   лоадер держит у себя, наружу не торчит.
6. **Ошибки:** нет `inverseBindMatrices` → identity; нет `skin` но есть анимация
   нод → только `AnimClip`; меш без `JOINTS_0` → обычный `Custom` (скип скининга,
   не ошибка). Невалидный soup — та же честность, что `UploadError`
   (`mesh_upload.rs:17-25`): скип сущности, счётчик, без стабов.

## 5. Фазы внедрения (оценка)

- **Фаза A (S): объектная анимация.** Лейны `AnimClip`(cold)+`AnimPlayer`(hot),
  `anim_sample` (PostFrame, доступы §1.3), рёбра `body_to_transform → anim_sample →
   audio_listener_sync` в плане `CoreStage::PostFrame`. Критерий: сфера ездит по ключам,
  физическая сущность игнорируется аниматором, экстракция без новых счётчиков.
- **Фаза B (M): скелет + CPU-скининг.** Лейны `Skeleton`/`JointPose`/`SkinnedMesh`/
  `SkelClip`/`SkelPlayer`, `skel_sample` + `skel_skin_cpu`, `CustomMeshEntry.skinned`,
  `ExtractionStats.skipped_bad_skin`, кап `MAX_JOINTS=128`. Критерий: glTF-куб
  с 2 костями гнётся, bad-skin скипается со счётчиком.
- **Фаза C (M): glTF-стык.** Лоадер реализует контракт §4 (в своём треке);
  здесь — только приёмка: скелет/веса/клипы из файла доезжают до фаз A/B.
  Критерий: один настоящий `.gltf` (робот/куб) играет `LINEAR`-клип.
- **Фаза D (L): GPU-скининг.** Joint-storage-буфер, вершинный шейдер
  `Σ w·M·v`, residency-протокол §2.3, per-skeleton выбор CPU/GPU, удаление
  per-frame upload с hot-пути. Критерий: паритет картинки CPU vs GPU
  (tolerance как в `docs/WASM_PIXEL_E2E.md`, раздел «Golden tolerances»: mean ≤ 2/255), upload/кадр → 0
  при статичной позе (`Both`).
- **Фаза E (M, опционально): бленд/маски.** `weight` в плеерах, кроссфейд N→M кадров,
  верх/низ маски; иерархия `Parent` + `GlobalTransform` для
  не-скелетных ригов. Только после D. `CUBICSPLINE` в эту фазу не входит:
  уже реализован (контракт §4; импорт, сэмплер, wiring).

  **Статус (скелет, сделано):** модель детерминированная, как в Godot: отсутствующий
  канал читается как покой кости — её локальный TRS из узла скина (как
  rest-поза Skeleton в Godot; `Skeleton::rest`, при импорте из `LoadedSkin.rest`),
  игрок с весом `w` даёт
  `покой + w·(поза − покой)`, без состояния между кадрами. Кроссфейд — `SkelFade`
  на корне: внешний игрок живёт своими часами, прогресс линейный,
  `Animator::play_crossfade`; `play` и `stop` отменяют фейд. Слои — стек
  `SkelLayerStack` на корень (снизу вверх) и холодный `JointMask` по суставам:
  каждый слой лерпит поверх позы ниже с весом `layer_weight·mask[j]`;
  длина маски не совпадает с числом суставов → скип со
  счётчиком. Скелетный покой — identity только для скелетов без авторского rest
  (`Skeleton::new` по умолчанию).

  **Объектные треки (`AnimPlayer`), сделано:** вариант A — явный RESET (T/R/S узла)
  на каждом `AnimTrack::rest`, как RESET в Godot; импорт glTF заполняет его из узла
  (`LoadedAnimTrack::rest`). `AnimPlayer::weight` работает по тому же правилу, что и
  скелет: `rest + w·(поза − rest)`. Кроссфейд объекта — горячий `AnimFade` на
  сущности (внешний `AnimPlayer` — `from`, его часы идут до конца фейда). Канал, которого
  не дал ни один игрок, не пишется (как раньше у объектов). Слои и фейды входят
  типизированно через фасад `anim_wiring` (`set_skel_layers` ставит весь стек
  `SkelLayerStack` сразу — замена, не добавление; `fade_to_clip`).

  **Дальше (сверено по коду 2026-11-26 на `2894db0`):**

  1. **Прод-доступность фазы E.** У `Animator::play_crossfade`, `SkelLayer`,
     `JointMask` и `AnimFade` нет ни одного нетестового вызывателя — только
     регистрация лейнов (`crates/app/src/anim_wiring.rs:395-400`). Пока так,
     `qual:api` на `Animator::play_crossfade` остаётся обещанием, а не фактом.
     **Шаги 1–2 сделаны (2026-10-21, #179):** `play_crossfade` и `AnimFade`
     получили прод-вызов (`GameWorld::play_animation` → фасад
     `anim_wiring::play_crossfade`), `qual:api` с `Animator::play_crossfade`
     снят; `SkelLayer`/`JointMask` прод-вызывателя пока не имеют (ждут шага 3).
     **Шаг 3 (2026-10-22, #180):** стек `SkelLayerStack` сделан (п. 3),
     `set_skel_layers` ставит весь стек через типизированный вход фасада
     (`crates/app/src/anim_wiring.rs:581`). **Прод-вызыватель есть:**
     `examples/anim.rs:257` (`world.entity_mut(skel_root).set_skel_layers(...)`
     ставит upper-body слой жеста на манекен).
  2. **Общий `Animator`-фасад.** `Animator` (`crates/animation/src/animator.rs:26`,
     методы воспроизведения `:93-139`) ведёт только скелетный плейлист
     (`play`/`play_crossfade`/`pause`/`stop`/`set_looping`);
     у объектов — лишь `set_playing`/`rewind_player` (`crates/app/src/anim_wiring.rs:334,352`).
     Нужен `play_crossfade` для `AnimPlayer` и типизированный вход для `SkelLayer`/`AnimFade`,
     чтобы §5 не требовал прямой вставки в лейн. Решение (2026-10-19): фасад в
     `crates/app/src/anim_wiring.rs`, а не расширение `Animator` — см. п. 10.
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
  4. **Кампания «события/IK/ретаргет/root motion» — в работе (2026-10-25,
     #180 слоями).** Бленд-дерево и state machine из этого списка уже
     сделаны (п. 7); размороженный остаток идёт по §8 (порядок: события →
     IK → ретаргет → root motion, гейт B закрыт). Ретаргет играет деревья;
     root motion собирает кроссфейд, листья и слои (§8.3–§8.4). **Морфы (#153)
     реализованы** (`MorphWeights`, `MorphTarget`, `MorphTargets` (cold),
     `apply_morphs`, `weights`-канал, `MorphSampleSystem`, GPU
     compute-prepass `ornis-gpu-morph` — без рукописного WGSL, морфы до
     скиннинга, top-N=8, один морф-буфер на цвет и тень) — отдельным issue,
     в кампанию не входят.
  5. **Перф-бэклог горячего пути. ✅ Сделано (2026-10-21) + перф-аудит
     (2026-10-28).** Битовая маска `FrozenBits` (O(1) skip-тест) вместо
     линейного `frozen.contains`; пер-кадровые буферы путей переиспользуются
     через `AnimScratch` (объектный и скелетный пути, дерево, eff-walk, IK,
     root motion — разовый кадр при устоявшейся сцене не аллоцирует).
     Аудит горячего пути с границами сложности, принятыми событийными
     аллокациями и точками замера —
     `docs/quality/anim-core-perf-audit-2026-10-28.md`.
  6. **Ragdoll — срезы 1–6 ✅.** Дизайн: `docs/ragdoll-design.md`. Модель
     `RagdollDesc`/`RagdollBone`/`RagdollMode` живёт в `ornis-animation`
     (`crates/animation/src/ragdoll.rs`), шов — `ragdoll_wiring` в
     `ornis-app`. Срез 1 — модель и привязка; срез 2 — физика → анимация
     (`sample_local`, бленд в `finish_pose` по `RagdollBlend`); срез 3 —
     анимация → физика (фикс-тик ABA, приводы `w < 1`); срез 4 — контракт
     фасада и детерминизм-тесты; срез 5 — контакты (связка ABA с SI-миром,
     `ragdoll_proxy_sync` → `ragdoll_sync`); срез 6 — G5-путь
     (`set_ragdoll_g5`, `RagdollChain::G5`, ragdoll-design §11). База в
     физике: `crates/physics/src/articulated.rs` (Featherstone ABA) и
     `crates/physics/src/joint.rs` (G5).
  7. **Animation tree (бленд-дерево / граф переходов) ✅.** `SkelTree` /
     `SkelTreePlayer` (`crates/animation/src/tree.rs`): `TreeNodeDef` —
     `Clip`, `Blend1d`, `Blend2d`, `Freeform2d`, `Machine`, `Switch`
     (`tree.rs:111` и далее; модель — §7, freeform — §7.1 и
     `crates/animation/src/freeform.rs`). Управление — фасад
     `set_skel_tree`/`set_tree_param`. #191 закрыт (работа ушла в #180).
  8. **Motion matching ✅** (§8.5). `match_motion`
     (`crates/animation/src/motion_match.rs:115`) — детерминированный выбор
     кадра по квадрату ошибки модельных позиций feature-суставов и скорости
     корня; переход на выбранный кадр — `SkelInertia`
     (`crates/animation/src/blend.rs:101`): снапшот уходящего курсора гаснет
     за `duration`, слои поверх живьём, дерево-корни игнорируют.
  9. **Distance matching / motion warping ✅** (§8.5). `time_at_distance`
     (`crates/animation/src/motion_match.rs:161`) — фаза по пройденной
     дистанции корневого трека (ломаная ключей). `warp_weight`
     (`motion_match.rs:195`) — сила two-bone IK в окне контакта
     (`start`/`contact`/`end`); деформация позы — солвер §8.2, не второй.
     `warp_root_delta` (`crates/animation/src/motion_warp.rs:60`) доворачивает
     дельту корня к цели окна за `start..contact`.
  10. **Шаги разблокировки гейта (порядок; решение 2026-10-19).**
     - **Шаг 1 — фасад в `crates/app/src/anim_wiring.rs`** ✅ (2026-10-21,
       #179), рядом с
       `set_playing`/`rewind_player` (`:334,352`): `play_crossfade(store,
       entity, name, duration)` плюс типизированный вход для `SkelLayer`/`AnimFade`.
       Скелетная ветка делегирует в `AnimatorMut::play_crossfade` через
       `try_animator` (одна реализация фейда), объектная пишет `AnimFade`
       (и `AnimPlayer`) прямо на сущности. Топологии разные: каталог на корне
       с `targets: Vec<Entity>` (`crates/animation/src/animator.rs:26-31`)
       против плеера на самой анимируемой сущности, — поэтому один тип не
       объединяем, а ставим драйвер поверх каталога, как Godot `AnimationTree`
       над `AnimationPlayer` (общий базовый `AnimationMixer`) или Bevy
       `AnimationTransitions` отдельным компонентом от `AnimationPlayer`.
       Вход остаётся `anim_wiring`-ным и потому, что знание «обоих видов»
       уже там (`set_playing` пробует `SkelPlayer`, затем `AnimPlayer`).
     - **Шаг 2 — первый прод-вызывающий:** ✅ (2026-10-21, #179)
       `GameWorld::play_animation`
       (`crates/app/src/game_world.rs:149`) зовёт фасад `play_crossfade`.
       `EntityMut::animator()` — через `impl AnimatorAccess for EntityMut`
       (`game_world.rs:974`; метод по умолчанию —
       `crates/animation/src/animator.rs:363`).
     - **Шаг 3 — стек слоёв** (п. 3) тем же типизированным входом фасада.
       ✅ Сделано (2026-10-22, #180): `SkelLayerStack` (`crates/animation/src/blend.rs:63`)
       — стек `SkelLayer` на корень, снизу вверх, `set_skel_layers` заменяет
       стек целиком (`examples/anim.rs:257` — прод-вызыватель). Слои остаются
       только скелетными: `SkelLayer` — единственный тип слоя, объектного в
       модели нет.

  **Открытые пробелы и осознанные отказы (2026-11-26).** Морфы (blend
  shapes) — #153 (реализованы). Импорт FBX — #269 (открыт). Culling анимации
  (не скиннить и не анимировать невидимые объекты) — #236 (открыт).
  Слои остаются только скелетными: `SkelLayer` — единственный тип слоя,
  объектного в модели нет. FABRIK не нужен: CCD закрывает хвостовые цепи.

## 6. Осознанно НЕ делаем

- Суставы как ECS-сущности (см. §2.1 — раздувание итерации экстракции).
- Запись анимации в fixed-расписание (кроме root-motion через `Velocity`;
  поза — variable, иначе умножение на сабстепы).
- Анимационные выходы через `MutationBus`: JSON-кодек (`mutation.rs:10-14,89-100`)
  — тул/скрипт-шов, не hot-loop; сэмплер пишет лейны напрямую типизированно.
- Свой `Transform` (`render/src/transform.rs:7-14`) как лейн: рендер читает
  `TransformDesc`, второй placement-источник = рассинхрон.
- IK/ретаргет в фазах A–D; бленд-дерево/state machine — §7 (поверх E;
  сделаны); морфы (blend shapes) — реализованы (#153);
  импорт FBX — #269; culling анимации — #236.
  Дерево анимаций поверх стека слоёв — §7 (сделано).
  IK/ретаргет, события по ключам, motion matching, distance matching и
  warp — кампания §8 (сделана, #180); язык эффекторов look-at — §8.6.
  Слои остаются только скелетными: `SkelLayer` — единственный тип слоя,
  объектного в модели нет. FABRIK не нужен: CCD закрывает хвостовые цепи.
- Изменение `InstanceData`/шейдеров ради фаз A–C (объектная ложится в `model_matrix`,
  скиннинг — в `custom_meshes`).
- Тихие фолбэки: незагрузившийся скелет/вес/клип = скип + счётчик, никогда сфера-заглушка
  (честность как `skipped_bad_custom`, `extraction.rs:368-376`).

## 7. Дерево анимаций (модель)

Бленд-дерево/state machine живёт **поверх** фазы E: те же клипы, те же
правила смешивания, только вместо одного `SkelPlayer` на корень — граф
(`SkelTree`) и его горячее состояние (`SkelTreePlayer`).

### 7.1 Модель

- `TreeNodeDef` — нода графа (авторские данные, холодный лейн `SkelTree`):
  - `Clip { clip }` — лист: один клип, сэмплится по своему курсору;
  - `Blend1d { axis, children }` — 1-D бленд вдоль параметра `axis`
    (`TreeParam`: имя + default), `children` — позиции на оси + индексы
    дочерних нод;
  - `Blend2d { axes, children }` — 2-D бленд по двум разным параметрам
    `axes` (x, y), `children` — `TreeChild2d` (позиция `[x, y]` + индекс
    дочерней ноды) на полной решётке row-major: строки одного `y`, `x`
    строго возрастают и совпадают между строками, строки строго
    возрастают по `y`; вне решётки — clamp к ближайшему ребру/углу.
  - `Freeform2d { axes, children }` — **freeform** 2-D бленд: `children`
    — произвольные **различные** точки плоскости (скорость × направление
    и т.п.), решётка не нужна; до `FREEFORM_MAX_POINTS` (16) точек.
    Точки триангулируются **один раз при установке** в `FreeformCache`
    (кэш в `SkelTreePlayer`, пересобирается каждым `set_skel_tree`;
    кадр только ищет содержащий треугольник — без пересчёта
    триангуляции и без аллокаций). Дерево заменяется **только через
    `set_skel_tree`**: прямая запись `SkelTree` в lane кэш не
    пересобирает — с другим числом точек кадр читает bad skin, с тем же
    числом отвечает по устаревшей триангуляции (ошибка вызывающего).
    Триангуляция — детерминированное
    множество Делоне («пустая описанная окружность», детерминанты в f64;
    кокруговые наборы — символическое возмущение SoS: знак теста по
    лексикографически наименьшей точке четвёрки, а не по порядку
    входа, поэтому из двух диагоналей выживает ровно одна и для
    любого числа кокруговых точек треугольники разбивают оболочку без
    дыр и перекрытий — непрерывность по общим рёбрам выполняется;
    допуск кокруговости относительный — `span⁴·1e-6`, покрывает
    округление f32 координат, например октагон из `cos 45°`), веса — барицентрические
    по углам треугольника, содержащего значение; на ребре выпуклой
    оболочки/углу — ребро/угол, **вне выпуклой оболочки — clamp к
    ближайшему сегменту оболочки** (линейно вдоль него; тот же принцип
    «вне — ближайший владеет», что у `Blend2d`); вырожденные случаи
    стабильны и задокументированы: коллинеарный набор деградирует в
    свой отрезок оболочки, из одной точки — эта точка, пустой список —
    rest. Непрерывность по общим рёбрам триангуляции сохраняется.
    Повторяющиеся точки или больше `FREEFORM_MAX_POINTS` — битое
    дерево (отказ на установке, bad skin на вычислении).
- Порядок нод = порядок вычисления: `Blend1d`/`Blend2d`/`Freeform2d` ссылается только
  на более ранние ноды, последняя нода — корень дерева. Так обход без
  рекурсии и без стека в горячем пути.
- `SkelTreePlayer` — горячий лейн на том же корне: значения параметров +
  курсоры листьев (по одному на `Clip`-ноду, в порядке нод). Единственное
  состояние дерева — часы курсоров и выставленные хостом параметры; поза
  никогда не возвращается в следующий кадр (контракт фазы E).

### 7.2 Веса blend1d/blend2d и фолд поз

- `blend1d_weights(children, value, out) -> n` — детерминированные веса:
  активны не более двух соседей, веса в сумме дают 1; вне диапазона оси
  позу целиком берёт ближайший конец; ровно на позиции — её нода; при
  равных соседних позициях выигрывает более поздняя. Пустые `children` =
  rest-поза. Общая сегментная логика оси живёт в `axis_weights`
  (приватный helper; `blend1d_weights` — его обёртка).
- `blend2d_weights(children, value: [f32; 2], out) -> n` — билинейные
  произведения до четырёх углов ячейки решётки (сумма 1; ровно на линии
  решётки — её строка/столбец; вне решётки — ближайший край/угол;
  пустой список — `0` = rest). Кол-во колонок выводится из первого ряда
  по `position[1]`, хвост (неполная строка) игнорируется
  детерминированно.
- Веса freeform-бленда — слоты: до трёх `(node, вес)` углов
  содержащегося треугольника (барицентрические, сумма 1, нулевые углы
  выбрасываются); вне оболочки — ближайшее ребро (два веса); пустой
  слот = rest. Кадр читает установочный `FreeformCache` из §7.1
  (детерминированный порядок троек кэша — «первый содержащий
  треугольник»), триангуляция на кадре не пересчитывается и
  аллокаций нет. Кэш строится из тех же `children`, что и узел:
  при несовпадении числа точек кэш читается как bad skin (отказ),
  а не индексируется мимо детей.
- N-way фолд (`BlendedPose::fold_pose`): аккумулятор стартует из rest и
  подмешивает позы по очереди с перенормировкой `w / Σw` — двухвходовой
  случай точно совпадает с `mix_towards` (тот же lerp/slerp), один вход
  читается как поза целиком. Порядок фолда фиксирован (порядок нод), итог
  детерминирован.

### 7.3 Горячий путь

Оценка дерева (`eval_tree`) пишет по одной scratch-позе на ноду (буферы
переиспользуются между кадрами, `fit_tree_poses` — только рост), корень
(последняя нода) становится базовой позой: поверх неё идёт обычный стек
`SkelLayerStack` (общий `overlay_layers` с player-путём), затем без
изменений `compose_model_matrices` + `node_poses` (контрибьюторы — клипы
всех листьев). Управление — типизированный фасад `set_skel_tree` /
`set_tree_param` / `clear_skel_tree`; корень с деревом игнорирует
`SkelPlayer` на той же сущности (его часы даже не шагают), снимает
летящий `SkelFade` при установке, а playback-входы
(`fade_to_clip`/`play_crossfade`/`play_animation` и статусы
`resume_animation`/`pause_animation`/`stop_animation`) отвечают
`PlaybackError::TreeDriven`, пока `clear_skel_tree` не вернёт корень
проигрывателю. `set_skel_tree` отклоняет битое дерево сразу (неизвестный
`ClipId` листья — проверка как у `fade_to_clip`, ось без параметра,
не строго возрастающие или не-конечные позиции, неполная решётка или
совпадающие оси blend2d,
не-конечные default'ы); то же
нарушение, найденное в горячем пути (включая не-конечный параметр),
читается как bad skin: корень не публикуется, счётчик растёт — никаких
усечённых смесей и отравленных NaN-весов. Контракт детей проверяется
полностью (все дети, не только активные), чтобы кривое дерево не меняло
вердикт от значения параметра.

### 7.4 State machine

Состояние — это нода дерева: `TreeNodeDef::Machine` держит `states`
(индексы более ранних нод), `initial` и список `TreeTransition`. Переход
`{from, to, when, fade}` срабатывает, когда машина стоит на `from` и
`when` (`TreeCond`: сравнение живого параметра с порогом через
`TreeCmp::{Greater, Less}`) истинно; первый совпавший переход в списке
побеждает. Кроссфейд — механика `SkelFade`: линейный прогресс, часы
ушедшего состояния продолжают идти, неположительный `fade` режет сразу.
Летящий кроссфейд **никогда не прерывается** — условия перепроверяются
только после его завершения (стабильность входа в состояние).

Горячее состояние — `SkelTreePlayer::machines` (курсор на ноду-машину:
текущее состояние, уходящее состояние и часы фейда), шагается в общем
`advance_tree_players`; установка дерева (`set_skel_tree`) сбрасывает
машины на `initial`. Петля `from == to` разрешена: перезапускает
кроссфейд состояния в себя после каждого завершения (пустая смесь —
вреда нет, условие остаётся живым). Оценка (`eval_tree`) читает готовые
позы состояний и
выдаёт позу машины: чистое состояние целиком или их смесь по прогрессу
фейда. Контракт машины (непустые состояния, ссылки на более ранние ноды,
`initial` и переходы в пределах `states`, конечные пороги и `fade`,
конечный живой параметр условия) проверяется целиком каждый кадр и при
установке — нарушение читается как bad skin. Дерево с машиной может
смешивать бленды и машины произвольно: ноды выполняются в порядке
нумерации, корень — последняя нода.

### 7.5 Метки и синхронизация

Именованные метки клипа (`SyncMark`: имя + нормализованная позиция `at` в
цикле `[0, 1)`; каталог `ClipSyncMarks` — холодный лейн по `ClipId`)
выставляются типизированным входом `set_clip_sync_marks(store, clip, marks)`
(пустой список — снять метки). Метки — авторские данные: хост подписывает
контакты шага (`foot`), и переход машины выравнивает фазы циклов.

Когда переход машины срабатывает (семантика §7.4), каждый зацикленный лист
входящего состояния берёт фазу у первого листа уходящего состояния (в
порядке нод), чей клип разделяет с ним имя метки: курсор входящего листа
переставляется так, что следующие попадания в метки общего имени у обоих
клипов случаются в один момент времени (сетка — первая метка имени в
порядке автора; уходящий клип задаёт, сколько времени осталось до его
ближайшего попадания). Так walk→run не дёргает шаг: оба цикла держат общий
контакт.

Правила и границы:

- выравнивание — однократно, в момент срабатывания перехода (включая
  мгновенный рез при неположительном `fade`); летящий кроссфейд часы не
  переставляет;
- лист без пары (нет общего имени, нет меток, не зациклен, нет живого
  клипа или его цикл неположителен) не трогается; лист, живущий в обоих
  состояниях, тоже не трогается — это те же часы, self-loop (`from == to`)
  фазу поэтому не меняет;
- метки живут только на пути деревьев: `fade_to_clip`/`play_crossfade` часы
  не переставляют;
- состояние по-прежнему — только часы курсоров: перестановка времени —
  чистая функция меток и текущих часов, кадры повторяемы.

`set_clip_sync_marks` отклоняет неизвестный `ClipId` и кривые метки (пустое
имя, `at` вне `[0, 1)` или не-конечный) и ничего не пишет. Метки, попавшие
в лейн мимо фасада, заранее не санитизируются — hot path пропускает
не-конечный `at` и не выравнивает по нему.

### 7.6 Дальше

1. ✅ Модель и blend1d-примитивы (веса, фолд поз) + blend1d в горячем пути.
2. ✅ State machine: состояния = ноды, переходы по условиям на параметрах,
   кроссфейд между состояниями (семантика `SkelFade`).
3. ✅ Метки/синхронизация (фаза клипа по меткам при переходах машин).
4. ✅ blend2d: `TreeChild2d` + `Blend2d`, билинейные веса, решётка
   row-major (валидация + hot path), метки/синхронизация на blend2d.
5. ✅ Switch: `TreeNodeDef::Switch` + `SwitchCursor` — селектор состояний
   по целочисленному параметру с кроссфейдом переходов (§7.7); метки и
   синхронизация на переходах, дерево играет и на ретаргете (§8.3).


### 7.7 Switch — селектор с кроссфейдом

- **Модель.** `TreeNodeDef::Switch { param, children: Vec<usize>, fade }`
  — селектор над более ранними нодами: живой параметр `param`, округлённый
  до ближайшего целого (половины — от нуля), выбирает вход `children`;
  значение вне покрытого диапазона клампится к ближайшему краю (как
  ось blend1d). `children` непусты и указывают только на более ранние
  ноды; `fade` — длина кроссфейда, конечная. Пустые `children` — битое
  дерево (bad skin), как пустые `states` машины: нода несёт курсор.
- **Курсор.** `SwitchCursor { child, from: Option<usize>, elapsed,
  duration }` — один на ноду `Switch`, в порядке нод (как `machines`);
  `set_skel_tree` сидирует `child` выбором из параметров-дефолтов.
- **Переходы — семантика `SkelFade`.** Стоящая нода при смене выбора
  стартует кроссфейд `from → child` длительности `fade`; не-позитивный
  `fade` режет сразу. Летящий кроссфейд **не прерывается**: новый выбор
  перепроверяется после завершения текущего (как guard'ы машины), уходящий
  вкладчик продолжает шагать. Курсоры листьев обоих поддеревьев
  перефазируются по [`ClipSyncMarks`] (§7.5) — тот же шов, что переходов
  машин.
- **Веса и ретаргет.** Эффективный вклад листьев под Switch — произведение
  весов пути, как у машины: текущий ребёнок владеет долей, летящий
  кроссфейд делит её по `fade_progress` (§8.1). Листья семплируются через
  [`RetargetMap`] корня наравне с листьями blend-нод (§8.3) — дерево на
  ретаргете играет и через Switch. Root motion дерева фолдит листьев по
  тем же эффективным весам (§8.4).

## 8. События, IK, ретаргет, root motion (кампания, PR #180 слоями)

Решение владельца (2026-10-25): пункт «отложено» §6/§5.4 размораживаем
кампанией в PR #180 слоями (как П. 6 Ragdoll); **морфы остаются
отложенными** — отдельный issue #153, в кампанию не входят. Порядок срезов
по зависимостям: **события → IK → ретаргет → root motion**; поверх них —
motion matching / warp (§8.5) и язык эффекторов look-at (§8.6).
Full-body IK и control rig в этот слой не входят. Каждый срез —
отдельный коммит, дизайн-решения фиксируются здесь до кода.

### 8.1 События по ключам

- **Данные.** `ClipEvents { events: Vec<AnimEvent { name, at }> }` —
  холодный лейн на `ClipId` (шов холодного авторства как у
  `ClipSyncMarks`, §7.5): `at` — фаза клипа `0.0 <= at < 1.0`, имена
  литеральные. События — отдельный лейн, не метки: метки рифазуют
  переходы (`tree_sync`), события **доставляются** наружу.
- **Доставка.** Гарячий лейн `AnimEventQueue { fired: Vec<AnimEventOut> }`
  на анимируемой сущности (ставится явно; без очереди события тихо
  теряются): сэмплер пишет события при **пересечении** курсором метки с
  прошлого кадра (направление вперёд/назад, включая перенос `looping`);
  каждое пересечение — ровно один раз (шаг в несколько петель не
  дублирует), интервал шага — «строго после старта, до конца
  включительно» (курсор, ставший ровно на метку, не зажигает её;
  `at = 0` на старте клипа не срабатывает — ставьте чуть выше нуля).
  Очередь кадровая: пишется весь кадр, хост читает и **дренирует** её в
  конце кадра; между кадрами состояния нет (как `skipped_frames`).
  Порядок — по моменту пересечения (при равных `at` — порядок авторства).
  Детерминизм = детерминизм курсора.
- **Вес.** События зажигают **все** шагающие курсоры — и при нулевом
  весе тоже (выключенный слой, фейд на нуле): `AnimEventOut` несёт
  **эффективный вклад курсора в позу** (`weight`) — его собственный
  blend-вес (`SkelPlayer::weight`/`AnimPlayer::weight`), умноженный на
  веса blend-узлов дерева по пути до листа, активность состояния машины
  (`0` для неактивного, доля фейда при переходе) и долю кроссфейда
  (входящий курсор × `progress`, уходящий × `1 − progress`). И
  «достаточно громко» фильтрует сам хост по одному числу. Явный
  контракт «стреляют все шагающие, фильтрует хост»: гейт по весу в
  движке потерял бы информацию, а порог «громкости» движку не известен.
  Доли считаются по прогрессу фейда/машины **на начало** шага (до
  `tick`/`step_machines`), а поза сэмплится после шага — хост не должен
  ждать точного совпадения с весом в позе. Сломанное дерево не вносит
  вклада в позу, но события отдаёт с весом `1.0` (как при отсутствующем
  дереве) — события не теряются. Аллокаций на кадр в этих путях больше
  нет: доля фейда читается прямым доступом по сущности, веса дерева
  переиспользуют scratch-буферы.
- **Топологии.** Общий холодный `ClipId`-лейн для обеих (скелетной и
  объектной) анимаций; срез 1 закрывает оба пути тем же контрактом:
  плоские плееры (`SkelPlayer`/`AnimPlayer`), слои, листья дерева и
  машины (их клипы агрегируются в очередь корня) и уходящие курсоры
  кроссфейдов.

### 8.2 IK

- **Место в пайплайне позы.** Стадия `apply_ik` — **после** дерева и
  стека слоёв (правится анимационная поза), **до** ragdoll-бленда
  (`finish_pose`, §2.3): там, где веса физики > 0, физика всё равно
  побеждает — IK не спорит с ragdoll.
- **Солвер.** Первый срез — two-bone IK (цепь root→mid→end: колено/локоть),
  чистая функция «поза + цель + параметры → поза», без состояния между
  кадрами (детерминизм = детерминизм входа). Солверы и стек берут
  переиспользуемый `FkScratch` (как буферы фейдов и веса дерева):
  сцена с IK тоже не аллоцирует на кадр. CCD — отдельным эффектором
  под хвосты (§8.6). FABRIK не нужен: CCD закрывает хвостовые цепи.
- **Модель.** Общий язык — `Effector` в hot-лейне `IkStack` на корне
  (`effectors: Vec<Effector>`, применяются в порядке записи).
  `Effector::TwoBone(TwoBoneIk { root, mid, end, target, weight })` —
  цепь колено/локоть; `target` — в **модельном** пространстве корня
  (шов с GlobalTransform — зона хоста, как у ragdoll). Поле (bend plane)
  не авторится: решатель держит собственную плоскость сгиба позы
  (вырожденные цепи — no-op). `Effector::LookAt` — §8.6.

### 8.3 Ретаргет

- **Модель.** `RetargetMap { joints, scales }` — явное соответствие
  «сустав источника → сустав цели» (`joints` индексируется id источника;
  `None` = кость не переносится, остаётся покой) плюс запечённая шкала
  `scales`: отношение длин покоя rest-костей цели и источника (`1.0` на
  вырожденных). Авто-подбор по именам или `inverse_bind` не делаем (та
  же догма, что у ragdoll-описаний); карта печётся явно из двух скелетов
  (`RetargetMap::bake`, фасад `set_retarget_map`).
- **Перенос.** Локальные TRS источника → цель: поворот и масштаб как
  есть, позиция масштабируется `scales`. Крепится на границе
  сэмплирования: базовый `SkelPlayer`, кроссфейд, слои и листья
  `SkelTree` играют клип источника через одну и ту же карту (холодный
  лейн на корне цели). Иерархические узлы не перепривязываются и не
  пишутся.

### 8.4 Root motion — гейт закрыт: B (дельта на хоста)

Полный root motion (трансформация корня из клипа) упирается в запрет §6
(«поза — variable»): писать трансформацию в fixed нельзя (умножение на
сабстепы). Решение гейта (владелец, 2026-10-26): **B** — сэмплер пишет
`RootMotionDelta` (за кадр) на корень, применяет **хост** — сам решает,
куда (в трансформацию или в симуляцию). Детерминированные хосты
потребляют дельту по варианту C («копим и снимаем на фикс-тике») — это
способ применения B, а не отдельный путь движка.

- **Модель.** `RootMotionDelta { translation, rotation }` — горячий лейн
  на корне (ставится явно — хост пишет identity при подключении, как
  `AnimEventQueue` §8.1), обновляется каждый кадр (identity на паузе/без
  клипа): запись сбрасывается в identity в начале каждого кадра, живой
  курсор перезаписывает её своей дельтой — прошлая дельта не
  «залипает» на паузе, без клипа или на корне без живого вкладчика.
  Дельта = движение корневого сустава скелета (первый сустав без
  родителя) по треку играющего клипа за шаг курсора, в модельном
  пространстве скелета. Лейн opt-in: сэмплер перезаписывает только уже
  стоящую запись и не создаёт её.
- **Шаг.** Looping-клипы прошивают шов петли без потери движения
  (петля продолжает идти вперёд через snap-back трека), clamped
  останавливаются у границы, обратный ход — ретрейс; вес плеера
  масштабирует дельту к нулю. Дельта корня — смесь всех вкладчиков
  позы в том же порядке: кроссфейд (уходящий × `(1 − progress)`,
  входящий × `progress`, доли на **начало** шага; поставленный на паузу
  уходящий курсор тянет к нулю), для дерева — фолд листьев по
  эффективным весам §8.1 (включая вес курсора листа; битое дерево =
  bad skin, дельта остаётся identity и слои поверх него в дельту не
  входят; `SkelFade` на tree-driven корне позу не двигает и в дельту
  не входит), затем слои снизу вверх (`lerp` к дельте слоя с весом
  `player.weight · mask[корень]`; маска 0 не двигает корень; слой на
  паузе тянет дельту к нулю — поза стоит).
- **Шов ретаргета.** Дельта ищет трек корня **цели** в клипе источника
  через `RetargetMap`: первый трек, чей сустав источника садится на
  корень цели (то же «первый трек побеждает», что у сэмпла позы),
  позиция × `scales`, поворот как есть. Без карты — трек по `JointId`
  корня цели; карта без пары на корень оставляет identity.

### 8.5 Motion matching, дистанция, warp

Запрос хоста, не стадия `skel_sample`: на кадр сэмплера ничего не
добавляется и аллокаций на кандидата нет (один scratch на поиск).

- **Поиск.** `match_motion` выбирает кадр из списка `MotionSample`
  (клип, время, looping) с наименьшей ценой: сумма квадратов ошибок
  модельных позиций feature-суставов плюс взвешенный квадрат ошибки
  линейной скорости корня. Скорость — root motion §8.4 за окно `step`,
  делённое на `step`. Равная конечная цена оставляет более ранний
  сэмпл. Чужой список суставов, сустав вне скелета или пустой результат
  — `None` (пропущенный клип пропускается, поиск идёт дальше).
- **Дистанция.** `time_at_distance(clip, root, distance)` — время, к
  которому корневой трек перевода прошёл `distance` по ломаной ключей
  (для linear это сама траектория). Прошлое конца — последний ключ;
  дистанция в авторском пространстве клипа, ретаргет хост масштабирует
  сам (§8.3).
- **Инерциализация перехода.** `SkelInertia` — переход на выбранный кадр
  без двойного силуэта кроссфейда: хост ставит `SkelPlayer` на выбранный
  кадр и вставляет компонент со снапшотом уходящего курсора. Первый
  проход семплера захватывает посуставные смещения, замораживающие
  уходящую позу (исчезнувший клип читается как покой — правило
  `SkelFade::from`), и база держит их, пока они не сойдут на нет за
  `duration` (линейно, `fade_progress`); компонент уходит из лейна сам.
  Смещения живут в локальных кадрах (перенос и масштаб аддитивные,
  поворот — составная дельта в кадре родителя); слои накладываются
  поверх живьём, IK/ragdoll — как обычно после. Дерево-корни
  инерциализацию игнорируют. `SkelFade` остаётся прежним выбором для
  смены клипа «по кнопке».
- **Warp.** Деформация поверх root motion (§8.4), без аллокаций и
  детерминированно. **Траектория корня**: `warp_root_delta(delta, from,
  to, window, goal_gap)` доворачивает дельту корня к целевой точке окна
  («шаг на платформу», приземление) — за кадр дельта набирает свою долю
  `goal_gap` по линейному подъёму от `start` к `contact` (дальше
  смещение сохраняется: цель достигается к контакту точно, обратный
  скраб разматывает варп). `goal_gap` — вектор от авторской точки
  посадки (`KeyTrack::sample` трека корня в `contact`) к цели; хост
  прогоняет через функцию свою смешанную дельту §8.4. **Точечный варп
  конечности** (п.33): `warp_weight(time, WarpWindow { start, contact,
  end })` — `0` вне окна, `1` в контакте, линейно между. Хост умножает
  на него вес `Effector::TwoBone`: деформация позы — уже существующий
  two-bone IK (§8.2), не второй солвер. Окно с не-конечными числами или
  с нарушенным порядком `start ≤ contact ≤ end` даёт `0`.

### 8.6 Look-at — язык эффекторов

Общий язык поверх текущего IK, не Unreal-style control rig и не
full-body. `IkStack.effectors` — упорядоченный список
`Effector::TwoBone | Effector::LookAt | Effector::Ccd`. FABRIK не нужен:
CCD закрывает хвостовые цепи. Control rig — §8.8.

- **Модель.** `LookAt { joint, target, aim, weight }`: довернуть
  локальную ось `aim` сустава на `target − позиция` в модельном
  пространстве корня. `aim` — направление в локальном кадре сустава
  (длина не важна; ноль и не-конечные числа — не ось).
- **Солвер.** `solve_look_at`: FK, `Quat::from_rotation_arc` текущей
  модельной оси на направление к цели, запись локального поворота в
  кадре родителя, slerp по `weight`. Вырождение (вес `0`, сустав вне
  позы, нулевой или не-конечный `aim`, нулевое смещение до цели) —
  no-op, поза не пишется.
- **Модель CCD.** `CcdIk { root, end, target, weight }` — цепь любой
  длины `root..=end`, которую two-bone не умеет: хвост, кишка, щупальце.
  `target` — в модельном пространстве корня (тот же шов, что у
  two-bone/look-at); конечная точка `end` тянется к цели, остальные
  суставы цепи (кроме `end`) вращаются в родительских кадрах.
- **Солвер CCD.** `solve_ccd_ik` — Cyclic Coordinate Descent, проходы
  от кончика к основе: каждый сустав цепи доворачивается
  `from_rotation_arc` направления на кончик на направление к цели,
  запись локального поворота в кадре родителя, FK после каждой записи.
  До 8 проходов или пока кончик не придёт к цели (радиус `1e-4`);
  только повороты — длины костей целы. Завершение — slerp каждого
  сустава цепи от **исходного** к решённому повороту по `weight`
  (`0.5` — ровно между входом и решённым, кончик не долетает). Root не
  предок `end`, вырождение, вес `0` — no-op. `FkScratch` копит
  исходные повороты для финального бленда, без аллокаций на решении.
- **Фасад.** `set_skel_ik(root, effectors, base)` принимает все три
  варианта эффекторов и базу §8.7. `TwoBone` — три разных сустава в диапазоне
  скелета и конечная цель; `LookAt` — сустав в диапазоне, конечная
  цель, конечная ненулевая ось (`Effector::installable`); `Ccd` — два
  разных сустава в диапазоне скелета и конечная цель; `base` — сустав
  в диапазоне. Один битый эффектор отклоняет весь набор и ничего не
  пишет. Пустой список очищает стек.

## 8.7. База: полный корпус над эффекторами

- **Зачем.** Солверы только вращают: цель за пределами досягаемости
  натягивает кости, а таз стоит на месте — поза «ломается». Полный
  корпус сначала подводит базу (таз) к целям, потом эффекторы решают
  уже близкую задачу.
- **Модель.** `BasePull { joint, weight }` в `IkStack` (по одному на
  стек — база одна). Перед прогоном эффекторов для каждого `TwoBone`
  считается недолёт: `max(0, |цель − позиция корня цепи| − (l1 + l2))`
  вдоль направления к цели; `LookAt` не тянет никогда. Тянут только
  эффекторы, которые солвер **стал бы** решать: не-конечная цель,
  не-цепь и вырожденная геометрия отсекаются тем же гейтом, что и
  no-op солвера — «мёртвый» эффектор не двигает базу. База получает
  **взвешенное среднее** недолётов (веса — `weight` эффекторов) на
  `BasePull::weight`: достижимые цепи входят в среднее с нулевым
  недолётом и **держат таз** (одна якорная цепь вдвое гасит тягу к
  далёкой цели). Запись — локального сдвига в кадре родителя базы (с
  учётом его поворота, не масштаба — как и `fk_model`, масштаб
  предков игнорируется); база должна быть **предком** корней цепей,
  иначе сдвиг им не помогает дотянуть. Итоговый сдвиг пишется, только
  если он конечен. Один пред-проход: детерминированно и без
  аллокаций (он же `FkScratch`, §8.2).
- **Фасад.** `set_skel_ik(root, effectors, base)` валидирует базу как
  эффекторы (сустав в диапазоне скелета; битая — весь набор не
  пишется). Стек с эффекторами без базы работает как раньше.

## 8.8. Мировые цели: control rig

- **Зачем.** Хосты думают мировыми точками («нога стоит на этом
  камне»), а эффекторы §8.6 живут в модельном пространстве корня.
  Control rig — тот же язык целей, но авторский: цель описана в мире,
  решение — как всегда в модели.
- **Модель.** `ControlRig { goals, base }`: `goals` повторяет
  `Effector` (`TwoBone`/`LookAt`), только `target` — мировая точка;
  `base` — та же `BasePull` (сустав от пространства не зависит).
  `ControlRig::into_stack(root_world)` переводит цели обратной
  матрицей корня (`inverse(root_world) · цель`) и отдаёт модельный
  `IkStack` §8.6/§8.7 — стек решается как обычно, гейты no-op
  действуют. Вырожденная матрица корня даёт не-конечные цели:
  вставленный напрямую стек их пропускает (гейт §8.7), а фасад
  отклоняет весь набор на валидации и оставляет прежний стек.
- **Фасад.** `set_control_rig(root, rig)` берёт мировую матрицу корня
  из его `GlobalTransform` или ближайшего предка с ним по `ChildOf`
  (корень скелета после проводки живёт в кадре родителя), переводит
  цели и ставит стек как `set_skel_ik` (та же валидация и
  set-семантика; без `GlobalTransform` в цепочке ничего не пишется).
  Установленные цели модельные — при движении корня они выцветают:
  вызывайте фасад из update-цикла (одна обратная матрица и одна точка
  на цель). Суставы по именам грузчика находит `Skeleton::joint_named`.

### 8.9. Дуальный CPU/GPU режим IK (issue #381)

- **Зачем.** IK сейчас считается только на CPU (`skel_sample`), и на GPU
  уходит готовая палитра `model · inverse_bind`. При сотнях и тысячах
  скелетов стоимость IK и сборки палитры растёт линейно. GPU-режим
  считает связку `IK → FK → палитра` одним compute-проходом и пишет
  `SkinJoint` прямо в storage-буфер палитр, который уже читает
  вершинная стадия скиннинга: readback `JointTrs` на CPU съел бы весь
  выигрыш.
- **Режим.** `IkMode { Cpu (default), Gpu }` — горячий лейн на корне
  скелета, по образцу `SkinningMode`; ставится фасадом
  `set_skel_ik_mode(root, mode)`. `Gpu` — **запрос**, а не обещание:
  экстракция рендера проверяет допуск и при любом отказе оставляет
  корень целиком на CPU-пути (эталон продолжает считаться).
- **Контракт данных.** POD-записи в `crates/animation/src/ik_gpu.rs`
  (`IkJointLocal`, `IkEffectorGpu`, `IkBasePullGpu`, `IkSkeletonJointGpu`,
  `IkRagdollJoint`, `IkRootMeta`), упаковка из `IkStack`, позы до IK и
  рэгдолл-бленда, и функция допуска
  `IkGpuRequest::admit` с типизированной причиной `IkGpuFallback`.
  Векторы дополнены до 16 байт; `kind` эффектора зафиксирован так, что
  новый солвер добавляется без смены раскладки.
- **Публикация позы до IK.** `IkLocalPose { locals, nodes, node_tracks }` на
  корне (opt-in лейн, как `RootMotionDelta`): сэмплер заполняет его
  только для существующей записи корня в `IkMode::Gpu` с живым
  `IkStack` и никогда не создаёт. `nodes` фиксирует привязанные к узлам
  иерархии суставы shaping-клипов (`JointTrack::node`) с маской авторских
  каналов, `node_tracks` — прежний флаг «список непуст».
- **Допуск (все условия сразу, иначе CPU).** `IkMode::Gpu`; есть
  `IkStack` и опубликованная поза той же длины, что скелет; суставов
  `0 < n ≤ JointLimit::GPU`; родители раньше детей; эффекторы в
  диапазоне скелета; на корне нет `RagdollBlend` с живым весом, чей бленд
  не сценирован на GPU (`RagdollCompute::Gpu` с упакованными записями;
  все-нулевой blend режима `Animated` допускается и без него); привязанные
  к узлам треки больше не блокируют GPU (#532), позы узлов считаются в
  проходе; меши корня проходят GPU-палитру скиннинга.
- **Проход.** Крейт шейдера `ornis-gpu-ik` (llvm2gpu SDK, артефакт
  checked-in) исполняет на один корень: `BasePull` → эффекторы по
  порядку (каждый солвер сначала пересчитывает FK) → опциональный
  рэгдолл-бленд → FK полными локальными матрицами с матрицей корня →
  `SkinJoint { matrix, normal_matrix }` в слот палитры. Математика
  повторяет CPU-эталон операция в операцию (включая ветви
  `from_rotation_arc`/`slerp` glam).
- **Рендер.** Экстракция пакует записи только для допущенных корней и не
  стейджит палитру из `JointPose` для них; compute записывается до
  проходов теней и g-buffer. Палитра для таких записей выделяется
  нулевым слотом и заполняется проходом.
- **Паритет.** `SkinJoint` совпадает с CPU-эталоном в пределах
  `CPU_GPU_TOLERANCE`; у границы досягаемости угол сгиба восстанавливается
  через устойчивую площадь треугольника (Kahan/Heron), а не `acos`, чтобы
  ошибка не усиливалась. Побитового совпадения нет; у итеративного CCD
  и у далёких за границей досягаемости целей остаточное расхождение шире и
  покрыто отдельными тестами с явным допуском.
- **Node-треки и attach (#532).** Для корня с `JointTrack::node` проход
  дополнительно пишет позы узлов и per-object записи прикреплённых
  объектов. `IkLocalPose::nodes` перечисляет привязанные суставы и
  авторские каналы; экстракция пакует в scratch всю цепочку узлов
  предок→потомок (привязанные записи несут решённый сустав и маску
  каналов, промежуточные узлы — свой локальный fallback) плюс записи
  attach-объектов. Ядро повторяет `GlobalTransform::mul_local`
  (translation через поворот и масштаб родителя, перемножение масштабов,
  нормализация поворота с сохранением родительского при вырождении) и
  пишет глобальные TRS узлов в GPU-буфер; для прикреплённого объекта
  считается `node_model · correction`, где `correction` снята на
  экстракции как `inverse(node_global) · instance_model`: у не-скинового
  объекта model и normal matrix пишутся на месте в per-object буфер, а у
  скинового (рисуется палитрой) дельта сохраняется в attach-записи, и
  отдельный attach-проход композирует её внутрь палитры скелета после
  всех solve (#563). Никакого `map_async` позы в кадре нет.
- **Ограничения.** Живой рэгдолл уходит на GPU только в режиме
  `RagdollCompute::Gpu` (иначе CPU, #381): ABA-цепь по умолчанию
  считается на CPU, и её физическая поза и веса загружаются в проход и
  смешиваются в нём после эффекторов; opt-in feature `gpu` у `ornis-app`
  степает цепь на устройстве и отдаёт pose-буфер в проход GPU→GPU
  (`docs/ragdoll-design.md` §8.7). Readback позы в кадре нет.
  Драйв-цели (`RagdollBlend::anim_rotations`) пишет сэмпл на CPU до
  бленда, потому что сервоприводы шарниров живут в ABA-цепи. Все-нулевой
  `RagdollBlend` (`RagdollMode::Animated`) допускается и без режима.
  Драйв-цели GPU-сэмпла (`SampleMode::Gpu`) копируются GPU→GPU в лейны
  ABA, без покадровой загрузки `anim_rotations` с CPU (§8.12).
  Motion vectors GPU-IK записей берут предыдущую палитру GPU-копией из
  history-буфера: один solve на корень, а копия истории — на каждую
  запись палитры корня (все чтения истории записываются до compute и до
  записи новой истории, публикация — после attach-прохода). Attach-записи
  ведут такую же GPU-историю
  previous-model: матрицы прошлого кадра лежат в отдельном
  history-буфере по per-object слотам, слоты между кадрами сопоставляются
  по сущности, копии предыдущей модели записываются до solve, а новая
  история публикуется после. Скиновая attach-цель ведёт и историю
  палитры: патченные attach-проходом слоты публикуются в palette history,
  а на следующем кадре копируются в `previous_palette` по карте
  entity → прошлый palette-slot (иначе TAA переиспользовал бы палитру
  без дельты узла). Motion-valid гейт attach-объекта валиден
  только при наличии прошлого слота; без него TAA не переиспользует кадр.
  Остальные per-object записи тоже ведут GPU-историю previous-model:
  в начале кадра history копируется в `previous_model` одним compute-
  проходом по всем слотам. Слоты сопоставляются по сущности: host считает
  O(n) mapping «прошлый dense-index для текущего слота» и кладёт его в
  history source вместе с поколением публикации; при неизменном порядке
  читается identity-путь, при переупорядочивании — mapping (слот без
  истории пропускается, остаётся CPU-эталонная previous). Публикация в
  конце кадра выравнивает историю на новый порядок и обновляет поколение;
  upload, не последовавший за публикацией (две сборки до рендера, рост
  буфера), не может заявить соответствие. Публикует только оконный кадр:
  texture-camera проходы читают общую историю, но не заменяют карты
  entity→slot своим отфильтрованным подмножеством. Поза, которую GPU
  переписал после стейджинга, не зависит от
  CPU-эталона; readback'а позы на CPU в кадре нет.
  Ядро куллинга выводит сферу из per-object записи на GPU (#563): слоты,
  которые правит IK-проход, отсекаются по фактически записанной матрице,
  без пиннинга. Кадровый CPU-куллинг прямого батча по-прежнему держит
  такие слоты видимыми: его зеркало строится на CPU и не видит
  GPU-запись. CPU-эталон продолжает считаться и остаётся fallback'ом
  кадра с изменившимся порядком слотов.
  Скиновая
  attach-запись получает дельту узла внутрь палитры отдельным проходом
  после всех solve (порядок корней внутри одного dispatch не
  гарантирован), а не через per-object model после скиннинга; нормаль
  пересчитывается из исправленной skin-матрицы.
- **CCD на GPU.** Хвостовая цепь решается тем же алгоритмом, что
  `solve_ccd_ik`: не больше `CCD_ITERATIONS = 8` проходов, ранний выход на
  радиусе `CCD_REACH_EPS`, финальный slerp по весу от сохранённых входных
  поворотов. Один корень считается в одном вызове, поэтому
  последовательный обход цепи корректен. Паритет с CPU у итеративного
  солвера ограничен порогом раннего выхода и накоплением округлений за
  восемь проходов — тест сравнивает шире, чем для замкнутой формулы.

### 8.10. Расширения эффекторов: pole vector и лимиты суставов

- **Pole vector.** `Effector::PoleTwoBone(TwoBonePole { chain, pole })`:
  плоскость сгиба задаётся точкой `pole` (модельное пространство корня)
  вместо текущей плоскости позы. Солвер тот же, что §8.2, только
  side-вектор берётся как проекция `pole` на плоскость, перпендикулярную
  направлению root→target; вырожденная проекция падает на плоскость позы.
  На GPU это отдельный `kind` записи, `pole` едет в lane `aim`.
- **Лимиты суставов.** `JointLimits { hinges, cones, swings }` — горячий
  лейн на корне, применяется после `IkStack` и до ragdoll-бленда:
  - `HingeLimit { joint, axis, min, max }` (локоть/колено): локальный
    поворот трактуется как шарнир вокруг оси, угол зажимается;
  - `ConeLimit { joint, axis, half_angle }` (плечо/бедро, look-at):
    направление оси после поворота не отклоняется от оси больше чем на
    `half_angle`;
  - `SwingTwistLimit { joint, twist_axis, swing, twist }`: поворот
    раскладывается на swing и twist вокруг оси, каждый зажимается.
  Оси и параметры — в локальном кадре сустава, поэтому ограничения не
  требуют FK и одинаково считаются на CPU и GPU. На GPU лимиты
  упаковываются записями после стека (`kind` 4–6), порядок тот же:
  шарниры, конусы, swing-twist.
- **Трёхкостная IK.** `Effector::ThreeBone(ThreeBoneIk { root, mid, end,
  tip, target, weight, ratio })`: цепь root→mid→end→tip, сгиб в `end`
  пропорционален сгибу в `mid` (`ratio`, для лап четвероногих). Форма
  цепи параметризуется одним углом φ: длины звеньев складываются в
  вектор `V(φ)`, его длина `R(φ)` и угол `ψ(φ)` дают желаемые направления
  костей; φ находится детерминированным поиском (сетка + бисекция) по
  `R(φ) = |target − root|`, затем три записи по порядку с пересчётом FK.
  `ratio`, `tip` едут в свободных полях записи (`aim.x`, `target.w`).

### 8.11. Кривые позвоночника и хвоста (3D-LUT)

- **Модель.** `SpineCurves { curves: Vec<SpineCurve> }` и `SpineLut` —
  горячие лейны на корне, применяются после `JointLimits` и до
  ragdoll-бленда. `SpineCurve { root, end, axis, angle, weight }` гнёт всю
  цепь `root..=end` вокруг модельной оси `axis` на суммарный `angle`,
  родители первыми, с пересчётом FK перед каждым суставом.
- **Распределение.** Доля сустава пропорциональна `t²` (хлыст: кончик
  идёт больше) либо, при наличии `SpineLut`, трилинейной выборке из
  таблицы в точке `(t, |angle|/π, 0.5)`; доли нормируются на сумму, так
  что вся цепь поворачивается ровно на `angle`.
- **3D-LUT.** `SpineLut { dims, values }` (по умолчанию 4×4×4) едет в
  GPU-поток записей эффекторов сырыми словами после учитываемых записей:
  запись кривой хранит смещение таблицы и её измерения в свободных
  полях, а проход не итерирует слова данных (их не считает
  `effector_count`). Таблица хранится последними индексами осей
  (`dimension − 1`), чтобы в шейдере не было вычитания единицы, которое
  LLVM сворачивает в неподдерживаемое насыщающее вычитание.
- **Гейты.** Вырожденная ось, не-конечный угол, битая цепь, вес `0` и
  пустая таблица читаются как строгий no-op; счётчик называет реально
  записанные суставы.

### 8.12. GPU-сэмплер клипов, слоёв и дерева (issue #636)

- **Режим.** `SampleMode { Cpu (default), Gpu }` — горячий лейн на корне,
  по образцу `IkMode`. `Gpu` — запрос: допуск
  `SampleGpuRequest::admit` при любом отказе оставляет корень на CPU
  целиком. GPU-сэмпл требует `IkMode::Gpu`, иначе позу пришлось бы
  читать обратно на хост.
- **Контракт.** Плоские POD-таблицы клипов, ключей, rest, слоёв, масок,
  узлов дерева и параметров проигрывания (`crates/animation/src/sample_gpu.rs`).
  Веса `Blend1d`/`Blend2d`/`Freeform2d`, курсоры `Machine`/`Switch` и
  прогресс фейда пекутся на CPU в компактный дескриптор; GPU сэмплирует
  клипы и сворачивает позы.
- **Проход.** Крейт `ornis-gpu-sample` (llvm2gpu, артефакт
  `sample_generated.wgsl`) пишет пре-IK локали в буфер `ornis-gpu-ik` и
  пре-блендовые `anim_rotations`. Для допущенного корня нет readback и
  нет покадровой загрузки `IkLocalPose`. Живой рэгдолл с
  `RagdollCompute::Gpu` копирует `anim_rotations` GPU→GPU в лейны ABA.
- **Допуск слоёв и инерции.** Клипы и дерево сверяются с
  `CPU_GPU_TOLERANCE = 1e-4`. Цепочки слоёв и инерциализации —
  `5e-4` (`LAYER_TOLERANCE` в `sample_parity`).
- **Граница CPU.** Ретаргет остаётся CPU-фоллбэком. `match_motion`
  выбирает кадр на хосте. События клипов — пересечения курсора по
  времени кадра, без readback позы.
- **Корень без `IkStack`.** Пустой стек в игре не хранится. Допущенный
  `SampleMode::Gpu` корень без стека всё равно идёт в палитру: extraction
  ставит пустой стек и compute-проход делает FK из GPU-локалей. CPU
  `JointPose` для этого не читается.
- **Пропуск CPU и упаковка.** CPU-сэмпл пропускается только когда корень
  попал в `scene.slices` этого кадра. Кадр захвата `SkelInertia`, стек
  слоёв без нужной маски и дерево, которое `pack_tree` отвергает,
  остаются на CPU, и `sample_from_gpu` на них не ставится.
- **Что GPU-сэмпл не обновляет.** У допущенного корня CPU-сэмпл не
  вызывает `finish_pose`, поэтому на хосте остаются прошлые
  `JointPose.matrices`, `RagdollBlend::anim_rotations` и локальный
  `Transform` узлов, привязанных к суставам (`JointTrack::node`), вместе
  с потомками этих узлов. Читатели и замена:
  - скиннинг и палитра — GPU-палитра прохода IK/FK, не `JointPose`;
  - геймплей и тесты, которым нужна суставная поза на CPU, читают
    `JointPose` только при `SampleMode::Cpu` (или на кадре фоллбэка);
  - сокеты, оружие и хитбоксы, висящие на суставном узле, берут позу
    из GPU node-записей IK, а не из CPU `Transform`;
  - `fallback_translation` / `fallback_rotation` / `fallback_scale`
    GPU IK читают CPU `Transform` узла: для канала, который клип не
    авторил, узел остаётся в последней CPU-позе. Замена — держать
    такой корень на `SampleMode::Cpu`, пока сокет должен двигаться
    на хосте;
  - живой GPU-рэгдолл читает `anim_rotations` из буфера сэмпла, не из
    хостового `RagdollBlend`.
