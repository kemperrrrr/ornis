# Высотный туман и рассеяние солнца (Issue #165, фаза 1)

## Обзор

Фаза 1 расширяет существующий проход тумана (`crates/gpu-fog`, `FogSettings`/`FogPass` в `crates/render/src/frame_passes.rs`, CPU-эталон в `crates/render/src/fog.rs`) экспоненциальным высотным туманом, направленным рассеянием солнца по фазе Henyey–Greenstein и цветом горизонта от активного неба (#157).

По умолчанию туман выключен (`FogState::Disabled`, `FogDesc::enabled == false`) — проход не записывает GPU-команд, не выделяет scratch-буфер, не берёт `RwLock` (fast-path через `AtomicBool`) и оставляет кадр бит-в-бит идентичным `master`.

## Математическая модель

### Экспоненциальный высотный туман

Плотность среды на высоте $y$:

$$\rho(y) = \rho_0 \cdot e^{-f (y - h_0)}$$

где $\rho_0 > 0$ — базовая плотность на высоте $h_0$ (`base_height`), $f \ge 0$ — вертикальное затухание (`height_falloff`, 1/м).

Оптическая толщина вдоль луча длиной $d$ от $y_{\text{cam}}$ до $y_1$ вычисляется аналитически в симметричной форме:

$$u_0 = -f(y_{\text{cam}} - h_0), \quad u_1 = -f(y_1 - h_0), \quad \Delta = |u_0 - u_1|$$

$$\tau = \rho_0 \cdot d \cdot e^{\max(u_0, u_1)} \cdot \frac{1 - e^{-\Delta}}{\Delta}$$

- Аргумент внутреннего `exp(-Δ)` всегда $\le 0$, что исключает переполнение `f32` на крутых лучах вниз.
- При почти горизонтальных лучах ($\Delta < 10^{-4}$) используется ряд Тейлора $1 - \frac{\Delta}{2} + \frac{\Delta^2}{6}$ (ошибка $< 4 \cdot 10^{-11}$).
- При $f \le 0$ формула вырождается в классический дистанционный туман $\tau = \operatorname{clamp}(\rho_0 \cdot d, 0, 80)$ одинаково на CPU и GPU.

### Inscattering от солнца (Henyey–Greenstein) и цвет неба

- Фазовая функция $p_{\text{HG}}(\cos\theta, g) = \frac{1 - g^2}{4\pi (1 + g^2 - 2g\cos\theta)^{3/2}}$ нормирована на единичную сферу ($g \in [-0.99, 0.99]$).
- При `use_sky_color = true` и активном небе (#157) базовый линейный цвет тумана кэшируется в `SkyState::horizon_color` функцией `sky_horizon_color` (усреднение 4 горизонтальных направлений из `SkyEnvironment::sample`) и пересчитывается только при смене неба или солнца; при выключенном небе используется fallback `FogSettings::color`.

## Шейдер и униформ

- `FogUniform` (`crates/render-core/src/uniforms.rs`) расширен до 64 байт (4 × `vec4<f32>`), с сохранением первых 16 байт (`color`, `density`) для совместимости с классическим режимом.
- Исходник шейдера — Rust в `crates/gpu-fog/src/lib.rs`, WGSL-артефакты `crates/render-shaders/src/fog_generated.wgsl` и `fog_msaa_generated.wgsl` генерируются командой `cargo xtask build-shaders`.
- Модуль экспортирует две фрагментные точки входа:
  - `fs_main` — автономный LDR+ACES проход для `FogPass` (`RenderFrame3D::new_with_fog`).
  - `fs_main_hdr` — линейный HDR→HDR пре-проход внутри `prepare_composite`: смешивает deferred + forward (Hybrid) + bloom, применяет туман в линейном HDR в ленивый scratch `Rgba16Float`, после чего результат проходит через экспозицию / автоэкспозицию, color grading (#164), ACES, editor outline и debug-оверлеи.

## Объёмы тумана и смешивание (Unity HDRP Volume-модель)

- Компонент `FogVolume` (`FogVolumeDesc` в `crates/assets/src/fog_volume.rs`) задаёт объём тумана по образцу Unity HDRP `Volume` + `Fog` override:
  - `mode`: `FogVolumeMode::Global` (действует на любую камеру) или `FogVolumeMode::Local { shape: FogVolumeShape::Box { half_extents }, blend_distance }` (полный вес внутри ориентированного бокса в мировом масштабе сущности, плавное квадратичное затухание `1 - d² / blend_distance²` на расстоянии до `blend_distance` снаружи, 0 за границей; при `blend_distance <= 0` переключение скачком на границе);
  - `priority: f32` — порядок применения по возрастанию (больший приоритет перекрывает меньший);
  - `weight: f32` — общий вес объёма в `[0, 1]`;
  - `overrides: FogOverrides` — каждый из 8 параметров тумана обёрнут в `FogParameter<T> { override_state, value }`; смешиваются только переопределённые параметры, остальные сохраняют накопленные значения или `FogDesc::default()`.
- Алгоритм `blend_fog_volumes(volumes, camera_pos)` (`crates/assets/src/fog_volume_blend.rs`, реэкспорт из `fog_volume.rs`) выполняется на CPU один раз за кадр на камеру:
  1. Базовое состояние — `FogDesc::default()` (туман выключен).
  2. Сортировка по `(priority, stable_id)` по возрастанию. При равном приоритете побеждает стабильный id сущности (`SceneEntityId` в ECS, `EntityDesc::id` в сцене, `scene_ids` в редакторе), не зависящий от переиспользования слотов ECS и порядка хранения. Сущности, созданные в рантайме мимо загрузчика сцены и сессии редактора и не имеющие `SceneEntityId`, получают запасной ключ `~slot:{индекс слота}`: индекс слота уникален среди живых сущностей и не меняется при переиспользовании слота, в отличие от поколения слота, поэтому ничья между такими объёмами не зависит от поколения. Префикс `~slot:` сортируется после обычных ASCII-id сцены, поэтому при равном приоритете runtime-объём применяется последним и перекрывает авторские объёмы; id с не-ASCII символами сортируются ещё позже. Другой приоритет всегда важнее этого порядка.
  3. Для каждого объёма вычисляется эффективный вес `t = weight.clamp(0, 1) * local_blend`. При `t > 0` скалярные поля и линейный RGB `color` линейно интерполируются с коэффициентом `t` (при `t >= 1` берётся точное значение без дрейфа округления), а булевы поля (`enabled`, `use_sky_color`) принимают значение последнего объёма с `override_state = true` (как `BoolParameter` в HDRP).
- Один код сбора и смешивания (`collect_store_fog_volumes`, `collect_scene_fog_volumes`, `blend_fog_volumes`) используется во всех путях:
  - native (`crates/render/src/gpu_resources.rs`, `gpu_resources_window_views.rs`) — для основной камеры, каждой текстурной камеры и каждого многооконного вида;
  - editor session (`crates/app/src/session.rs`);
  - serialized scene (`Scene::fog_volumes`, `Scene::fog_at`, `Scene::environment`);
  - wasm (`crates/wasm/src/lib.rs`) — пересчитывается в `FrameState::update_camera` по текущей позиции камеры.
- Производительность: native (`FogFrameCache` в `RenderSubmit`) и wasm хранят переиспользуемые буферы объёмов и один порядок `(priority, stable_id)`, который сортируется один раз за кадр (в wasm — при смене сцены); каждая камера смешивает объёмы в этом порядке через `blend_fog_volumes_in_order` без новых аллокаций и сортировок. Буферы оконных видов обновляются на месте и сохраняют ёмкость между кадрами.
- Битый payload: если `FogVolume` сущности не разбирается, он не подменяется legacy `Fog` той же сущности; ошибка пишется в stderr (`scene: entity '...': component 'FogVolume' is malformed: ...`), а объём пропускается. Так же сообщается о битом legacy `Fog`.
- Позиция камеры для `EnvironmentDesc::fog` / `SceneEnvironment::fog`: окружение сцены и сессии смешивает туман в позиции активной компоненты `Camera` (иначе корневой legacy-камеры). Орбитальная камера вьюпорта редактора живёт в рендер-мире клиента и сессии недоступна, поэтому снимок окружения за ней не следует. На кадр это не влияет: native и wasm смешивают туман по фактической позиции каждой камеры. Потребитель, знающий позицию вида, может вызвать `Scene::fog_at(camera_pos)`.
- Обратная совместимость: старые сцены с компонентом `Fog` (`FogDesc`) загружаются и собираются как один `FogVolumeMode::Global` с `priority = 0.0`, `weight = 1.0` и всеми переопределёнными параметрами. При отсутствии объёмов или при `enabled = false` кадр остаётся побайтово идентичным `master`.
- Отклонения от Unity HDRP:
  - вместо универсального `Volume` + `VolumeProfile` и произвольных `Collider` сделан выделенный компонент `FogVolume` с формой `Box` (сферы/меши и общие профили пост-эффектов не требовались для #165);
  - нет послойных масок объёмов (`Volume Layer Mask` на камере) — все объёмы сцены участвуют для каждой камеры по её позиции;
  - при равном `priority` используется детерминированный ключ `SceneEntityId`, тогда как HDRP полагается на порядок регистрации в `VolumeManager`.

## Настройка в сцене и проброс в приложения

- В `crates/assets/src/fog_volume.rs` и `crates/assets/src/scene.rs` определены компоненты `FogVolume` (`FogVolumeDesc`) и legacy `Fog` (`FogDesc`), поле `EnvironmentDesc::fog` и единое смешивание `blend_fog_volumes`.
- В `crates/app` оба компонента зарегистрированы в реестре (`components.rs`), `SceneEntityId` проставляется при спавне и загрузке (`session.rs`, `game_world.rs`), туман отражён в `SceneEnvironment` (`session.rs`, через `blend_fog_volumes`) и `RenderComponents` (`scene_snapshot.rs`).
- В `crates/render/src/gpu_resources.rs` (`apply_scene_fog_at`) и `crates/wasm/src/lib.rs` (`sync_scene_fog_at`) объёмы тумана смешиваются по позиции каждой камеры, вместе с направленным светом сцены преобразуются в `FogState` и передаются в `Renderer3D::set_fog`.
- В `Renderer3D::prepare_composite` (`crates/render/src/renderer/post.rs`) линейный HDR-туман выполняется перед экспозицией и композитом для всех техник (`Deferred`, `Forward`, `Hybrid`, `Bloom::On/Off`, AA-планов `LdrLayer` и планов с обводкой редактора `render_composite_with_outline` — сцена туманится, обводка рисуется поверх без тумана).

## Тестирование и замеры

- CPU-эталон: `crates/render/src/fog.rs` (аналитический интеграл и фаза Henyey–Greenstein против численного интегрирования, sky horizon sampling).
- GPU-тесты на lavapipe / Metal: `crates/render-tests/tests/gpu/height_fog.rs` (ниже/выше слоя против CPU, Hybrid + forward-объект, bloom, экспозиция ≠ 1, обводка редактора, цвет неба, направление солнца, выключенный режим), `fog_parity.rs`, `fog_vs.rs`.
- Воспроизводимый interleaved A/B-замер реального пути `set_fog` + `composite` (wall-clock + GPU timestamps прохода `composite`, где адаптер поддерживает `TIMESTAMP_QUERY_INSIDE_ENCODERS`; при их отсутствии явно печатается, что они недоступны):

```bash
ORNIS_REQUIRE_GPU=1 ORNIS_FOG_BENCH_ITERS=60 ORNIS_FOG_BENCH_SIZE=1024 \
  cargo test --release -p ornis-render-tests --test gpu -- height_fog_bench::fog_pass_ab_cost --nocapture --test-threads=1
```

## Оставлено на фазу 2

- Froxel-сетка, выровненная с кластерами освещения (#130).
- Инжекция плотности и освещения с тенями CSM, интеграция вдоль луча в froxel-объёме и временная фильтрация в связке с TAA (#123).
