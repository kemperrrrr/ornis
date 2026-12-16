# Rust → WGSL: архитектура перехода

> **2026-10-17:** выбрано направление «staged-метапрограммирование»
> (§3.1) в варианте «скрытые generics» (§3.1.1), идеи Slang вынесены в
> §3.2, отклонён wasm-путь (§4); долгосрочный вариант «rust-gpu без
> nightly» через LLVM IR — §3.1.2, порядок и критерии спайков — §3.1.3.
>
> **2026-10-18:** rust-gpu пересмотрен — равный кандидат, спайк C
> (§3.1.3, §4); добавлен вариант «LLVM IR → LLVM SPIR-V backend → naga»
> (§3.1.2) и SPIR-V как общая граница с харнессом сравнения (§3.1.4).
>
> **2026-11-07 (llvm2gpu, спайк B, исторический снимок — см. запись
> 2026-11-11 ниже):** крейт `crates/llvm2gpu` переводит
> LLVM IR стабильного rustc в naga/WGSL/SPIR-V. Закрыты: scalar-подмножество
> (`SROA`, `select`, `sqrt`/`sin`), ABI storage (`storage_*`,
> `storage_atomic_add_u32`), uniform-массивы (`uniform_read_f32`),
> **structured control flow** (`phi` через локальные переменные, diamond
> `if` с postdominator-merge, natural `loop` с `continue`/`break`) и
> **uniform-поля** (`uniform_field_f32/u32` по таблице `ornis_gpu.types`,
> раскладка `place_fields`). Vec3 в uniform-структуре получает WGSL-offset
> 12/align 16; тест пинит offsets `[0, 12, 16]` и span 32. Динамические
> циклы собираются с `-C opt-level=s`: `opt-level=3` разворачивает их в CFG
> шире структурного подмножества (вложенные циклы/несколько head-блоков
> пока отвергаются). Не сделано: билдер `xtask build-shaders` (§3.1.3,
> спайк C-инфраструктура), миграция `cull`/`gtao`, readonly storage и
> nested loops/структуры.
>
> **2026-11-07 (pivot):** wasm2gpu больше не производственный путь;
> эксперименты остановлены на draft #255. Миграция GPU-кода продолжается
> на llvm2gpu (stable rustc, без nightly). Целевой уровень эргономики —
> идеи rust-gpu (`no_std` shader-крейт, cargo-сборка, атрибуты entry и
> типизированные ресурсы) на стабильном тулчейне; маппинг и этапы — §3.1.6.
>
> **2026-11-11 (этап 1 #263 влит, #259):** запись 2026-11-07 выше
> устарела в части control flow и сборки. Вложенные natural loop с одним
> выходом поддерживаются; канонический уровень сборки — `opt-level=1`
> (`xtask build-shaders`), а не `s`; билдер `xtask build-shaders`,
> миграция culling, кластеров, histogram/auto-exposure и AO (GTAO/SSAO/blur)
> сделаны. Актуальный список ограничений — §3.1.6 «Ограничения» и
> `crates/llvm2gpu/src/lib.rs`.

> **2026-11-22 (этап 5 #263): DSL удалён.** `crates/shader-lang`, атрибуты
> `#[stage]`/`#[wgsl_fn]`/`#[kernel]`/`#[gpu_pipeline]` и `wgsl!` больше не
> существуют: весь production GPU-код (render-пассы, физика, AO, culling,
> кластеры, гистограмма/адаптация) собирается стабильным rustc → LLVM IR →
> naga → WGSL. Ниже §3.1.5 — исторический разбор DSL-архитектуры: он
> описывает то, что снято, и остаётся как запись решений и цены, которую
> этот путь платил.

## 1. Текущее состояние (факт, сверено с кодом)

> **Исторический снимок DSL.** Раздел описывает состояние до миграции:
> `#[stage]`, `Context<Bundle>`, `wgsl_source()` и сам DSL удалены на этапе 5
> #263 (2026-11-22), см. запись выше. Сейчас entry объявляются
> `#[gpu_entry]` в Rust-крейтах `crates/gpu-*` и переводятся llvm2gpu в
> checked-in `*_generated.wgsl`.

```rust
#[stage(vertex)]
fn vs_main(
    vertex_index: super::VertexIndex,
    ctx: Context<super::QuadContext>,
) -> CompositeVertexOutput {
    CompositeVertexOutput {
        clip_position: ctx.quad[vertex_index],
        uv: ctx.uvs[vertex_index],
    }
}
```

- **Сигнатуры — чистый Rust:** builtin-индексы — newtypes
  (`VertexIndex`/`InstanceIndex`, маппинг по имени типа как у glam);
  ресурсы — bundle `ctx: Context<Bundle>` (обёртка, не атрибут; голая
  структура `input: VertexInput` остаётся настоящим WGSL-параметром);
  location'ы — на полях `WgslInterface`-структур, entry берут struct-input
  (`input.uv`, не голый `uv`); located-возвраты — типом
  `-> Location<0, glam::Vec4>`.
- **Имя entry = имя Rust-функции** (`fn vs_main` → `fn vs_main`);
  `entry = "…"` остался опциональным оверрайдом, пользователей — ноль.
  Неймспейс замкнут: `{vs_main, fs_main}` на 11 entry.
- **Контракты:** bundle-структуры + `#[derive(ShaderContext)]`
  (`GLOBALS`); тесты `stage_globals_declared` (30 имён против сборок),
  `interface_field_order` (порядок полей литералов vs зеркал),
  `entry_points_match_pass_abi` (ABI попасно, не множеством).
  Renderer и `composite.rs` просят entry через `entry_point()`-аксессоры —
  литералов ноль.
- **Сборки** — обычные функции (`wgsl_source()`): типы — naga IR через
  derive (`naga_add_type`), ресурсы — таблицы `Resource` (WGSL-decl +
  `wgpu::BGL` из одного места), константы — const-expression композиты
  (`const quad`/`const uvs`, lowercase чтобы поле === глобалу).
  Известный workaround: writer naga 30 печатает load-only storage как
  голый `var<storage>` (баг `address_space_str`, в IR не решается) —
  постфикс с тестом-пином.
- **Честные границы:** proc-макрос не видит чужих item'ов — соответствие
  «поле → глобал» enforced тестами, не макросом; DSL — Rust-authored WGSL,
  не transpiler (функции не исполняются, семантика на naga/тестах);
  тела entry — DSL-only (шаг «валидный Rust» ниже).

## 2. Принятые решения (журнал)

- **Компромисс по naga (2026-09-08):** `Rust declarations → naga IR`,
  `Rust expressions/functions → собственный Shader IR → WGSL`,
  `naga → финальная валидация`. Не переводить тела на ручной naga IR
  насильно — источник всё равно Rust AST; функции — позже, если появится
  выгода. Отдельный writer и семантический слой (`wgsl.rs → Shader IR`,
  `wgsl_ir.rs`, `wgsl_writer.rs`) — следующим большим рефакторингом,
  когда DSL упрётся, а не наоборот.
- **Типизированный контекст (2026-09-09, бандлы 2026-09-10):** bundle-форма вместо
  per-param `#[wgsl(global)]` и свободных идентификаторов; вложенные
  бандлы — вторыми `Context<T>`-параметрами (`consts: QuadConsts` →
  `consts.quad[idx]`, `maps: LightingMaps` → `maps.albedo_tex`), детект
  wrapper'а generic'ом — ноль изменений макроса. Принцип: бандл, когда
  группа оправдывает свой сегмент (семплируемые карты с общим сэмплером,
  всегда-вместе консты); ≤6 полей — плоско. Поле === глобал, без
  маппинга; трёхуровневые `ctx.camera.view_proj` — поля глобалов, не
  бандлы (стриппер снимает один уровень под известным `ctx`). Типы полей — настоящие (`CameraUniform`,
  `Vec<PerObjectGpu>`) или номинальные DSL-маркеры (`Texture2d`,
  `Sampler`), никогда не инстанцируются.
- **Single-source entry (2026-09-09):** имя → Rust-идентификатор;
  renderer — через аксессуары; ABI попасно в тестах.
- **Порядок миграции (инверсия приоритетов):** сначала дешёвые шаги с
  compile-time эффектом (контекст → типы → резолвинг), собственный
  IR-писатель — последним. Диагностика указывает на Rust-выражение;
  round-trip тесты сохраняются на каждом шаге.

Целевое (без изменений):

```text
Rust declarations ───────┐
                          ├─> Shader module ─> WGSL writer ─> naga
Rust functions ─> AST ───┘       (IR)
```

Требования к движению: Rust — главный источник истины (layout'ы,
интерфейсы, ресурсы, функции, entry); `format!` уходит из семантического
слоя; постобработка WGSL — только задокументированные workaround'ы;
типы/builtins — через symbols, не таблицы строк; до печати — место под
passes оптимизации/валидации.

## 3. Что дальше (по приоритету)

1. **«Валидный Rust» в телах:** выполнен первым срезом —
   `stage_field_uses_resolve` сверяет все не-свизловые `root.field` в
   entry против настоящих определений (`FIELD_NAMES` layout'ов,
   `WGSL_FIELDS` зеркал, `OPENPBR_SLOTS` для `mat`; 151 использование,
   неразрешённый корень — ошибка). Без моков и второго lowering'а:
   оракулы — реальные определения, текст — реальный выхлоп.
   Полная компиляция тел отклонена: orphan-правило запрещает
   `Index<VertexIndex>` для массивов/Vec, DSL-конструктор
   `Vec2::new(x)`-splat расходится с glam, а ~25 моков с угаданными
   сигнатурами дадут ложную уверенность вместо проверки.
   2026-09-10: пункт закрыт как SUPERSEDED — замер показал ~36
   цветных свизлов (`.rg`, `.a`, …) в телах, несовместимых с реальным
   glam (там только `.xyzw`), т.е. честная проверка требует либо
   фейковую числовую башню (та самая ложная уверенность), либо
   переписывание тел под Rust-спеллинги с churn'ом WGSL-текста.
   Матрица покрытия показывает, что rustc ничего не добавит — каждый
   класс ошибок уже ловится: синтаксис — парсингом `syn` (spanned),
   арность — препроходом `check_builtin_arity` (spanned), опечатки в
   вызовах — `stage_calls_resolve` (85) + naga (`no definition`),
   опечатки в ресурсах — `stage_globals_declared` (30) +
   `stage_resources_visible_at_stage` (28) + naga, типы (`vec3` vs
   `vec2`) — naga (WGSL типизирован), порядок полей — тест
   `interface_field_order`, номера биндингов — конструкцией (BGL и
   `bind_group_entries` из таблиц, не проверкой), поведение — 5/5
   пиксельных проб. Вне всех гейтов только same-type перестановки
   аргументов (`mix(a,b,t)` vs `mix(b,a,t)`) — их rustc тоже не ловит
   (шим примет оба). naga — тайпчекер DSL, и он уже в цикле.
2. **`ShaderType`/`TypeId` + enum builtin'ов** — выполнено:
   `shader_lang.rs` (`ShaderType`: скаляры/векторы/матрицы + `Quat`/
   `Vec2A`-алиасы; `ShaderBuiltin`: 36 вариантов с арностью,
   `lerp→mix` в одном месте вместо двух таблиц). Шесть разрозненных
   match-таблиц схлопнуты, `bool` исключён из примитивов (выхлоп тот же
   через старые фолбэки), неверная арность (`dot(x)`, пустой
   `length_sq`) — spanned-ошибка препрохода вместо наги/паники.
   Кернелы/нативные WGSL-имена идут мимо реестра verbatim, как раньше.
3. **Типизированный резолвинг:** выполнен тест-временным срезом —
   `stage_calls_resolve` (85 вызовов: builtins через общий реестр
   `ornis-shader-lang`, нативы, конструкторы, `fn`/`struct` из той же
   сборки; общий крейт-реестр понадобился, т.к. proc-macro крейты не
   экспортируют items) и `stage_resources_visible_at_stage` (28
   table-backed чтений против `visibility`; consts скипаются).
   Вложенные контексты разблокированы следующим шагом.
4. **Декларативный pass-объект** (бывший §3): один объект вместо
   пяти рассинхронизированных мест (таблица, header, BGL, decls,
   runtime binding). Выполнено полностью: `ShaderModule`-билдер
   (секции types → resources → consts → helpers → entries, порядок
   зашит в `emit`, call sites объявляют ЧТО); ручные `format!`-скелеты
   удалены из всех 9 сборок, 7 orphan-обёрток (`vertex_bindings`,
   `fragment_bindings` ×2, `bloom_header_head`, `composite_header_rest`,
   `fragment_head`, `vertex_quad_uv`) инлайнены; `bind_group_entries`
   строит runtime-биндинги из тех же таблиц (номера — из таблицы,
   call site маппит только имя → живой ресурс, 8 сайтов, дрейф доказан
   отсутствием пикселями). Полный `#[shader_pass]` — по необходимости,
   не ради синтаксиса.
5. **Разделить lowering и печать** — выполнено: `syn` строит IR, не
   `format!`. `ornis-shader-lang/src/{ir,writer}.rs` (`IrExpr` 17
   вариантов, `IrStmt` 5, `IrBinOp` 26, `IrCallee`
   Constructor/Builtin/Verbatim/Expr; writer владеет всеми WGSL-спеллингами
   включая квирки `/* names */`, `; `, `else {  }`), lowering в
   `macros/src/wgsl_lower.rs` (чистая функция `syn` → IR: calls
   классифицируются: конструкторы/`ShaderBuiltin`/вербатим; `powi`
   раскрывается в `Binary`-цепочку, свизлы — в `Field`, касты прозрачны),
   `wgsl.rs` ужался до фасада (~150 строк против ~1000: `WgslGen::expr`,
   типы, фрейминг `fn`/compute, те же публичные сигнатуры).
   Доказательства: все существующие exact-string тесты прошли БЕЗ правок
   (байт-идентичность), плюс структурные тесты lowering
   (`lerp` → `Builtin(Mix)`-узел, `powi(2)` → `Mul`-цепочка,
   `let = if` → 2 стейтмента) и writer-тесты в `shader-lang` (13/13) —
   трансляция впервые тестируема без строк. В траверсе ноль `format!`
   (остались только лексика литералов и фрейминг сигнатур).
6. **Расширять подмножество Rust** — закрыт как on-demand: все 11 entry
   транслируются, ни одно тело не требует недостающих конструкций
   (`match`/циклы-шаги/итераторы отсутствуют в шейдерах по факту, а не
   по запрету). Новые конструкции — когда появится тело, которому они
   нужны; IR-граница делает расширение аддитивным (узел + lowering +
   writer), а не правкой траверса.
7. **Compute-DSL для solver-grade кернелов (закрыто 2026-09-15):** `ShaderType::Mat3` (`mat3x3<f32>`; конструктор
   `Mat3::from_cols` — порядок колонок совпадает с WGSL,
   у `from_rows` прямого спеллинга нет и он громко отвергается;
   `Mat3::IDENTITY`/`ZERO`); локальные фикс-массивы
   (`let mut d: [f32; 6] = [0.0; 6];` → `var d: array<f32, 6>`, вложенные
   для гессиана; repeat — только литералы/константы/вложенные формы с
   капом 1024, эффекты молча не переупорядочиваются);
   `helpers(a, b)` в `#[gpu_pipeline]` — стыковка `wgsl_source()`
   хелперов (`#[wgsl_fn]`/`#[kernel]`) впереди entry: proc-макрос не
   видит чужих item'ов, поэтому это конкатенация в runtime, а не инлайн;
   без хелперов `wgsl_source()` остаётся `&'static str`, с ними —
   `String`). Пины: `macros/tests/compute_dsl.rs` (включая naga-валидацию
   LDL-формы 3x3), юниты парсинга `helpers`, physics-тест
   `helpers_stitch_ahead_of_main_and_validate` (gpu-фича).
   Декларации модуля — тоже IR (`IrItem`: storage/uniform/texture/sampler
   как `IrGlobal`, квад-константы, `VertexOutput`; закрытый `IrTexture`,
   типы entry-параметров по семантике из таблицы writer'а): парсинг
   `#[gpu_pipeline]` больше не склеивает WGSL-текст, сырой строкой
   остался только фрейминг сигнатур entry (как в `wgsl.rs`). По дороге
   пойман латентный баг старого шаблона: `const`-массивы нельзя
   индексировать динамически — QUAD/UVS теперь `var<private>`; дефолтный
   vs-параметр — скалярный `u32`, а не `vec3`.

## 3.1 Следующий этап: staged-метапрограммирование (решение 2026-10-17)

> **Статус:** направление выбрано, подтверждается спайком (см. ниже);
> спайк не начат, код не менялся. Обсуждение и разбор альтернатив —
> §4 («wasm», «rust-gpu») и §3.2 (идеи Slang).

**Диагноз.** AO/GTAO остались сырым WGSL (`ao_generated.rs`: «indexed
loops and `continue`, which the DSL does not cover»). Это закрывается
аддитивно (узел IR + lowering + writer). Корневая причина глубже:
proc-macro не видит типов и чужих item'ов. Следы в коде: `helpers(a, b)`
склеивает хелперы конкатенацией строк в runtime, хелперы
lighting/pbr/AO — рукописные строки, полная компиляция тел отклонена
(п.1: orphan rule, свизлы, моки с угаданными сигнатурами). Каждая
следующая возможность (модули, дженерики, трейты, общие хелперы) — это
Rust-фронтенд, дописываемый руками.

**Решение.** Макрос не парсит подмножество Rust и не печатает текст, а
разворачивает тело в обычный Rust-код, который **строит IR** (ваш
`IrExpr`/`IrStmt` или `naga::Module`, как уже делает `naga_ir.rs`) при
вызове. Прецедент — CubeCL (tracel-ai): `#[cube]`, стабильный Rust,
wgpu/WGSL на выходе. Следствия:

- вызов хелпера из другого модуля — обычный вызов функции, резолвит
  rustc; дженерики, трейты, `const` и модули работают без своего
  резолвера;
- роль макроса сводится к единообразному синтаксическому десугарингу,
  которому типы не нужны: `a < b` → `.lt()`, `if` → `select`/`branch`,
  `for` → `loop_range` (для фиксированных границ — разворот на
  трассировке: GTAO 2 слайса × 4 шага); типизирует rustc;
- нативный `if` на трассируемом значении не компилируется (у `Expr` нет
  `PartialOrd`/`bool`) — ошибка на сборке, а не молча зафиксированная
  ветка;
- spanned-ошибки на исходнике и stable-тулчейн сохраняются.

**Один источник, а не два.** Тело пишется один раз, обобщённо по
`S: Scalar`; инстансы: `f32` (CPU, мономорфизация без накладных
расходов), `Expr` (трассировка → IR → naga), опционально `wide::f32x4`
(SIMD-wide CPU; не проверено). Трейт — единственное «зеркало», его
сигнатуры проверяет компилятор, в отличие от отклонённых моков. Семантику,
где CPU и GPU расходятся (FMA-контракция, NaN в `min`/`max`, переполнение
целых, деление на ноль, `as`), трейт фиксирует в одном месте; реализация
для `f32` воспроизводит GPU-семантику там, где это важно. Паритет-тесты в
стиле `gpu_contact_row` остаются обязательными.

Сегодня у GTAO два источника: WGSL-строка `gtao_arc` и CPU-функция
`ao::gtao_sample`, связанные комментарием «the same closed form» и
тестом. Staged-подход убирает дубль.

**Граница «переносимого ядра».** Единый источник возможен только там, где
есть CPU-аналог: чистая математика (`contact_math`, `gtao_arc`, хэши,
falloff), циклы с фиксированными границами, `Mat3`/фиксированные
массивы. Ресурсы, текстуры, производные, барьеры, atomics и
workgroup-память — «GPU-оболочка»: у неё нет CPU-двойника, и моки
текстур не пишутся; проверяется она на lavapipe, как сейчас.

**Цены.**

- обобщённый код нужен над своими `Vec3<S>` либо над локальным трейтом
  векторных операций (`glam::Vec3` реализует его как CPU-инстанс — orphan
  rule не мешает, трейт свой); эргономика хуже (трейтовые границы вместо
  операторов), её надо мерить;
- переписывается lowering (`wgsl_lower.rs`); `ir.rs`/`writer.rs` и
  `naga_ir.rs` переиспользуются;
- паритет CPU/GPU остаётся предметом тестов, а не гарантией типов.

### 3.1.1 Способы подачи: явный `S`, скрытые generics (выбрано), подмена имён

Подмена смысла (типы, литералы, сравнения, `if`/циклы) есть в любом
staged-подходе; вопрос в том, где она живёт (решение 2026-10-17):

1. **Явный `S: Scalar` в сигнатуре.** Прозрачен, проверяется rustc;
   минимальный вариант для спайка.
2. **Скрытые generics — предпочтительный вариант.** Автор пишет
   `fn gtao_arc(h: f32, n: f32) -> f32`; макрос синтаксически заменяет
   `f32` на `S` и `Vec3` на `Vec3<S>`, оборачивает литералы (`lit(0.5)`)
   и сравнения, а `if`/`for`/`match` превращает в вызовы builder'а. Код
   выглядит как обычный CPU-код. Вызов другого ядра `helper(x)`
   резолвится сам: rustc выводит `S` по аргументам, макросу не нужно знать,
   ядро это или обычная функция. Именно generics решают резолвинг
   вызовов, поэтому убирать их «совсем» нельзя, а прятать от автора можно.
   Не проверено: вывод `S` для голых литералов (`gtao_arc(1.0, 2.0)`).
3. **Подмена имён (prelude swap).** Одно тело раскрывается дважды: нативно
   и в модуле, где `f32`/`Vec3` переопределены на GPU-типы. Generics нет, но
   вызов `helper(x)` на GPU-раскрытии должен указывать на GPU-версию
   хелпера, а макрос не видит чужих item'ов (та же стена, что у
   `helpers(a, b)`); обходы (парные модули, реэкспорты) хрупкие. Не берём.

Что спрятать нельзя (текст одинаковый, семантика нет): `&&`/`||` на GPU
вычисляют обе стороны; `as` и переполнение целых ведут себя иначе; циклы
с границами, известными на этапе компиляции, разворачиваются (раздутие
кода), для динамических нужен свой конструктор цикла; присваивание
внутри ветки не ложится на замыкания (две ветки захватывают `&mut`) —
нужна SSA-подобная перестройка в макросе; нужно отличать значения времени
компиляции от значений времени выполнения (в CubeCL для этого `comptime`).
Чем естественнее код, тем больше работы у макроса и тем хуже диагностика
(«expected `S`, found `f32`» там, где автор `S` не писал).

### 3.1.2 Долгосрочный вариант: «rust-gpu без nightly» через LLVM IR

Идеал — тот же исходник, собранный двумя компиляторами, без переписывания
тела. rust-gpu делает это через кодогенератор на nightly. Без nightly
доступны четыре стабильных уровня съёма: AST (proc-macro, до типизации),
MIR (`--emit=mir`: до мономорфизации, трейтовые вызовы не разрешены,
формат нестабилен), **LLVM IR** (`--emit=llvm-ir`: после мономорфизации и
оптимизаций, вызовы разрешены) и wasm (типы теряются, §4). Оптимальный —
LLVM IR.

Проба 2026-10-17 (стабильный `rustc 1.97.1`, `wasm32-unknown-unknown`,
`no_std`, `-C opt-level=3 -C panic=abort -C target-cpu=mvp --emit=llvm-ir`,
nightly не понадобился): GTAO-подобная функция (цикл по `&[V3]`,
`continue`, `sqrt`, `sin`, сравнение) дала ~15 видов инструкций (`load`,
`getelementptr`, `fmul`/`fadd`/`fsub`/`fdiv`, `fcmp`, `icmp`, `select`,
`phi`, `br`, `or`, `ret`); структура разобрана SROA в скаляры, `sqrtf`
пришёл как `llvm.sqrt.f32`, `sinf` остался вызовом (подменяется по имени),
`continue` стал обычными переходами. Язык трансляции конечен и мал — в
отличие от открытого «подмножества Rust» в макросе. Это игрушечное ядро,
не весь GTAO: текстуры и ресурсы в пробе не участвовали.

Что остаётся сложным:

- **итераторы как указатели:** цикл по срезу превратился в `phi ptr` с
  шагом 12 байт и `icmp eq ptr`; нужно восстановить «ресурс + индекс»
  (provenance через `phi`/`select`/`getelementptr`) — главная
  нетривиальная часть;
- структуризация control flow (naga требует структурного CFG);
- ресурсы и входы: атрибутов на параметрах (как `#[spirv(binding)]`) на
  stable нет — метаданные выдаёт proc-macro на функции + обёртка entry;
- libm-вызовы (`sin`/`pow`/`exp`) подменяются по символам, паники —
  в `discard`/`unreachable`, bounds-check снимается;
- uniformity (LLVM может переставить вызовы, требующие равномерного
  control flow);
- дрейф текста LLVM IR между версиями Rust (смягчается закреплённым
  `channel = "1.97"`); парсер — свой для нужного подмножества либо LLVM
  через `llvm-sys`/`inkwell` (тяжёлая системная зависимость);
- по объёму это отдельный компилятор, сопоставимый с SPIR-V-фронтендом
  naga, а не доработка макроса.

**Вариант без собственного транслятора: LLVM IR → LLVM SPIR-V backend →
naga (2026-10-18).** Вместо того чтобы писать LLVM IR → `naga::Module`,
можно отдать IR готовому бэкенду LLVM с Vulkan-окружением (триплет
`spirv-unknown-vulkan`, логическая адресация; OpenCL-вариант
`spirv32`/`spirv64` не годится, см. §3.1.4) и скормить SPIR-V naga
(`spv-in` → `wgsl-out`). Что это снимает: структуризацию control flow и
печать SPIR-V. Чего не снимает и что не проверено:

- IR от rustc собран под wasm32 (другие triple и datalayout); его надо
  переписать под SPIR-V-цель — это хак;
- `phi ptr` из пробы (цикл по срезу) в SPIR-V с логической адресацией
  недопустим без `VariablePointers`: сложность переезжает внутрь
  LLVM-бэкенда, который может отвергнуть такой IR без внятной
  диагностики;
- бэкенд Vulkan в LLVM развивался под HLSL/Clang, а не под Rust-код;
- нужен внешний `llc` подходящей версии (не nightly, но системная
  зависимость).

Выбор между «свой транслятор» и «LLVM-бэкенд» решает проба: первый даёт
контроль над указателями, второй — меньше кода, но с непрозрачными
отказами.

Общее для всех путей и не зависящее от выбора: `#[derive(BindGroup)]`,
раскладка из naga (§3.2), `naga_ir.rs`, паритет-тесты CPU/GPU и граница
«переносимое ядро / GPU-оболочка».

### 3.1.3 Порядок и критерии

Основной путь — скрытые generics (единственный, который покрывает
шейдеры, собираемые во время выполнения, §4). rust-gpu (спайк C) —
равный кандидат для заранее собираемых пассов: после проверки его
состояния 2026-10-18 (§4) он больше не «запасной». LLVM-IR-проба
(спайк B) параллельна и ограничена по объёму. Сравнение кандидатов идёт
на одном ядре и одним харнессом (§3.1.4).

**Спайк A (скрытые generics).** Одно ядро — `gtao_arc` + horizon march,
по ступеням; на каждой меряется сложность макроса и читаемость ошибок:

1. явный `S` без переписывания тела;
2. скрытые generics: макрос переписывает типы, литералы и сравнения;
3. инстанс `f32` сравнивается с `ao::gtao_sample` (при успехе
   `gtao_sample` удаляется как дубль);
4. инстанс `Expr` → naga → lavapipe, расхождение с CPU в пределах
   нескольких ulp;
5. оценка эргономики: читаемость тела, ошибки трейтовых границ,
   количество правил переписывания в макросе.

Если ступень 2 даёт неприемлемые ошибки или раздувает макрос — основным
становится rust-gpu или LLVM-IR-путь.

**Проба B (LLVM IR → naga).** Взять функцию из пробы выше и перевести её
LLVM IR в SPIR-V/`naga::Module`, двумя способами: собственным
транслятором на нескольких десятках инструкций (с восстановлением
«ресурс + индекс» для цикла по срезу) и через LLVM SPIR-V backend
(§3.1.2). Критерий: если анализ указателей укладывается в небольшой крейт
или бэкенд принимает IR — LLVM-путь реальный кандидат; если разрастается
или отвергает — остаются скрытые generics и rust-gpu.

**Спайк C (rust-gpu).** Шейдерный крейт через `cargo-gpu`, цель
`spirv-unknown-naga-wgsl`; ядро `gtao_arc` + horizon march и один пасс с
текстурами. Проверки: lavapipe и расхождение с CPU в пределах нескольких
ulp; браузерная валидация WGSL (Tint); раскладка общих структур
(`glam::Vec3` — 12 байт, выравнивание 4, а `vec3` в WGSL выровнен на 16;
`WgslStruct`-ассерты остаются нужными); depth-текстуры, comparison-
сэмплеры, cube-array, multisampled; `textureSample` в неравномерном
control flow (валидатор naga); варианты MSAA 1×/4× через const-generic
(тип текстуры нельзя сделать специализационной константой); общий
`no_std`-крейт собирается и на 1.97, и на нужном nightly; `cargo
outdated`-гейт и время CI.

Тот же механизм «одно тело — `f32` / `f32x4` / `Expr`» снимает вопрос о
SIMD-кодогенерации ([#113](https://github.com/kemperrrrr/ornis/issues/113),
IDEAS §31): это ещё один инстанс трейта, а не отдельный преобразователь
AST.

### 3.1.4 SPIR-V как общая граница и харнесс сравнения (2026-10-18)

SPIR-V → WGSL переводится средствами naga (`spv-in` → `wgsl-out`), и
rust-gpu делает ровно это своей целью `spirv-unknown-naga-wgsl`. Поэтому
SPIR-V — удобная граница между фронтендом и WGSL: подходит любой
фронтенд, выдающий SPIR-V из поддерживаемого naga подмножества. Не
«любой SPIR-V»:

- по документации naga 30.0.1 `spv-in` — primary, `wgsl-out` — secondary:
  самое слабое звено — печать WGSL, а не разбор SPIR-V;
- `spv-in` принимает ограниченный набор capabilities (`Shader`,
  `VulkanMemoryModel`, `Int8`/`16`/`64`, `Float16`/`64`, `GroupNonUniform*`,
  `RuntimeDescriptorArray`, `StorageImageMultisample` и др.); остальное
  отвергается в strict-режиме; `Kernel` (OpenCL-вариант) не поддержан —
  нужен Vulkan/Shader-вариант;
- WGSL добавляет свои правила (uniformity и др.), SPIR-V их не знает.

Харнесс: прогнать SPIR-V кандидата через `naga` (валидация и вывод в WGSL)
и сравнить, что отвергается, на одном и том же ядре. Так сравниваются
rust-gpu (спайк C), LLVM SPIR-V backend (проба B) и любой другой
SPIR-V-фронтенд за короткое время. Состояние `wasm2spirv` в 2026 не
установлено. Прямая генерация naga IR из staged-builder'а (спайк A) от
этой границы не зависит.

### 3.1.6 Stable Rust→GPU: цель rust-gpu без nightly (2026-11-07)

**Решение.** wasm2gpu и macro-DSL не производственный путь: wasm теряет
типы, а DSL не масштабируется на модули/дженерики. Производственная
миграция продолжается на `llvm2gpu` — стабильный rustc → LLVM IR →
naga/WGSL/SPIR-V. Целевой уровень эргономики — rust-gpu: обычный
`no_std`-крейт, cargo-сборка, атрибуты entry и типизированные ресурсы,
но без nightly и без `spirv-builder`.

**SDK, не сырой импорт.** Новая операция GPU добавляется типом или
функцией `ornis-gpu-shader` (`Storage`, `Uniform`, `Texture2d`,
`DepthTexture2d`, workgroup, builtins, скалярная математика). Кернел —
безопасная `pub fn` с `#[gpu_entry]`. Он не объявляет `extern "C"` и не
зовёт `ornis_gpu` по имени: единственный `unsafe extern` живёт в
приватном `abi` SDK, а методы с `#[inline(always)]` инлайнятся в него.
`ornis-gpu-histogram`, `ornis-gpu-adapt` и `ornis-gpu-gtao` собраны так.

**Хост-сборка SDK считает, а не паникует.** Скалярная математика
`ornis-gpu-shader` вне `wasm32` считает через `libm` (раньше — `panic!`),
поэтому шейдерный крейт — исполняемая эталонная реализация: математику
OpenPBR считает и CPU, и GPU из одного кода. Приёмка порта — численное
сравнение с эталоном (`openpbr_math_parity` в `crates/render/src/shaders/math.rs`):
совпадение по каждому лейну в пределах `2e-5`, то есть расхождение только в
последнем ulp между `std` и `libm`. Побочный эффект, который стоит помнить:
раз дубликаты (`DRY`) между эталоном и портом — суть приёмки, такие места
помечены `// qual:allow(dry, fragment)` с причиной, а не слиты в один код.

**Математика OpenPBR — отдельный крейт.** `crates/gpu-openpbr` держит
`math::brdf` (Френель, GGX/видимость, Орен–Найяр, sheen), `math::color`
(яркость, ACES, sRGB, октаэдры, split-sum IBL) и `math::layers` (coat, тонкая
плёнка, трансмиссия, subsurface, эмиссия). Функции говорят лейнами `Vec3`, а
покомпонентные операции (`mul3`, `lerp3`, `max3`) расписаны скалярно: транслятор
читает LLVM IR, где перегрузка оператора над структурой — агрегат, а не три
`f32`-операции. Порядок-чувствительные операции (`dot3`, `length3`,
`cross_lane`, `normalize_lane`) идут через SDK.
Тест `shader_kernels_do_not_declare_extern_imports` не даёт вернуть
ручной импорт в эти три крейта.

Слои поверх математики — `crates/gpu-openpbr/src/layers`: `base.rs`
(диелектрик/металл, палитура, фаззи, экранные члены — specular AA, санитайзер
HDR, отладочные виды) и `transmission.rs` (BTDF, подповерхность, эмиссия). Это
те же тела, что в `render::shaders::helpers`, но собранные как Rust: и
forward-PBR, и отложенное освещение вызывают их как обычные функции, и
компилятор инлайнит их в один IR. Параметр `mat: OpenPBRMaterial` не перенесён —
эталон передаёт всю запись материала и никогда её не читает. Численных врат у
слоёв нет по построению (эталонные тела DSL-only и на CPU не компилируются),
поэтому приёмка — пиксельный паритет прохода, а инварианты
(`нулевой вес — нулевой вклад`, `без палитуры база не темнеет`) держат восемь
тестов в `layers/tests.rs`.

**Маппинг идей rust-gpu на stable:**

| rust-gpu (nightly) | ornis (stable), реализовано |
|---|---|
| `#[spirv(compute(threads(N)))]` | `#[gpu_entry(compute(threads(N)))]`, `threads(X, Y)` и `threads(X, Y, Z)`; кернел — обычная безопасная `pub fn`, без `extern "C"` и `no_mangle` |
| `#[spirv(fragment)]` | `#[gpu_entry(fragment)]`; entry — имя функции (`fs_main`) |
| `#[spirv(vertex)]` | `#[gpu_entry(vertex)]`; entry — имя функции (`vs_main`); всегда возвращает struct с `@builtin(position)` |
| `#[spirv(global_invocation_id)]` | первый `u32` параметр entry (`global_invocation_id.x`) |
| `#[spirv(global_invocation_id)]` newtype | ещё нет; нужен для entry, читающих несколько builtins |
| `#[spirv(storage_buffer, descriptor_set, binding)]` | `#[gpu(storage_buffer, group = G, binding = B, read_only)] Storage<T>`; `group`/`binding` живут в атрибуте, а макрос вписывает их в тип |
| `#[spirv(uniform, descriptor_set, binding)]` | `#[gpu(uniform, group = G, binding = B)] Uniform<S: GpuStruct>` |
| `spirv-std` resource methods | `Storage::load/store/len/is_empty`, `Uniform::field_f32/field_u32/vec4_lane/plane_distance`, `Vec3::dot/length` |
| теги uniform-структур (руками) | `impl GpuStruct for S { const ID; const FIELD_TAGS }` — макрос читает их из типа и пишет в метаданные |
| `spirv-std` math | `log2`, `exp2`, `sqrt`, `abs`, `sign`, `clamp`, `mix`, `fract`, `sin`/`cos`/`acos`, `pow`, `smoothstep`, `atan2`, `dot3`, `length3`, `cross_lane`, `normalize_lane` |
| `#[spirv(vertex_index)]`, `#[spirv(instance_index)]` | `vertex_index()`, `instance_index()` — импорты, а не параметры entry: скомпилированная сигнатура остаётся `vs_main()` |
| `#[spirv(location = N)]` входы/выходы | `vertex_input_lane::<LOC, LANES, LANE>()`, `vertex_store_2::<LOC>`/`vertex_store_4::<LOC>`, `fragment_input_lane::<LOC, LANES, LANE>()`, `fragment_store_at::<LOC>`; тело читает и пишет интерфейс через них, а объявляет его транслятор |
| текстура / depth / упакованная | `#[gpu(texture_2d)] Texture2d`, `#[gpu(depth_texture_2d)] DepthTexture2d`, `#[gpu(texture_2d_u32)] Texture2dU32`: `load` на mip 0, `width`/`height`; `u32`-текстура отдаёт слово лейна 0 |
| workgroup и барьер | `WorkgroupU32`, `WorkgroupAtomicU32`, `workgroup_barrier` |
| builtins | `global_invocation_lane::<AXIS>`, `local_invocation_index`, `fragment_uv::<LANE>`, `fragment_store` |
| `spirv-builder` / `cargo-gpu` | `xtask build-shaders` (cargo rustc `--emit=llvm-ir` → llvm2gpu → WGSL/SPIR-V; `--check` в CI) |
| shader-крейт под nightly | обычный `no_std`-крейт workspace; host — `no_std`-lib, GPU — `wasm32-unknown-unknown` + LLVM IR |

Типизированный слой — **write-time только**: методы `Storage`/`Uniform`
инлайнятся в те же `ornis_gpu` импорты, что писались руками, поэтому WGSL
типизированного кернела байт-в-байт равен WGSL варианта с `extern "C"`
(это пинит `crates/gpu-shader/tests/abi_parity.rs` на паре одинаковых
кернелов).

Ресурсные параметры **остаются в сигнатуре**, а не вырезаются макросом:
`Storage`/`Uniform` — ZST, и rustc сам выбрасывает их из
скомпилированного entry, поэтому в IR остаётся прежний `cs_main(i32)`.
Это проверено на `opt-level` 0/1/2/s/3. Обратная сторона: с `extern "C"`
rustc ругается `improper_ctypes_definitions` на ZST-параметр, а с
`no_mangle` — на конфликт с `export_name`, поэтому и то и другое из
кернела убрано, а `export_name` ставит макрос. Проверки, которые даёт типы:

- `Storage<T, ReadOnly>` не имеет `store` — попытка записи в readonly
  биндинг не компилируется (`tests/ui/read_only_storage_has_no_store.rs`);
- `Uniform::field_u32::<F>()` сверяет тег поля `F` с `FIELD_TAGS` в `const`
  контексте — чтение `u32` из `vec4`-поля не компилируется
  (`tests/ui/uniform_field_tag_mismatch.rs`);
- вид биндинга в атрибуте обязан совпадать с типом параметра
  (`tests/ui/binding_kind_must_match_type.rs`).

**Формат метаданных.** `#[gpu_entry]` пишет в `#[used]`-глобал
`ornis_gpu_shader_meta_<entry>` запись
`entry=<name>;workgroup=x,y,z[;uniform=<id>:<tags>[,<id>:<tags>]]`;
имя глобала несёт entry, поэтому в одном крейте помещается vertex и
fragment (пасс собирает их в один модуль), а `ornis-llvm2gpu::meta` читает
все записи и больше не требует `--workgroup`/`--types`. Прежняя форма без
суффикса в имени (`ornis_gpu_shader_meta`) и прежний `types=6,6,2` тоже
читаются, чтобы старые артефакты не ломались.

**Этапы:**

1. Билдер `xtask build-shaders`: one-shot rustc → llvm2gpu → артефакты,
   кэш по hash; общий GPU-харнесс с `wasm2gpu-testkit` для паритета.
2. ABI под #243: readonly storage, `arrayLength`, `vec4` storage и
   uniform-plane dot; кернел `cull_compact` на Rust. `xtask build-shaders`
   собирает shader-крейт через cargo и пишет checked-in WGSL; entry,
   workgroup и uniform-теги идут из `#[gpu_entry]`, `--check` ловит дрейф.
   Выбран **index compaction**: compute пишет compacted `u32`-индексы,
   indirect vertex stage делает `per_objects[visible_indices[instance]]`.
   Паритет с legacy WGSL и indirect-vs-direct пиксельные гейты зелёные;
   M1 A/B (GPU timestamps, 100 сэмплов): few −55%, many −82%,
   all-visible −80%, late-reject −75% против прежнего WGSL.
3. Эргономика (сделано): `#[gpu_entry(compute(threads(N)))]`, типизированные
   `Storage`/`Uniform`/`Vec3`, `GpuStruct` с самопубликующимися тегами,
   извлечение entry/workgroup/uniform-метаданных из LLVM IR; шейдерный крейт
   собирается обычным cargo, кернел `cull_compact` переписан на типизированный
   SDK без изменения WGSL.
4. Кластерное назначение (`ornis-gpu-cluster`) на том же пути: checked-in
   `cluster_generated.wgsl`, entry `cs_main`. Подмножество дополнительно
   принимает `llvm.umin`/`umax`, `uitofp nneg`, hex-литералы `f32`,
   `zext i1` в 0/1 и значение, определённое в цикле и прочитанное после
   единственного выхода.
5. Вложенные natural loop с одним выходом каждый: внутренний `break`
   остаётся внутри своего `loop`, выход внутреннего цикла продолжается
   во внешнем. `break`, покидающий сразу два цикла, по-прежнему отвергается.
6. Вложенное поле uniform — тег `7` и следом id структуры (`671` это
   `vec4` и struct 1). Один storage-биндинг — одна переменная: второй
   тип элемента отвергается, два read-only биндинга остаются
   `var<storage>` и могут алиаситься. Ядро `gtao_arc` (cos/sin)
   переводится. Марш горизонта тоже: `fs_main` читает
   `@location(0)` UV квада, глубину и нормаль, и опускает два цикла
   (срез и шаг) с `acos`/`cross`/`normalize`. Центр пикселя
   восстанавливается через `inv_view_proj`, взгляд — из `camera_pos`,
   радиус шага — проекция `center + screen_x * radius` через
   `view_proj`. Параметры лежат в тех же uniform, что у хоста.
   Односэмпловый проход берёт этот модуль из
   `gtao_generated.wgsl`; сам кернел — `#[gpu_entry(fragment)]` на SDK.
   Четырёхсэмпловый путь остаётся рукописным.
7. `texture_load_2d_f32` читает `texture_depth_2d` скаляром,
   `texture_load_2d_f32x4` — одну компоненту `texture_2d<f32>`, а
   `texture_load_2d_u32` — слово лейна 0 `texture_2d<u32>` (mip 0).
   Размеры той и другой — `textureDimensions`. `fs_main` пишет
   `fragment_store_f32x4` в `@location(0) vec4<f32>` и читает
   `@builtin(position)`. Compute держит `array<u32, 256>` и
   `array<atomic<u32>, 256>`: `workgroupBarrier`, `atomicAdd`,
   `atomicLoad`, `atomicStore`. Скалярная математика GTAO и гистограммы
   (`acos`, `clamp`, `mix`, `sign`, `abs`, `log2`, `cross`, `normalize`)
   опускается в одноимённые builtin. `fptoui`/`sitofp` переводят
   пиксель в тексель и ширину текстуры во `f32`. Значение, рождённое
   в цикле и прочитанное после него не только в блоке выхода, пишется
   в локальную переменную. Гистограмма автоэкспозиции — `#[gpu_entry(compute(threads(8, 8)))]`
   из `ornis-gpu-histogram`: те же биндинги и `HistogramParams`, что у
   прохода, и модуль `histogram_generated.wgsl`. Адаптация —
   `#[gpu_entry(compute(threads(1)))]` из `ornis-gpu-adapt`: тот же
   histogram storage, `AdaptParams` и exposure, модуль
   `adapt_generated.wgsl`. Оба кернела и марш GTAO идут через SDK, без
   собственного `extern "C"`.

**Перевод пассов (этап 3).** Composite, HDR composite, fog, bloom, aa_edge, TAA,
gbuffer, outline и forward-PBR переехали целиком:
`crates/gpu-composite` — обычный `no_std`-крейт на SDK (`#[gpu_entry(vertex)]`
рисует квад из двух констант модуля по `vertex_index`,
`#[gpu_entry(fragment)]` семплирует два слоя, декодирует UI из sRGB и
смешивает по альфе); `xtask build-shaders --package ornis-gpu-composite
--entry all` пишет checked-in `crates/render/src/shaders/composite_generated.wgsl`,
а `crates/render/src/shaders/composite_generated.rs` держит его через
`include_str!` и таблицу ресурсов. Паритет — `crates/render/tests/
composite_parity.rs`: переведённый шейдер и DSL-версия (заморожена в
`tests/data/composite_dsl.wgsl`) рисуются в один таргет с одними текстурами,
пиксели совпадают (допуск ±1 на округление). Дрейф артефакта ловит
`quality --ci` (`build-shaders --check`). HDR composite (`crates/gpu-hdr-composite`) добавляет к тому же шаблону
uniform-поля (`BloomParams`: threshold/intensity/mode/pad, `ExposureParams`),
`switch` из `if/else if` по mode и ACES в ядре; паритет гоняется по всем трём
mode (`crates/render/tests/hdr_composite_parity.rs`). Fog (`crates/gpu-fog`) — первый пасс с depth-текстурой и матрицей из
uniform-полей: `inv_view_proj` читается по колонкам (`vec4_lane` по слоту 4..8),
восстановление мира — `m · clip` с делением на `w`, дальше `length`/`exp` и та же
ACES-кривая. 4x-вариант отличается **одной** декларацией (глубина —
`texture_depth_multisampled_2d`), поэтому у транспорта появился
`TextureSampling::Listed` и флаг `--multisampled-textures 0:2`; два артефакта
(`fog_generated.wgsl`, `fog_msaa_generated.wgsl`) проверяются оба.
Bloom (`crates/gpu-bloom`) — яркостный порог с `smoothstep`-коленом: добавился
импорт `gpu_smoothstep` (одна инструкция, не разложение в `clamp`-куб).
aa_edge (`crates/gpu-aa-edge`) — первый пасс, который был написан не на DSL, а
сырым WGSL: градиент яркости, выбор оси, два тапа и mode-слово (FXAA/SMAA).
TAA (`crates/gpu-aa-taa`) — самый широкий по входам пасс: цвет, глубина,
motion, упакованная прошлая глубина (`texture_2d<u32>`, новый
`Texture2dU32`/`texture_load_2d_u32`, лейн 0 — слово `R16Uint`) и история, плюс
два выхода (`@location(0)` — показанное, `@location(1)` — история для
следующего кадра). Окрестностный clamp — индексированные циклы по радиусу с
`sqrt` (импорт `gpu_sqrt`), YCoCg-кодирование/декодирование, отбраковка истории
по разрыву глубины и `mix` по feedback. 4x-вариант снова отличается одной
декларацией (`texture_depth_multisampled_2d`), поэтому у пасса два артефакта и
паритет гоняется по трём наборам параметров (`crates/render/tests/
aa_taa_parity.rs`), сравнивая оба цветовых аттачмента.
Gbuffer (`crates/gpu-gbuffer`) — первый пасс с полноценным вершинным
интерфейсом: три `vec3`-варшингa (мир-позиция, нормаль, тангент), `vec2` uv,
flat `u32` индекса материала и `vec4` прошлой позиции, пять float-таргетов плюс
два целочисленных (id материала и упакованная прошлая глубина). Два вершинных
entry в одном крейте (`vs_main` по `instance_index` и `vs_main_indirect` по
списку видимости) — отсюда `is_entry`/`Stage::of` по префиксу имени и имя entry
в naga вместо канонического `vs_main`. Записи `per_objects`/`materials` читаются
пословно (`Storage<u32>` + `from_bits`): матрицы — по колонкам, нормаль через
inverse transpose. Паритет — `crates/render/tests/gbuffer_parity.rs`: оба
шейдера рисуются с одним инстансом, одним материалом и одной камерой, и
сравниваются все семь аттачментов. Вершинный модуль отдельным артефактом
(`--entry vs_main`) отдаётся forward-PBR-пассу: layout пайплайна обязан
покрывать только биндинги своего entry, поэтому узкий модуль ему достаточно.
Outline (`crates/gpu-outline`) — второй вершинный пасс и первый, у которого
стадии собираются **раздельно**: вершинный модуль читает четыре буфера
(`camera`, `per_objects`, `outline_indices`, `outline_flags`), фрагментному не
нужен ни один, а `--entry all` сложил бы их в модуль с биндингами, которых у
фрагментной трубы нет. Поэтому два артефакта (`--entry vs_main` и
`--entry fs_main`) и оба проверяются `build-shaders --check`. Разворот оболочки
идёт в объектном пространстве: реплика запекает радиус сущности в масштаб
модели, так что мировой отступ был бы тонким на крупных объектах. Паритет —
`crates/render/tests/outline_parity.rs`: обе версии рисуют один треугольник в
один таргет при всех трёх значениях флага, и гейт отдельно проверяет, что кадр
не пустой, а цвета `0`/`1` и `2` действительно различаются.
Forward-PBR (`crates/gpu-pbr`) — самый широкий фрагментный пасс: пятнадцать
биндингов, включая `texture_depth_2d_array` (spot/CSM атласы),
`texture_depth_cube_array` (кубы точечных теней), два `texture_cube` IBL и
`texture_2d` split-sum LUT. Математика слоёв не переписана: пасс вызывает
`ornis-gpu-openpbr` — тот же порт, что гейтится против эталона численно
(`openpbr_math_parity`), поэтому здесь остались только то, что делает сам
проход: таблица биндингов, обход источников (восемь uniform-светильников, затем
список кластера), три селектора теней и сборка членов. Материал читается
пословно (`Storage<u32>` + `from_bits`, запись из двадцати `vec4`), uniform-блок
`Lighting` — по тегам: `array<Light, 8>` между скалярами сдвигает `light_count`
на байт 1168, а `csm` идёт за ним на 1184. Для этого у поля uniform-структуры
появился тег массива (`TYPE_TAG_ARRAY`: элемент и длина) и запись вложенных
структур в метаданных (`GpuStruct::NESTED`) — транслятору нужны поля вложенной
структуры, а поле называет её только по id. Динамический индекс в такой массив —
отдельный импорт (`nested_array_vec4_lane`), он опускается в `Access` по
рантайм-индексу внутри фиксированного uniform-массива: это
`lighting.csm.vps[cascade].cols[lane]`. Куб-массивы требуют возможности
`CUBE_ARRAY_TEXTURES` — валидатор просит её только когда модуль объявляет такую
текстуру. Паритет — `crates/render/tests/pbr_parity.rs`: сцена с направленным
светом (каскадный путь), точечным (кубический путь), материалом с coat и fuzz,
твёрдыми IBL-картами и LUT `(1, 0)`; смещение uniform-блоков отдельно
закреплено против хостовых записей в тесте `pbr_generated`. Второй entry того
же крейта — `fs_main_textured` (артефакт
`crates/render/src/shaders/pbr_textured_generated.wgsl`): те же слои, но три
роли материалов (base color, metallic-roughness, emissive) сэмплируются в
начале и складываются в факторы до цикла света, а `TEXTURED_PBR_RESOURCES`
переиспользует номера forward-пасса и добавляет свои (16–18 текстуры, 19 общий
сэмплер). Второй entry меняет инлайнинг rustc, поэтому помощники с `ptr` в
подписи помечены `#[inline(always)]`; гейт `translated_textured_pbr_matches_the_dsl_pixels`
сравнивает кадр с замороженной DSL-версией и отдельно требует, чтобы карты
меняли картинку.
Skinned-вершина (`crates/gpu-skinning`) — тот же интерфейс, что у gbuffer, но
четыре joint-индекса приходят `vec4<u32>` и четыре веса `vec4<f32>`; обе
палитры (текущая и предыдущая) читаются пословно, блендинг идёт по матрице
джойнта, нормаль — по её inverse transpose. Для этого у вершинной стадии
появился целочисленный четырёхлейновый вход: `vertex_input_u32x4::<LOC, LANE>`
(`@location(4) @interpolate(flat) in4_: vec4<u32>`), потому что `vec4<u32>` —
один location, а не четыре. Паритет — `crates/render/tests/skinning_parity.rs`:
оба модуля рисуют один треугольник с ненулевой палитрой (четыре джойнта с
разными поворотами, ни один вес не единица), неравномерным масштабом объекта и
флагом `motion_valid` в двух положениях; фрагментная стадия упаковывает
позицию, нормаль, индекс материала и прошлую позицию в одну цель, чтобы один
кадр закрывал все варьинги.

Общая обвязка паритетных
гейтов (генератор изображений, загрузка текстуры, рендер depth-рампы, подсчёт
расхождений, half-float кодирование) — `crates/render/tests/common/parity.rs`.
Так же переводятся остальные пассы: крейт-кернел → артефакт → `include_str!` +
таблица ресурсов → пиксельный гейт против DSL-версии.

Вершинная стадия пост-пассов — тоже артефакт: `crates/gpu-quad` держит одну
таблицу углов и UV на все полноэкранные пассы и экспортирует её как entry
`vs_main_quad` (`crates/render/src/shaders/quad_vertex_generated.wgsl`).
Отложенное освещение и оба AO (SSAO/GTAO) связывают общий вершинный модуль и
свой фрагментный, поэтому имя не `vs_main`: пассы, у которых своя вершинная
стадия под этим именем (fog, bloom, composite, hdr-composite, gbuffer, outline),
зависят от `ornis-gpu-quad`, и два entry с одинаковым именем столкнулись бы в
их сборке — `#[gpu_entry]` экспортирует символ, а метаданные называют глобал по
имени entry. Тест `the_artifact_spells_the_shared_table` сверяет литералы
углов с `STANDARD_QUAD`/`STANDARD_UVS`, а `entry_points_match_pass_abi`
разбирает каждый артефакт и проверяет, что запрошенный имя-стадия в нём есть
(имя, которого нет в модуле, падает не на сборке, а на создании пайплайна).

Блит панели статистики (`crates/runner/src/stats/window.rs`) — тоже артефакт:
`crates/gpu-blit` даёт `vs_main` и `fs_main` одним модулем
(`crates/runner/src/stats/blit_generated.wgsl`), и это единственный растровый
пасс, у которого вершинная стадия пишет **только** `@builtin(position)`, без
единого `@location`-выхода — такому entry соответствует структура из одного
члена, и транслятор её принимает. Фрагмент читает `@builtin(position)`
(`fragment_position_lane::<LANE>`) вместо UV: панель и поверхность меняют размер
независимо, поэтому координата пикселя обрезается до `dim - 1`, а не
интерполируется. Гейт `translated_blit_copies_the_panel_like_the_hand_written_shader`
сверяет пиксели с замороженной рукописной версией (`tests/data/blit_handwritten.wgsl`),
рисуя таргет строго больше панели по обеим осям: иначе «пиксели совпали» ничего
не значит — ни один шейдер не вышел бы за панель.

Физика переведена тем же путём: `crates/gpu-avbd` (rung-1 `cs_main` —
инерциальная диагональ Гессиана и диагональный LDL; rung-2 `cs_main_row` — строка
контакта и плотный 6×6 LDL с флагом breakdown) и `crates/gpu-si`
(`cs_main_contact` — итерация широкого последовательного импульсного солвера по
батчам контактов) дают артефакты `crates/physics/src/gpu/*_generated.wgsl`.
Записи читаются пословно (`Storage<f32>` + таблица смещений
`ornis_gpu_si::layout`), потому что те же буферы читает CPU; смещения сверяются
с `offset_of!(GpuBatch, …)` тестом `gpu_batch_words_match_the_si_kernel_layout`.
Паритет — device-гейты `avbd_row_solve_device_round_trip`,
`gpu_contact_row_matches_cpu_kernels` и `gpu_solver_tracks_cpu_engine`:
транслированные ядра против CPU-референсов на устройстве.

**Диагностика отказов (2026-11-22).** `TranslateError::Unsupported` несёт место —
функцию, блок и цитату инструкции IR (`llvm ir is outside the supported subset in
cs_main, block body: %r = frem float 1.0, 3.0`). Место пишут и парсер (у него есть
точный текст строки), и цикл понижения. Без этого порт rung-2 упирался в
«вне подмножества» без указания, где именно; с ним нашлось, что `pointer_step`
требовал кратности индекса GEP четырём, а LLVM после фолдинга размера элемента
печатает байтовый GEP со страйдом 1 — теперь константный индекс обязан быть
выровнен, а вычисленный делится на `WORD_BYTES`.

**Ограничения control flow (на 2026-11-12, после #267).** Всё, что вне
подмножества, отвергается при трансляции (`TranslateError::Unsupported` /
`Parse`), а не транслируется молча неверно.

- Стадия определяется префиксом имени entry (`vs_main_indirect`, `fs_main_msaa`
  — та же стадия), а имя entry уходит в naga как есть: два entry одной стадии
  в одном модуле не конфликтуют.
- `@location` несёт тип, а не только ширину: `vecN<f32>` (N = 2..4), `vec3`
  занимает 12 байт при выравнивании 16, а скалярный `u32` — flat-варшинг
  (`@interpolate(flat)`) и целочисленный таргет.
- Поддерживается: diamond `if`/`else` с `phi`, ранний `return`
  (`if cond { return; }`), `switch` (в том числе из `match` по целому:
  несколько значений на один `case` — одна ветка, `phi` на общем merge
  получает присваивание на каждое ребро), natural `loop` с одним
  заголовком и одним выходом (`while`, `for` по индексу,
  `break`/`continue`), вложенные такие циклы, LLVM `select`.
  Список `case` может занимать несколько строк — так его печатает rustc.
- Цикл, у которого выходы ведут в **разные** блоки, и `break 'outer`
  (выход сразу из двух циклов) отвергаются: один `break` в Naga
  заканчивает только ближайший `Loop`, а выход из двух сразу требует
  флага и повторов `break` на каждом уровне.
- Irreducible CFG отвергается; бесконечный цикл без выхода — тоже
  (`infinite_loop_is_rejected_not_mistranslated`).
- Барьеры: uniformity условия и числа итераций не доказывается, поэтому
  барьер внутри любого `if`/`loop` и барьер после раннего `return`
  отвергаются, даже если ветка заведомо однородна. Барьер на верхнем
  уровне после сошедшегося diamond разрешён. Алгоритмы с барьером в цикле
  (Hi-Z mip-chain в одном dispatch, prefix-scan, bitonic sort в shared
  memory) пока разносятся на отдельные dispatch по фазам.
- Память: `alloca`, `getelementptr`, `load`, `store` по 4-байтным словам,
  `llvm.memset`/`llvm.memcpy` с константным размером. Локальный массив
  (`let mut a = [..]`, LLVM печатает его как `alloca [N x i8]`) становится
  локальной `array<u32, N>`, константа модуля (`static QUAD`, LLVM отдаёт её
  как `[N x i8] c"…"`) — приватным глобалом с теми же байтами; доступ —
  access chain по номеру слова, `f32` читается и пишется через `bitcast`, так
  что биты сохраняются точно (и таблицы целых, и таблицы float). Шаг
  `getelementptr` берётся из типа (4 байта — слово, агрегат — его размер);
  `i8`-GEP со страйдом 1 — это уже посчитанное байтовое смещение (так LLVM
  печатает его после фолдинга размера элемента): константное обязано быть
  кратно 4, а вычисленное делится на 4 и становится номером слова. `[0.0; N]`
  разворачивается в `llvm.memset` и опускается в пословные записи.
  `unreachable` (путь паники) в entry или в инлайновом pointer-хелпере
  завершает invocation `return`. Исключение — не-инлайновый скалярный
  хелпер: его паника возвращает ноль типа результата, и вызывающий
  продолжает с этим значением (подробнее ниже).
- Функции крейта: вызов не-entry функции опускается в `naga::Function`
  (скалярные параметры; скалярный, `{ float, float }` или `void` результат),
  поэтому помощнику не нужен `#[inline(always)]`. Литеральный
  `{ float, float }` проходит через `ret`, `call`, `extractvalue` и
  `insertvalue` как named-структура Naga; другие литеральные структуры,
  агрегатные параметры и агрегатные `phi`/`select` отвергаются. Результат
  entry остаётся скалярным `float` или `void`: `{ float, float }` в `ret`
  entry отвергается с именем entry и подсказкой вернуть два float по
  отдельности. Порядок — по
  зависимостям; рекурсия отвергается (шейдер не умеет рекурсию), а тело вне
  подмножества (например, `rust_begin_unwind` с `ptr`-параметром)
  пропускается, пока его никто не зовёт; вызов такого помощника — ошибка с
  причиной и подсказкой (`#[inline(always)]`).
- Ошибка разбора или lowering одной entry не скрывает соседние: остальные
  entry того же модуля транслируются и попадают в WGSL/SPIR-V, а отвергнутая
  записывается в `Translated::failures`. Хелперы, достижимые только из
  упавшей entry, вычищаются из модуля. Выбор `--entry <name>` для упавшей
  entry возвращает `Err`, а не частичный модуль; `xtask build-shaders`
  по умолчанию тоже падает на непустом `failures` и принимает частичный
  модуль только с явным `--allow-skipped-entries`. Валидация Naga идёт один
  раз для собранного модуля: её ошибка перечисляет выжившие entry, но не
  делится по entry, в отличие от ошибок lowering.
- Помощник с указателем в подписи (`&T`, `&mut T`, `&[T]`) **встраивается** в
  место вызова (`src/inline.rs`): WGSL не умеет параметры-указатели. Тело
  инлайнится с переименованием локальных имён, подстановкой аргументов и
  общим продолжением на все `ret`, поэтому указатель не пересекает границу
  функции, а база (локальный массив, константа модуля) известна в вызывающем.
  `&[T]` с длиной, известной на этапе компиляции, приходит как один указатель
  (`for x in slice` разворачивается), и такой кернел транслируется.
- `phi ptr` и `select i1, ptr, ptr` принимаются, пока все входящие указатели
  идут от одного выделения: база остаётся той же, а значение несёт смещение в
  словах (обход буфера указателем). Указатель, выбирающий между двумя разными
  выделениями, отвергается — в Naga нет значения-указателя.
- `poison`/`undef` в скалярных `phi`/`select` становятся нулём ожидаемого
  типа: LLVM помечает так значения, которые нельзя наблюдать, и шейдеру всё
  равно, какое из них выбрать. Для `{ float, float }` такого нуля нет:
  агрегатный `poison`/`undef` отвергается, оба поля нужно вставить явно.
- Отвергается: слайс с длиной, известной только в рантайме (fat pointer
  `{ptr, len}` — нет ни `arrayLength` для локальной памяти, ни указателя на
  storage в ABI), `ptrtoint`/`inttoptr` и `ptr`-арифметика вне GEP
  (адрес GPU-буфера не число; сообщение об ошибке это называет),
  `or disjoint` и прочие флаговые варианты опкодов; `opt-level=3` может
  развернуть циклы вне подмножества.

**Межкрейтовый код (issue #282, 2026-11-28).** Шейдер может вызывать обычные
(не `#[inline]`) функции другого крейта — своего воркспейса или `no_std`-крейта
с crates.io. rustc печатает такой вызов как внешний `declare` в модуле
вызывающего, поэтому `xtask build-shaders` собирает `.ll` всего замыкания
зависимостей (второй `cargo build` с `--emit=llvm-ir` в **глобальном**
`RUSTFLAGS`) и передаёт набор в
`ornis_llvm2gpu::translate_modules_with_meta_and_sampling`. Слияние модулей
повторяет `llvm-link`: одинаковое определение в двух модулях сворачивается,
расходящееся — `TranslateError::UnsupportedType` (тихо взять одно тело нельзя).
`translate_types_modules_and_workgroup` делает то же для кернела без
`#[gpu_entry]`-метаданных.

Вложенная wasm32-сборка идёт **без покрытия**: `cargo llvm-cov` инструментирует
не только через `RUSTFLAGS`, но и через собственный `RUSTC_WRAPPER` и
`__CARGO_LLVM_COV_*`, а у wasm32 нет `profiler_builtins` — с
`-C instrument-coverage` сборка падает с `can't find crate for
profiler_builtins`. Общий хелпер `ornis_gpu_abi::coverage` снимает обёртку,
семейство `__CARGO_LLVM_COV_*` (по префиксу: при уже заданном `RUSTC_WRAPPER`
0.8.7 добавляет `__CARGO_LLVM_COV_RUSTC_WRAPPER_PRE_EXISTING`),
`CARGO_ENCODED_RUSTFLAGS` (cargo предпочитает его `RUSTFLAGS`, поэтому иначе
теряется дописанный `--emit=llvm-ir`) и сам флаг, оставляя остальные флаги
вызывающего. `scrub` зовут `ornis-wasm2gpu-testkit::compile_wasm`, `abi_parity`,
тесты `llvm2gpu` и сборка самого шейдера в `xtask`; сборка замыкания в `xtask`
берёт тот же список у `nested_build_removals`, потому что ей нужно дописать
`--emit=llvm-ir` к сохранённым флагам.
Тест-кит при этом заменяет `RUSTFLAGS` своими флагами целиком: гость — это
wasm32, и хостовые флаги (`-C link-arg=-Wl,-z,relro`, `target-cpu=native`) ломают
его сборку. Внешний тестовый бинарь при этом измеряется.

Флаг обязан быть в глобальном `RUSTFLAGS`, а не в
`CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS`: cargo применяет
target-scoped переменную только когда глобальный `RUSTFLAGS` пуст, а CI-шард
test экспортирует `RUSTFLAGS=-C link-arg=-fuse-ld=mold` — с target-scoped
формой флаг молча терялся и сборка не писала `.ll`. Обратная сторона: пока
`RUSTFLAGS` задан, cargo **перестаёт применять** `CARGO_TARGET_*_RUSTFLAGS` к
этой сборке, включая возможный `-C opt-level` для wasm32. Собственный IR
шейдера при этом собирается отдельным `cargo rustc`, который target-scoped
флаги ещё видит, поэтому тела зависимостей и шейдера могут разойтись по
оптимизации; `xtask` предупреждает, если такая переменная задана. Для
host-сборок (build-scripts, proc-macros) глобальный `RUSTFLAGS` при
`--target` не применяется, так что они не затронуты. Заданный `RUSTFLAGS`
перекрывает и rustflags из `.cargo/config*.toml` (`build.rustflags`,
`target.<triple>.rustflags`) — они тоже не дойдут до сборки замыкания.

Что именно расширено в подмножестве — только формы, которые порождает чужой
код, и каждая с явной ошибкой при несовпадении:

- `libm`-математика `f32` (`sinf`, `cosf`, `tanf`, `expf`, `logf`,
  `sqrtf`, `powf`, `atan2f`, `fmodf`, `floorf`): вызов заменяется
  WGSL-builtin'ом, а software-тело не опускается — иначе оно упирается в
  `f64`/таблицы. `fmodf` builtin'а не имеет и считается по битам, а не как
  `x - y * trunc(x / y)`: округлённое частное даёт неверный остаток при
  большом частном (`fmodf(1e8, 3)` считалось `0`, в C — `1`), `y = ±inf`
  давало `NaN` вместо `x`, а знак нуля терялся. Реализация повторяет
  musl/`libm::fmod`: отбраковка `NaN`-случаев, ранний возврат `x` при
  `|y| = inf` и `|x| < |y|`, затем точное сведение значащих битов по
  модулю и масштабирование степенью двойки. Совпадает с C побитово, включая
  `fmodf(-0, y) = -0`, `fmodf(x, ±inf) = x` и `NaN` для `fmodf(±inf, y)` и
  `fmodf(x, 0)`; на GPU это отдельный гейт
  `fmod_on_the_gpu_matches_c_bit_for_bit`.
  `sincosf` builtin'ом не заменяется: литеральная пара `{ float, float }` уже
  опускается, но настоящее тело считает в `double` и в подмножество не входит.
  Если rustc
  встроил тело libm-функции в caller ещё до IR (`logf` при `opt-level=1`),
  вызова нет и опускается тело; замена работает для вызовов, доживших до IR.
  Один и тот же `logf` поэтому может дать libm-тело или WGSL `log` в
  зависимости от того, встроил ли rustc тело — результат в пределах контракта,
  но не обязательно один и тот же.

  Модель — **finite-math**: арифметика шейдера считается дающей конечные
  `f32`, и `NaN`/`±inf` libm в общем случае не воспроизводятся. Следствия:
  вне домена функции WGSL оставляет результат builtin'а неопределённым;
  `NaN`-payload и знак не сохраняются; знак нуля сохраняется только там, где
  понижение написано от битов (`fmodf`, `copysignf`). Исключение — сам
  `fmodf`: он посчитан от битов, поэтому его поведение на `-0`/`±inf`/большом
  частном — часть контракта, а не расхождение.

  Это контракт по области определения, а не побитовый паритет. Для `powf`
  с неконстантным показателем и потенциально отрицательным основанием
  отрицательное основание с целым показателем считается как
  `sign * pow(abs(x), y)` (знак — по нечётности `y`); нецелый показатель при
  `x < 0` даёт `NaN`, а `x = 0, y < 0` — `+inf`, как в C. Константный
  показатель знаковую ветку не эмитит: `2.0` становится `x * x`; целый
  константный `c ≠ 2` на потенциально отрицательном основании становится
  `select(pow(abs(x), c), -pow(abs(x), c), x < 0)` при нечётном `c` и просто
  `pow(abs(x), c)` при чётном — это один `select`, а не ветка по показателю,
  и `powf(-2.0, 3.0)` даёт `-8`, как в C. Константный нецелый показатель на
  таком основании остаётся обычным `pow`: в C там `NaN`, а в WGSL домен
  неопределён. Константный целый отрицательный показатель на нулевом основании
  (`pow(abs(0), -c)`) эмитит обычный `pow`, который в WGSL неопределён; путь
  при runtime основании возвращает `+inf`, как в C. Основание, которое lowerer
  доказал неотрицательным (`abs`, `sqrt`, `exp`, `max(x, 0)`), идёт в обычный
  `pow`. Переполнение может
  отличаться. `atan2f` — это WGSL `atan2`, но начало координат
  (`atan2f(±0, ±0)`) не восстанавливается: в C это `±0`/`±π` по знакам нулей,
  в WGSL результат не ограничен, и в пределах finite-math такой вызов не
  ожидается; контракт помечает его как неподдерживаемый, а не подставляет
  значение, которого C не обещает. `logf` определён только при `x > 0`,
  `sqrtf` — при `x >= 0`; вне домена libm вернул бы `NaN`/`-inf`, а WGSL
  оставляет результат builtin'а неопределённым, и шейдер не должен на него
  полагаться. У `sin`/`cos` WGSL гарантирует точность только на `[-π, π]`;
  у `tan`/`exp`/`pow`/`atan2` WGSL задаёт лишь «inherited accuracy» — как у
  библиотеки реализации, без бюджета в ulp, поэтому числовой предел заранее
  не доказывается и паритетный гейт утверждает бюджет `1e-4` относительный
  (примерно в 840 раз выше `f32`-эпсилона `1.19e-7`), на сумму выражения;
  `fmodf` сравнивается побитово в отдельном гейте (`fmod_on_the_gpu_matches_c_bit_for_bit`), а не в суммирующем;
- `llvm.fmod.f32`/`llvm.frem.f32` не существуют. LLVM `frem` — инструкция для
  `f32` остатка, которая эквивалентна C `fmodf`. Инструкция `frem` всё ещё не
  поддерживается;
- `llvm.copysign.f32` — перенос бита знака (`(x & !SIGN) | (y & SIGN)`), а не
  ветвление по `signbit`: ветвление неверно читает `-0.0`;
- `llvm.trunc`, `llvm.rint`/`llvm.nearbyint` (в WGSL `trunc`/`round`;
  `llvm.round` в список не входит — он округляет половину от нуля, поэтому
  отвергается, а не подменяется);
- `llvm.ctlz`/`llvm.cttz`/`llvm.ctpop` → `countLeadingZeros`/
  `countTrailingZeros`/`countOneBits`;
- `f32`-непосредственные `NaN`/`±inf`: в WGSL для них нет литерала, и naga
  отвергает `NaN`. Значение собирается из его битов (`bitcast<f32>(u32)`),
  поэтому таблица `INFINITY`/`NAN` из `libm`/`micromath` не превращается в
  другое число;
- `bool` шириной один байт (`Naga::BOOL_WIDTH`): `bool` в IR четырёхбайтный,
  а WGSL знает только однобайтный, и naga отвергал тип;
- `i8`-значения (#293): байт едет в младшем байте 32-битного слова и всегда
  канонизирован в `0..=255` — `-1i8` это `0xFF`, а не `0xFFFFFFFF`. Литерал
  сворачивается в байт на каждом типизированном месте (`select`, `phi`,
  аргумент вызова, `return`, источник каста). `zext` — маска, `sext` —
  `(x << 24) >> 24`, `trunc to i1` — младший бит; `switch i8` маскирует и
  селектор, и `case`, поэтому `i8 -1` — это `case 255`. `sitofp i8` сначала
  расширяет знак, `uitofp i8` — маскирует, `fptosi`/`fptoui … to i8`
  маскируют результат. Переполнение при такой конверсии заворачивается
  маской младшего байта, а не насыщается: LLVM в этом случае даёт poison,
  поэтому насыщение не требуется (`300.0` → `44`, `-200.0` → `56`).
  Арифметика по `i8`, `icmp` по нему и `load`/`store i8`
  отвергаются с подсказкой расширить до `i32`: память читается и пишется
  словами, отдельных байтовых линий нет. `i16`/`i64`/`i128` отвергаются по
  ширине — одно слово на любое целое;
- `load volatile`/`store volatile`: маркер доступа, а не отдельная семантика.
  В этом подмножестве `load`/`store` адресуют только `alloca` и private-копии
  констант модуля (`MemoryBase::Local`/`Constant`), то есть память одного
  инвокейшна; порядок и повторные обращения к ней ненаблюдаемы. Storage и
  workgroup доступны только через импортные вызовы, не через `load`/`store`;
  если для них появится `MemoryBase`, политику volatile нужно пересмотреть.
  `force_eval!` в `libm` читает локальную `alloca` после обычного `store`, и
  такой загрузки достаточно;
- `llvm.memcpy`/`llvm.memset` с `i1 true`: флаг volatile у интринсиков
  игнорируется по той же причине — обе базы лежат в `Local`/`Constant`.
  Копирование остаётся обычной записью слов;
- `load atomic`/`store atomic` (с `volatile` или без) остаются за границей
  подмножества: у GPU-доступа нет обещанного порядка и атомарности. Парсер
  отвергает их отдельной ошибкой, а не принимает за обычную или volatile
  загрузку;
- `addrspace(0)`: это умолчание LLVM, напечатанное явно (так бывает в
  рукописном IR). Тело функции нормализуется одним сканером на строку —
  инструкцию или терминатор, — до разбора любой формы, поэтому
  `ptr addrspace(0)` значит ровно то же, что `ptr`, где бы он ни стоял:
  `load`/`store`, база `getelementptr`, типы `phi`/`select`/`icmp`, результат
  и аргументы `call`, `ret`, `define`-заголовок. Ненулевое пространство —
  отдельный именованный отказ, а незакрытая скобка — ошибка разбора;
- вызов, возвращающий `ptr`, отвергается и без присваивания результата
  (`call ptr @f()`), и с ним: в WGSL указатель не может быть значением. Оба
  варианта дают одну именованную ошибку с callee и местом в IR, а маркеры
  `tail`/`musttail`/`notail` на форму вызова не влияют;
- `unreachable` в функции с результатом (default `switch`, panic-блок после
  `br`): naga не принимает `return` без значения, поэтому путь обязан
  закончиться `return`. В не-инлайновом скалярном хелпере он возвращает ноль
  типа результата, и вызывающий продолжает с этим значением. В entry и в
  инлайновом pointer-хелпере тот же `return` завершает invocation: тело
  pointer-хелпера встроено в entry, а отдельного вызова у него нет. В LLVM
  сам путь — undefined behaviour;
- `switch` с недостижимой default-ветвью (rustc так печатает исчерпывающий
  `match`): общий постдоминатор становится `EXIT`, но если все ветви
  возвращают, `switch` тоже возвращает. Zero-return для самой ветви описан
  выше;
- таблицы констант для switch-lookup (`[N x float]`): LLVM печатает элементы
  как шестнадцатеричные `double` или десятичные литералы, транслятор сохраняет
  их точные биты в `array<u32, N>` и читает через `bitcast<f32>`;
- функция, все пути которой дивергентны (паник-шим чужого крейта): её вызов
  отбрасывается, тело не опускается. Раньше `add_helpers` пытался опустить
  такое тело и валил модуль на панике, до которой исполнение не доходит.

Опускаются только функции, **достижимые** из entry (`reachable_helpers`):
замыкание приносит весь код зависимости — `f64`-таблицы `libm`, её
паник-шимы — и трансляция не должна падать из-за конструкции, которую шейдер
никогда не вызывает.

Быстрый путь: `ornis_llvm2gpu::needs_dependency_closure` отвечает, есть ли в
модуле вызов, которого он сам не определяет (кроме `llvm.*`-интринсиков и
импортов SDK). У большинства шейдеров таких нет, и `xtask build-shaders` не
делает вторую сборку cargo — время сборки шейдеров не изменилось.

Поддерживаемые и проверенные крейты и функции:

| Крейт | Что проверено |
| --- | --- |
| `ornis-gpu-wave` (воркспейс, фикстура) | обычные `pub fn` без `#[inline]`: `smoothstep`, `wave` (зовёт `smoothstep` через ту же границу), `weighted_sum` (число итераций приходит из uniform, поэтому цикл остаётся `loop`; rustc всё равно частично разворачивает его ×4 — пролог `n < 4`, тело по 4 итерации и остаток, — и паритетный гейт гоняет `n = 0, 3, 4, 7`, покрывая все три ветки) |
| `libm` 0.2 (crates.io) | `copysignf` — обычное тело из замыкания; `atanf` — настоящее тело с `load volatile` и таблицами `switch` (в отображение builtin'ов не входит); `sinf`/`cosf`/`tanf`/`expf`/`logf`/`sqrtf`/`powf`/`atan2f`/`fmodf`/`floorf` — не тело, а WGSL-builtin (`fmodf` — точный остаток по битам, совпадает с C побитово, включая `-0`/`±inf`/большое частное; `powf` — знак отрицательного основания при неконстантном показателе и при целом константном через `select`, `powf(x, 2.0)` → `x*x`, остальные константы и неотрицательные основания — обычный `pow`); `fabsf`/`fdimf`/`fmaxf`/`fminf`/`truncf`/`ceilf`/`roundf` — известные интринсики |
| `micromath` 2 (crates.io, ручная проверка) | `abs`, `sqrt`, `sin`, `cos`, `floor`, `ceil`, `round`, `fract`, `signum` |

Не поддержано и отвергается с понятной ошибкой: `f64`-арифметика
(`fpext`/`fptrunc`, `double`) в теле helper'а, 16-битные скаляры в памяти,
агрегатные параметры и агрегатные `phi`/`select`.
`load volatile`/`store volatile` в подмножестве: маркер стирается и доступ
опускается как обычный. Литеральная пара `{ float, float }` проходит через
`ret`, `call`, `extractvalue` и `insertvalue`. Для `libm`-функций из таблицы
выше, которые заменяются WGSL-builtin'ом, software-тело не опускается (и не
обязано быть в подмножестве), поэтому `f64` и `volatile` внутри него больше
не препятствие. Настоящее тело `sincosf` по-прежнему считает в `double` и не
опускается; пара как результат вызова уже в подмножестве, и отказ одного entry
не скрывает соседние. `#[inline(always)]` для остальных helper'ов ничего не
меняет: тело всё равно вне подмножества, помогает только функция без `f64` в
теле — либо внешний интринсик, который транслятор уже знает (`llvm.sqrt`).

**Прочие ограничения:** stable rustc; read-only storage остаётся `var<storage>`,
а запись в тот же биндинг повышает его до `read_write` (два типа на одном
биндинге отвергаются; запись в `Storage<_, ReadOnly>` по-прежнему
запрещена типом); вложенный natural loop с одним выходом и вложенное
uniform-поле принимаются; entry — `#[gpu_entry(compute(..))]`,
`#[gpu_entry(vertex)]` и `#[gpu_entry(fragment)]`; в одном шейдерном крейте
может быть несколько entry — у каждой свой глобал метаданных
(`ornis_gpu_shader_meta_<entry>`), и `llvm2gpu` опускает все найденные
entry в один модуль, поэтому пасс с vs+fs — это один крейт и один WGSL
(общие биндинги дедуплицируются по `(group, binding)`, а одинаковый id
uniform-структуры обязан совпадать по тегам); `xtask build-shaders --entry
all` собирает такой модуль, `--entry <name>` оставляет один entry;
пропущенная entry по умолчанию делает сборку красной (с `::error` и строкой
в `GITHUB_STEP_SUMMARY`), а `--allow-skipped-entries` нужен только для
осознанно частичного артефакта;
runtime-материалы остаются на staged Shader IR; `wasm2gpu` не возвращается
в производство.

## 3.2 Что взять у Slang (идеи, не зависимость)

Slang как зависимость не берём: это C++-библиотека и другой язык, а мы
теряем «один Rust-источник для CPU и GPU». Переносятся идеи:

1. **Группа ресурсов как структура (`ParameterBlock`).**
   `#[derive(BindGroup)]` над структурой с полями вроде `Uniform<Camera>`,
   `Storage<[Light]>`, `Texture2d<f32>`; индексы биндингов выводятся из
   порядка полей, группы выделяются по частоте обновления
   (frame / view / material / object). Это не отклонённые const-generic
   биндинги (§4): индекс не зашит в тип, а выводится. Заменяет ручные
   таблицы `Resource { group, binding, … }`.
2. **Раскладка считает один движок.** `naga::proc::Layouter` как
   источник; сверка с `offset_of!`/`size_of`, как в `WgslStruct`. `vec3`
   в storage — только через явный тип с паддингом, без автопаддинга.
3. **Модули и интерфейсы.** То, что в Slang решают `import` и
   `interface`, в staged-модели решают Rust-модули и трейты — своего
   резолвера не нужно.

Проблему «много биндингов» язык не снимает: она упирается в лимиты
WebGPU (по умолчанию 4 bind group, 8 storage-буферов и 16 sampled-текстур
на стадию; сверять со спецификацией). Рабочие приёмы — упаковка данных в
меньшее число буферов, texture arrays, атласы; группы по частоте
обновления помогают уложиться в 4 группы. Для браузерного редактора
(WebGPU/WASM) это важнее выбора языка шейдеров.

## 4. Отклонённые альтернативы (чтобы не возвращаться)

- **Rust → wasm → WGSL (2026-10-17).** Идея: stable-rustc даёт wasm, его
  переводят в WGSL. Отклонено: у naga нет wasm-фронтенда (входы SPIR-V,
  WGSL, GLSL), существующий `wasm2spirv` — экспериментальный. Wasm
  стирает информацию: структуры, `vec3`, `bool`, `u32` против `i32`;
  вся память — линейная и адресуется `i32`, а GPU нужны типизированные
  ресурсы и адресные пространства (shadow stack, alias-анализ, promotion
  стековых слотов — мини-оптимизатор); `sin`/`cos`/`pow`/`exp`/`fma` —
  вызовы libm, а не инструкции (в шейдер попал бы программный `sinf`);
  паники и bounds-check тянут `core::panicking`; LLVM не знает про
  uniformity WGSL (`textureSample`, барьеры); ошибки теряют spans.
  Информации строго меньше, чем у rust-gpu (MIR/типы) и у макроса
  (исходник). Если идти по пути «компилятор без nightly», вход лучше
  брать на уровне LLVM IR, а не wasm (§3.1.2).
  Research note про перевод адресных пространств поверх линейной памяти
  Wasm: [wasm-segmented-memory.md](wasm-segmented-memory.md). Это не
  принятая замена пути Rust → Shader IR → WGSL.
- **rust-gpu — не отклонён, равный кандидат (пересмотрено 2026-10-18;
  первая запись 2026-10-17 называла его запасным).** Nightly изолируется
  (шейдерный крейт со своим `rust-toolchain.toml`, сборка через
  `spirv-builder`/`cargo-gpu` в xtask/CI, прецедент `exclude` для
  `third_party/rustqual`), поэтому не он главный довод против. Что
  выяснилось при проверке состояния проекта (по данным релизов, CHANGELOG
  и PR #493 Rust-GPU/rust-gpu, получено поиском; по исходникам не
  перепроверено):
  - проект активен под эгидой сообщества Rust-GPU: v0.10.0 (2026-10-01,
    `nightly-2026-07-03`), v0.11.0 (2026-10-13, `nightly-2026-08-15`,
    rustc 1.99.0); у каждого релиза свой жёстко закреплённый nightly,
    несовпадение — ошибка сборки;
  - есть встроенная цель `spirv-unknown-naga-wgsl` (с v0.10.0-alpha.1,
    PR #493): SPIR-V → WGSL через naga — риск пути SPIR-V → WGSL на
    WebGPU снят наполовину: путь существует, но много compiletest падает
    на naga (неподдержанные расширения и capabilities, нет `u8`/`i8`,
    неизвестные инструкции, вершинный шейдер обязан возвращать
    `@builtin(position)`), и проверку в CI убрали;
  - версии совпадают с нашими: rust-gpu 0.11 — naga 30 и glam 0.34
    (по умолчанию), у нас в `Cargo.lock` naga 30.0.1, wgpu 30.0.1,
    glam 0.34.1; поддерживается окно версий glam (`glam_0_30`…`0_34`),
    поэтому `cargo outdated`-гейт сегодня не конфликтует, но вернётся,
    когда выйдет новая версия glam раньше, чем её поддержит rust-gpu;
  - `cargo-gpu` собирает CPU-код стабильным тулчейном, а конфигурация
    лежит в `[package.metadata.rust-gpu]`; `Vec3A` запрещён в SPIR-V
    intrinsics/asm.

  Остающиеся цены: rust-gpu работает только заранее, без runtime —
  шейдеры, собираемые во время выполнения (граф материалов; сейчас
  `materialx` WGSL не генерирует, но IDEAS планирует «OpenPBR → WGSL через
  naga»), он не покрывает, это довод за staged-подход; Rust-раскладка не
  равна WGSL-раскладке (`glam::Vec3` — 12 байт/выравнивание 4, а `vec3`
  в WGSL — 16), `WgslStruct`-ассерты остаются нужными; uniformity
  (`textureSample` в неравномерном control flow, валидатор naga);
  варианты MSAA — две сборки (тип текстуры, а не константа); общий крейт
  обязан собираться и на 1.97, и на закреплённом nightly (`no_std`,
  ограниченные фичи), а код придётся чинить при смене nightly; CI шаблона
  11–30 минут. Проверка — спайк C (§3.1.3), сравнение — харнесс §3.1.4.
  Выигрыш: настоящий Rust (модули, трейты, дженерики, `no_std`-крейты,
  `match`/`Option`/итераторы с родной семантикой, обычные диагностики
  rustc).
- **Бесконечное расширение macro-DSL как есть (2026-10-17).** Сегодня не
  потолок (`#[stage]` покрывает все entry, нехватка — отдельные
  конструкции), но не масштабируется на модули, дженерики и трейты: без
  типов и видимости чужих item'ов каждая такая возможность — отдельный
  самописный резолвер.

- **Build-time compiler (build.rs с парсингом исходников)** — дублирует
  proc-макросы без инкрементальности cargo, хрупок (cfg/алиасы/
  re-export/expansion). Всё нужное достижимо иначе (п.1–3 выше). Цена —
  аддитивное время сборки + проект кэширования ради паритета с
  бесплатным. Разбор от 2026-09-09.
- **Const-generic биндинги (`Uniform<0, 0, T>`)** — group/binding живут
  в одном массиве на пасс; зашивка в тип превращает правку layout'а в
  правку сигнатур. Имена возвращаются строками в билдере.
- **`shader_module!` (module-level DSL)** — мощный cross-item анализ,
  но нестандартный синтаксис ради задач, решаемых функциями-сборками.
- **«Избавиться от макросов» как цель** — закон сохранения метаданных:
  она переезжает, а не исчезает. Цель — убрать их из семантического
  кода (выполнено).
- **Налог `.0`** — newtypes живут только в сигнатурной позиции, тела
  используют голый идентификатор; отдельное правило lowering'а не нужно.
- **Маркер-типы entry (`EntryPoint`-трейты)** — макросу нужна строка в
  момент экспансии, чужой `impl` он прочитать не может: строка осталась
  бы в `entry` anyway, тип — второе написание того же. Выбран один
  источник (имя функции → WGSL → аксессуар → пайплайн).
- **Суперседы (было → стало, 2026-09-09):** per-param `#[wgsl(global)]`
  → `Context<T>`; `entry = "…"` → имя функции; `QUAD`/`UVS` → lowercase;
  legacy `vs`/`fs` → `vs_main`/`fs_main`; мёртвый `hdr_fragment_vs_entry`
  удалён; `#[wgsl(builtin/location)]` в entry — ноль (newtypes +
  struct-inputs).

## 5. Связанные документы

- [Идеи движка и долгосрочное направление](../../IDEAS.md), §4.5.
- [План реализации](../../PLAN.md), раздел «Rust → WGSL».
- [Wasm → GPU: сегментированная виртуальная память](wasm-segmented-memory.md)
  — research note про перевод адресных пространств поверх линейной
  памяти Wasm; не принятая замена пути Rust → Shader IR → WGSL.
