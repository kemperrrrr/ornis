# Ускорение локальной сборки (issue #659)

Замеры сняты 28 декабря 2026 на Linux-боксе (8 ядер, 15 ГиБ RAM, без swap),
toolchain 1.97.1, коммит `c780e659`. Линковщик по умолчанию у Rust 1.97 на
`x86_64-unknown-linux-gnu` — bundled `ld.lld`, не GNU ld. Пик RAM — сумма
RSS дерева процессов сборки. Отдельно 28 декабря 2026 на Маке Юры
(Apple M1, 16 ГБ) проверен только mold 3.1.0 для macOS ARM64, см. ниже.

## Параллелизм

В `.cargo/config.toml` локальный дефолт поднят с `jobs = 2` до `jobs = 4`.
Старое значение было защитой от OOM на CI; CI уже задаёт `CARGO_BUILD_JOBS=4`.

Чистый `cargo build -p ornis-render`:

| jobs | wall-clock | пик RAM дерева |
| --- | ---: | ---: |
| 2 | 300.3 с | 1518 МиБ |
| 3 | 202.3 с | 2063 МиБ |
| 4 | 151.1 с | 2230 МиБ |

Если на машине с 16 ГБ одновременно собирают несколько агентов, верните
ограничение переменной окружения: `CARGO_BUILD_JOBS=2`.

## mold

`mold` не прописан в репозиторном конфиге: его может не быть на машине
разработчика, а macOS/Windows-порты 3.1.0 пока beta.

Linux, `mold 3.1.0`, `CARGO_BUILD_JOBS=2`, `cargo test -p ornis-render --no-run`:

| | ld.lld | mold 3.1.0 |
| --- | ---: | ---: |
| чистая сборка | 432.8 с, 2688 МиБ | 425.5 с, 2518 МиБ |
| инкремент после touch `crates/render/src/lib.rs` | 28.3 с, 2290 МиБ | 23.4 с, 1921 МиБ |

Тестовый бинарь, слинкованный mold, запускается (`--list`: 686 тестов).
Выигрыш заметен на инкрементальной перелинковке многих тестовых целей
`ornis-render` (59 integration tests + 7 examples + lib test).

Опционально, только если `mold` установлен и `ld.mold` есть в `PATH`:

```bash
# Linux
RUSTFLAGS="-C link-arg=-fuse-ld=mold" cargo test -p ornis-render --no-run
```

### macOS ARM64 (mold 3.1.0, beta)

Релиз [mold 3.1.0](https://github.com/rui314/mold/releases/tag/v3.1.0)
добавляет beta-линковщик для macOS ARM64 и x86-64. Для clang:
`-fuse-ld=mold`, рядом нужен симлинк `ld64.mold`. Авторы пишут, что на
Chromium mold примерно в 1.7 раза быстрее Apple `ld`. Это первый релиз
порта, статус beta.

Проверка на macOS ARM64 (запускалась 28 декабря 2026):

Готовый бинарь релиза — архив
[`mold-3.1.0-arm64-macos.tar.gz`](https://github.com/rui314/mold/releases/download/v3.1.0/mold-3.1.0-arm64-macos.tar.gz)
(имя с `arm64`, не `aarch64`). В нём `bin/mold` (Mach-O arm64) и уже
готовые симлинки `ld64.mold -> mold` и `ld.mold -> mold`.
`mold --version` печатает `mold 3.1.0 (8293c8b8f50c0fddb35cfb02ec1af445732841c0; compatible with GNU ld)`.

Условия: MacBook на Apple M1 (8 ядер, 16 ГБ), macOS 27.3 (26C62),
Apple clang 21.0.0, линковщик по умолчанию Apple `ld` (`PROJECT:ld-27200`),
`rustc 1.97.1` из `rust-toolchain.toml`, коммит `c780e659`, отдельный
клон в `/tmp` (основной checkout не использовался). Во всех прогонах
`CARGO_BUILD_JOBS=4` и `RUSTC_WRAPPER=`: в `~/.cargo/config.toml` на
Маке задан `rustc-wrapper = sccache`, пустое значение его отключает.
У каждого линковщика свой `CARGO_TARGET_DIR`. Время и память —
`/usr/bin/time -l`; maximum resident set size на macOS указан в байтах,
это RSS самого большого процесса дерева, а не сумма RSS, как в
Linux-замерах выше.

Рабочая форма флага: `RUSTFLAGS="-C link-arg=-fuse-ld=mold"`, при этом
каталог `bin` из архива должен быть в `PATH`: clang ищет там
`ld64.mold`. Без него линковка падает с
`clang: error: invalid linker name in argument '-fuse-ld=mold'`.
Вызывать нужно именно через имя `ld64.mold`: если тот же бинарник
запущен как `mold`, он отвечает
`mold: fatal: unknown command line option: -dynamic; ... mold does not support macOS`.

Что линковал именно mold, проверено двумя способами. На время прогона
`ld64.mold` был подменён скриптом, который записывает каждый вызов и
запускает `mold` с `argv[0]=ld64.mold`: за чистую сборку и два
инкремента записано 257 вызовов, среди них тестовые бинарники и examples
`ornis-render`, proc-macro dylib и build-скрипты. Отдельная
перелинковка `--lib` с `-C link-arg=-Wl,-v` напечатала
`mold-macho 3.1.0 (8293c8b8...)`, а в прогоне A — `PROGRAM:ld PROJECT:ld-27200`.
Слинкованные mold бинарники отличаются по размеру: 61 исполняемый файл
в `debug/deps` занимают 974 МБ против 988 МБ у Apple `ld`.

`cargo test -p ornis-render --no-run`:

| | Apple ld | mold 3.1.0 |
| --- | ---: | ---: |
| чистая сборка | 284.54 с, 920 МиБ | 371.78 с, 1034 МиБ |
| инкремент 1 после touch `crates/render/src/lib.rs` | 25.48 с, 666 МиБ | 16.81 с, 690 МиБ |
| инкремент 2 после touch `crates/render/src/lib.rs` | 27.72 с, 605 МиБ | 17.29 с, 684 МиБ |

Все шесть прогонов завершились с кодом 0, в инкрементах
перекомпилировался только `ornis-render`. Чистая сборка с mold на M1
медленнее на 87 с (+31%), пиковый RSS выше на 114 МиБ. Инкрементальная
перелинковка быстрее: в среднем 17.1 с против 26.6 с (−36%), пиковый RSS
при этом немного выше.

Предупреждения mold, сборку они не ломают: 103 строки
`mold: object file (...libopenh264_sys2...rlib...) was built for newer 'macOS' version (27.3) than being linked (11.0)`
на чистой сборке и `mold: ignoring duplicate libraries: 'System'`.

Запуск бинарника, слинкованного mold: `cargo test -p ornis-render --lib -- --list`
завершился с кодом 0 и напечатал `686 tests, 0 benchmarks`.
`cargo test -p ornis-render --lib` прошёл: 684 passed, 0 failed, 2 ignored
(у Apple `ld` тот же результат).

Итог для macOS: mold 3.1.0 beta работает и ускоряет инкрементальную
перелинковку, но замедляет чистую сборку, поэтому остаётся opt-in.

```bash
# macOS ARM64, каталог bin из архива mold в PATH
export PATH="/path/to/mold-3.1.0-arm64-macos/bin:$PATH"
RUSTFLAGS="-C link-arg=-fuse-ld=mold" cargo test -p ornis-render --no-run
```

### Windows CI (`mold-link.exe`, beta)

На Windows mold 3.1.0 ставится как `mold-link.exe` (замена `link.exe`) и
`mold-lib.exe`. Для Cargo в документации mold:

```powershell
cargo rustc -- -C linker=mold-link.exe
```

x86-64 заявлен как рабочий beta; 32-bit x86 и ARM64 — experimental.
Заявленное ускорение: в 4–5 раз быстрее `lld-link` на Chromium и примерно
в 4.5 раза быстрее `link.exe` на Godot.

Шард `windows` в `.github/workflows/quality.yml` сначала делает
`cargo check --workspace --all-targets` (без линковки), затем
`cargo test --lib --tests` для платформенно-нейтральных крейтов. mold
может ускорить только второй шаг. Включать его в CI не стоит, пока beta
не проверена на этом шарде: отдельный прогон, сравнение времени и
стабильности тестов. В этот PR Windows-линковщик не включался.

## sccache

Локальный `sccache 0.23.0`, диск `/tmp/sccache-659`, `CARGO_INCREMENTAL=0`,
`CARGO_BUILD_JOBS=2`, чистый `cargo build`:

| | wall-clock | пик RAM дерева | попадания |
| --- | ---: | ---: | --- |
| холодный кэш, новый target | 221.0 с | 883 МиБ | 0% |
| тёплый кэш, другой пустой target (как второй worktree) | 132.5 с | 935 МиБ | 71.9% (253/352 исполненных запросов) |

Кэш вырос до 504 МиБ. Некэшируемые вызовы: бинарники (45) и proc-macro (17).
`sccache` полезен, когда несколько worktree собирают одни и те же
зависимости. Он требует `CARGO_INCREMENTAL=0`, поэтому обычную
инкрементальную пересборку одного дерева им лучше не подменять.

```bash
export RUSTC_WRAPPER=sccache
export SCCACHE_DIR="$HOME/.cache/sccache"
export CARGO_INCREMENTAL=0
sccache --show-stats
```

Не задавайте `RUSTC_WRAPPER` глобально в конфиге репозитория: без
установленного `sccache` сборка сломается.

## Cranelift (nightly, эксперимент)

`rustc 1.103.0-nightly (69d1f356e 2026-12-27)`, компонент
`rustc-codegen-cranelift-preview`, `CARGO_BUILD_JOBS=2`,
`cargo +nightly build -p ornis-core -p ornis-physics -p ornis-render`
(без `wasm32` и без `llvm2gpu`):

| | LLVM | cranelift |
| --- | ---: | ---: |
| чистая dev-сборка | 322.3 с, 1393 МиБ | 130.8 с, 1200 МиБ |
| инкремент после touch `crates/render/src/lib.rs` | 1.60 с, 518 МиБ | 1.38 с, 497 МиБ |
| `cargo +nightly test -p ornis-core --lib` | 107.3 с, 824 МиБ, 246 passed | 34.0 с, 828 МиБ, abort |

Тесты, собранные cranelift, упали: `smart_store::tests::cold_lane_write_guard_updates`
завершился `fatal runtime error: failed to initiate panic, error 5`, процесс
получил SIGABRT. Поэтому cranelift не включается ни в конфиг, ни в CI.
Для локальной проверки скорости компиляции:

```bash
RUSTFLAGS="-Zcodegen-backend=cranelift" cargo +nightly build -p ornis-core -p ornis-physics -p ornis-render
```
