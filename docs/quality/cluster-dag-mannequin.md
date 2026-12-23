# Cluster DAG: starter mannequin

## Scope

`assets/starter/ual1_standard.glb` (Quaternius UAL-1, CC0) is the model used
by `examples/anim.rs`. Its one mesh has two material primitives, one skin,
and 43 animations. This probe treats each primitive's raw `POSITION`,
`NORMAL`, `TEXCOORD_0`, and indices as a separate **static** mesh. It does
not evaluate the node transforms, inverse bind matrices, rest pose, clips,
morphs, or skinning. In particular, this is not a test of the animated
mannequin as displayed by `anim`.

Run the in-repository CPU smoke test in release mode:

```sh
cargo test --release -p ornis-assets --test mannequin_cluster_dag -- --nocapture
```

The test builds a DAG per imported primitive, checks that its finest
meshlets reproduce every nondegenerate source triangle with the original
winding, and compares CPU flat selection against the hierarchy walk at five
distances. It also checks that each cut has the same unmatched directed
edges by exact position as its source primitive, preserving the existing
material boundaries. This topology check does not prove pixel-level quality
or rule out self-intersections. It reports cluster and triangle counts, build time, and the
levels of a separately generated static LOD chain. The chain is a geometry
diagnostic, **not** the actual production LOD path for the skinned model,
and its levels are not matched to the DAG by screen error. Build times are
single observations, not a performance benchmark.

## Preliminary isolated CPU probe

In this sandbox the repository's Rust 1.97 toolchain and crates.io package
archive access were unavailable. An isolated release-mode harness built
copies of the repository's DAG, meshlet, and LOD modules with Rust 1.88,
using the vendored meshopt source and the 0.1.2 upstream meshopt tag. A
small independent reader extracted the attributes and indices directly
from the GLB; it did **not** run `ornis-gltf`. The same selection, finest
triangle, and boundary-edge assertions as the repository test passed for both primitives.
This is useful preliminary evidence, not a substitute for running the
repository test, GPU rendering, or a benchmark on M1.

| Raw primitive | Source vertices | Source triangles | DAG clusters | DAG levels |
|---|---:|---:|---:|---:|
| 0 | 3,389 | 5,732 | 325 | 6 |
| 1 | 5,157 | 8,012 | 361 | 5 |

At five eye distances (1.5, 3, 8, 20, 100 times each primitive's maximum
bounding-box extent, `pixels_per_unit = 1303.7`, threshold 1), selected
triangle counts were respectively:

- primitive 0: 5,648; 4,736; 2,496; 1,786; 794;
- primitive 1: 3,413; 2,372; 1,440; 1,044; 964.

The two primitives have independently computed extents and may select
mixed levels. These counts show that the CPU cut can simplify real source
geometry; they do not establish visual equivalence or frame-time savings.

## Next checks

1. Run the committed test with the project's actual toolchain and importer.
2. Exercise both primitives as static geometry through the GPU DAG draw,
   check that the DAG path actually ran, and compare views and camera
   movement against the source and an ordinary LOD reference. Include the
   material boundary; verify images, not just cluster counts.
3. Measure GPU frame time and quality on M1 and lavapipe at representative
   distances and instance counts. The current shared-batch renderer accepts
   a DAG explicitly; this is not yet automatic `ModelSpawn` integration.
4. Separately design animated support: preserve or reconstruct joint
   influences through simplification, ensure error bounds remain conservative
   across deformation, update culling bounds/cones safely, and test poses and
   animation against the existing skinned path. The current DAG builder does
   not consume skinning weights; using this static probe for animated vertices
   would be invalid.

## Следующий GPU-пробник (в работе)

`gpu_parity_mannequin_raw_dag_flat_and_walk` загружает тот же GLB через
`AssetServer`, одинаково центрирует и масштабирует оба примитива в единичную
сферу, строит для каждого отдельный DAG и явно подключает его к shared-batch.
Для трёх расстояний тест проверяет непустой кадр, совпадение изображений
`flat` и `walk`, статус `Drawn` и факт включения или отключения обхода.
`ORNIS_REQUIRE_GPU=1` запрещает пропуск при отсутствии адаптера. Запуск:

```sh
ORNIS_REQUIRE_GPU=1 cargo test -p ornis-render --lib \
  gpu_parity_mannequin_raw_dag_flat_and_walk -- --test-threads=1 --nocapture
```

Это исследовательский тест, а не подтверждение результата до прохождения CI.
Он отрисовывает примитивы по отдельности с нейтральным материалом: совместная
картинка и шов, исходные материалы, сравнение с обычным LOD и замеры времени
остаются отдельной работой. Преобразования узла и skinning не применяются.

## Совместный статический кадр (проверка в работе)

`gpu_parity_mannequin_joint_dag_seam` рисует оба нормализованных примитива
в один g-buffer и depth buffer: первый — обычным вызовом, второй — через
тестовый загружающий проход. У каждого своя копия renderer/culler и свой
DAG. Такой эксперимент **не** добавляет поддержку нескольких shared-batch
в production. Красный и синий — диагностические цвета, не материалы GLB.

Тест сравнивает `flat` и `walk`, проверяет реальные статусы обоих DAG,
строит эталонный кадр исходной геометрии и считает пиксели границы
материалов, в которых DAG оставил фон. Это ограниченная проверка видимых
пикселей, а не гарантия отсутствия субпиксельных щелей. Для визуального
осмотра можно сохранить исходные и DAG-кадры (каталог должен быть доступен
для записи):

```sh
ORNIS_REQUIRE_GPU=1 ORNIS_MANNEQUIN_CAPTURE_DIR=/tmp/mannequin-frames \
  cargo test -p ornis-render --lib gpu_parity_mannequin_joint_dag_seam \
  -- --test-threads=1 --nocapture
```

GPU job также сохраняет кадры в артефакт `mannequin-static-frames` на семь дней.

Сравнение с обычной LOD-цепочкой, производительность и анимация остаются
отдельными задачами. До прохождения GPU CI результат пробника не подтверждён.

## Сравнение исходника, DAG и обычного LOD (в работе)

`gpu_parity_mannequin_source_dag_and_lod_views` формирует одну статическую
сцену с теми же тестовыми материалами и общей глубиной в трёх вариантах:
исходные треугольники, два GPU DAG и две цепочки `generate_lod_chain` на
индиректном GPU-пути. Каждая цепочка использует те же нормализованные
вершины, что и соответствующий DAG. Уровень и число треугольников LOD
читаются из GPU indirect args; число треугольников DAG — из GPU meshlet
records после frustum/cone culling. Это не одно и то же, что число
треугольников DAG до culling.

Три направления, три расстояния и дополнительный фронтальный кадр узким
FOV дают изображения 320×180, включая реальное увеличение области тела.
`lod-comparison.csv` содержит число исходных foreground-пикселей и отличия
каждого варианта: пропавшие, добавленные, пропавшие внутри четырёх соседей,
пиксели видимой границы материалов и число ставших фоном пикселей этой
границы. Первый и последний пиксель каждой строки/колонки исключены.
Классификация опирается на диагностические красный/синий и пустой кадр;
она не измеряет субпиксельные дефекты. PNG и CSV сохраняются в CI-артефакт
`mannequin-static-frames`; строки CSV дублируются в notice GPU job.

Границы LOD `0.9, 0.45, 0.2` выбраны для исследования и **не** откалиброваны
по ошибке DAG в один пиксель. Числа треугольников или время этих режимов
нельзя выдавать за сравнение при одинаковом качестве. Это ещё не бенчмарк,
не применение node/skin transforms и не использование штатного skinned LOD.

## Перебор LOD по кадрам и GPU timestamps (исследование)

`gpu_parity_mannequin_per_view_lod_oracle_and_timestamps` перебирает все пары
уровней двух статических примитивов (4×3) для трёх направлений на дистанциях
4 и 8. Уровень **каждого** примитива принудительно задаётся через отдельную
GPU LOD-политику и сверяется по GPU indirect args. Для каждого кадра выбирается
пара с минимумом `|missing−missing_DAG| + |added−added_DAG| +
4·|interior_missing−interior_missing_DAG| + 2·|seam_missing−seam_missing_DAG|`;
при равенстве выбирается меньше треугольников. Все значения — целочисленные
пиксели относительно исходника. Это сравнение суммарных ошибок, а не их
расположения: равный score не доказывает равное качество или отсутствие шва.
Весовые коэффициенты исследовательские. Выбор сделан на том же кадре, где
он оценивается, и не является автоматической LOD-политикой или оценкой на
независимых ракурсах. Изображения на 320×180 не обнаружат субпиксельные щели.

После перебора измеряется g-buffer обоих примитивов и GPU culling/обход:
начало и конец окружены timestamped compute passes; staging и загрузка на CPU,
lighting, composite и GPU readback не входят. Для каждого режима — пять
прогревочных и 20 измеряемых кадров, медиана и p90, порядок режимов чередуется
по дистанции; query buffer читается только после всех кадров режима. Пропущенный
или некорректный timestamp оставляет пустое поле, **не** подменяется CPU-временем.
`lod-oracle-summary.csv` и `lod-oracle-candidates.csv`, информация об адаптере
и выбранные изображения сохраняются вместе с кадрами и публикуются CI.

Проверка демонстрирует поведение одной неподвижной пары в экспериментальном
двухпроходном тесте, а не полный production frame. CPU время, анимация, M1,
масштабирование по числу экземпляров и качество на независимых видах требуют
отдельных измерений. lavapipe на общем runner — программная растеризация;
это не предсказание времени на аппаратном GPU.

Когда доступен macOS runner, тот же oracle запускается в `frame-ab` на Apple
с `--release`; фактическое имя устройства и наличие timestamps выводятся в
notice и сохраняются в `mannequin-apple-results`. Имя `macos-latest` само по
себе не доказывает модель процессора или использование M1. Linux GPU shard
использует обычный test profile, поэтому межплатформенные абсолютные числа не
считаются контролируемым A/B: порядок и условия запуска различаются.
