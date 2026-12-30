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

## Настройка в сцене и проброс в приложения

- В `crates/assets/src/scene.rs` добавлен компонент `Fog` (`FogDesc`), поле `EnvironmentDesc::fog` и единая функция выбора `select_fog`. Если компонентов `Fog` несколько, `select_fog` не зависит от порядка слотов ECS (в том числе переиспользованных), списка живых сущностей и порядка в файле: включённый компонент имеет приоритет над выключенным, а среди одинаковых по `enabled` выбирается лексикографически наименьший набор значений по порядку полей `density`, `height_falloff`, `base_height`, `color` (R, G, B), `inscatter_intensity`, `inscatter_anisotropy`, `use_sky_color`. Нативный рендерер не хранит стабильные id сцены, поэтому правило основано на значениях компонента. Пустой список даёт выключенный туман.
- В `crates/app` компонент зарегистрирован в реестре (`components.rs`), отражён в `SceneEnvironment` (`session.rs`, через `select_fog`) и `RenderComponents` (`scene_snapshot.rs`).
- В `crates/render/src/gpu_resources.rs` (`apply_scene_fog`, через `select_fog`) и `crates/wasm/src/lib.rs` (`sync_scene_fog`) компонент `Fog` вместе с направленным светом сцены преобразуется в `FogState` и передаётся в `Renderer3D::set_fog`.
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
