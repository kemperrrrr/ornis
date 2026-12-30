# Высотный туман и рассеяние солнца (Issue #165, фаза 1)

## Обзор

Фаза 1 расширяет существующий пост-проход дистанционного тумана (`crates/gpu-fog`, `FogSettings`/`FogPass` в `crates/render/src/frame_passes.rs`, CPU-эталон в `crates/render/src/fog.rs`) экспоненциальным высотным туманом, направленным рассеянием солнца по фазе Henyey–Greenstein и цветом горизонта от активного неба (#157).

По умолчанию туман выключен (`FogState::Disabled`, `FogDesc::enabled == false`) — проход не записывает GPU-команд, и кадр остаётся бит-в-бит идентичным `master`.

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
- При $f \le 0$ формула вырождается точно в классический дистанционный туман $\tau = \rho_0 \cdot d$.

### Inscattering от солнца (Henyey–Greenstein) и цвет неба

- Фазовая функция $p_{\text{HG}}(\cos\theta, g) = \frac{1 - g^2}{4\pi (1 + g^2 - 2g\cos\theta)^{3/2}}$ нормирована на единичную сферу ($g \in [-0.99, 0.99]$).
- При `use_sky_color = true` и активном небе (#157) базовый линейный цвет тумана вычисляется функцией `sky_horizon_color` через усреднение 4 горизонтальных направлений из `SkyEnvironment::sample` (без дублирования расчёта атмосферы); при выключенном небе используется fallback `FogSettings::color`.

## Шейдер и униформ

- `FogUniform` (`crates/render-core/src/uniforms.rs`) расширен до 64 байт (4 × `vec4<f32>`), с сохранением первых 16 байт (`color`, `density`) для совместимости с классическим режимом.
- Исходник шейдера — Rust в `crates/gpu-fog/src/lib.rs`, WGSL-артефакты `crates/render-shaders/src/fog_generated.wgsl` и `fog_msaa_generated.wgsl` генерируются командой `cargo xtask build-shaders`.

## Настройка в сцене и проброс в приложения

- В `crates/assets/src/scene.rs` добавлен компонент `Fog` (`FogDesc`) и поле `EnvironmentDesc::fog`.
- В `crates/app` компонент зарегистрирован в реестре (`components.rs`), отражён в `SceneEnvironment` (`session.rs`) и `RenderComponents` (`scene_snapshot.rs`).
- В `crates/render/src/gpu_resources.rs` (`apply_scene_fog`) и `crates/wasm/src/lib.rs` (`sync_scene_fog`) компонент `Fog` вместе с направленным светом сцены преобразуется в `FogState` и передаётся в `Renderer3D::set_fog`.
- В `Composite<M, O>::run` (`crates/render/src/frame_passes.rs`) при `renderer.fog_state() == FogState::Enabled(..)` выполняется `render_fog` поверх буфера композита (`Target` или `LdrLayer` до FXAA/SMAA/TAA); `RenderFrame3D::new_with_fog` (`FogPass`) сохранён для явного размещения узла в графе.

## Тестирование и замеры

- CPU-эталон: `crates/render/src/fog.rs` (аналитический интеграл и фаза Henyey–Greenstein против численного интегрирования, sky horizon sampling).
- GPU-тесты на lavapipe / Metal: `crates/render-tests/tests/gpu/height_fog.rs`, `fog_parity.rs`, `fog_vs.rs`.
- Воспроизводимый interleaved A/B-замер (GPU timestamps + wall-clock):

```bash
ORNIS_REQUIRE_GPU=1 ORNIS_FOG_BENCH_ITERS=60 ORNIS_FOG_BENCH_SIZE=1024 \
  cargo test --release -p ornis-render-tests --test gpu -- height_fog_bench::fog_pass_ab_cost --nocapture --test-threads=1
```

## Оставлено на фазу 2

- Froxel-сетка, выровненная с кластерами освещения (#130).
- Инжекция плотности и освещения с тенями CSM, интеграция вдоль луча в froxel-объёме и временная фильтрация в связке с TAA (#123).
