# AGENTS.md — правила для контрибьюторов и агентов

## Документация кода

- **Новый публичный API — только с `///`.** Почти во всех крейтах включён
  `#![warn(missing_docs)]`; не добавляйте предупреждений. Сейчас lint не
  включён в `xtask` и в `gpu-adapt`, `gpu-blur`, `gpu-gtao`, `gpu-histogram`,
  `gpu-shader-macros`, `gpu-ssao` — `///` на публичном API пишите и там.
- Новый файл начинайте с `//!` — что это и зачем, одним абзацем.
- Стиль: краткое поведенческое описание (что делает, инварианты,
  ограничения), а не пересказ сигнатуры. `# Safety` для unsafe,
  `# Errors` для fallible API.
- Язык — как у соседнего кода в том же файле.

## Качество

- Единая точка входа — `cargo xtask quality` (локально и в CI одно и то же).
- Перед коммитом минимум: `cargo test --workspace` и
  `cargo clippy --all-targets -- -D warnings`.
- Перед пушем — предпролёт по осям CI (иначе «локально зелёное, в CI
  красное»): точечные проверки крейта НЕ эквивалентны гейту, гейт шире
  сразу по трём осям — стадии × фичи × платформа. Обязательно:
  `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets
  -- -D warnings`, тесты тронутых крейтов с теми же фичами, что
  CI-шарды (`--features gpu` для физики — шейдерные гейты живут только
  там), `cargo xtask quality --only rustqual` и
  `cargo outdated --workspace --exit-code 1` (hard gate: зависимости
  обязаны быть latest — иначе `cargo update`). Цена ~5–15 минут против
  нескольких итераций «пуш → красный → чини». Тяжёлые крейты
  (wasm/physics) проверять через CI, но компилируемость их таргетов
  (`--all-targets`, wasm32) обязательна до пуша.

## rustqual

- Инструмент — форк в `third_party/rustqual/` (описание правил —
  `third_party/rustqual/book/`), пороги и категории для ornis —
  `rustqual.toml`, ratchet-база — `baseline.json`.
- Перед пушем: `cargo xtask quality --only rustqual`. Если бинаря
  ещё нет: `cargo build --manifest-path third_party/rustqual/Cargo.toml`.
- `baseline.json` не ослаблять: новые находки чинить в коде, а не
  повышением baseline.

## Границы изменений

- Минимальный дифф: не трогайте файлы вне задачи; параллельные агенты
  могут работать в соседних крейтах.
- Мёртвый/«ещё не применённый» код не удалять без решения владельца —
  помечать в отчёте.
- При расхождении документации с кодом верить коду и чинить документацию.

## Шейдеры

- **Не писать WGSL вручную.** Исходник шейдера — Rust в крейтах
  `crates/gpu-*` (типизированный SDK `ornis-gpu-shader`), перевод в
  WGSL/SPIR-V делает наш крейт `ornis-llvm2gpu` (`crates/llvm2gpu`)
  командой `cargo xtask build-shaders` (stable rustc → LLVM IR → naga
  → WGSL). Пример пересборки артефакта: `cargo xtask build-shaders
  --package <крейт> --entry <vs_main|fs_main|cs_main|…> --artifact
  <путь/к/*_generated.wgsl>`. Актуальность checked-in файлов
  проверяет `cargo xtask build-shaders --check` (стадия
  `build-shaders` в `cargo xtask quality --ci`); при совпадении пишет
  «is current».
- Если `ornis-llvm2gpu` чего-то не умеет (неподдерживаемая инструкция,
  интринсик, конструкция) — не обходить это рукописным WGSL, а
  расширять функционал `crates/llvm2gpu` (с тестами).
- Сгенерированный WGSL (`*_generated.wgsl` и прочие выходные
  артефакты `xtask build-shaders`) руками не редактировать. Изменения
  только в Rust-исходнике шейдера или в `ornis-llvm2gpu`, после чего
  артефакты перегенерируются. Новые рукописные production-шейдеры не
  добавлять; правки ещё не переведённого legacy WGSL по возможности
  идут через перенос на llvm2gpu, а не правкой выходного кода.

## Git

- **Одна задача — одна ветка** от свежего `origin/master`, с префиксом трека:
  `render/`, `physics/`, `editor/`, `anim/`, `assets/`, `gameplay/`, `core/`,
  `infra/` (`cursor/` допустим для cloud-агентов). В `master` не коммитьте
  и не пушьте.
- Сдача — только pull request в `master`, открытый как draft. Владелец
  (`kemperrrrr`) мержит после зелёного CI и явного одобрения, только
  squash-merge. Без OK владельца не мержите.
- Перед открытием или обновлением PR сделайте rebase на текущий
  `origin/master` и разрешите конфликты. Не вливайте `master` в ветку.
- Общие файлы (корневой `Cargo.toml`, `Cargo.lock`, `.cargo/`,
  `rust-toolchain.toml`, rustqual `baseline.json`, CI-workflow, `xtask`)
  меняйте только маленьким отдельным PR или как минимально необходимую
  часть задачи и явно укажите их в описании PR — иначе треки конфликтуют.
- PR держите маленьким и про одно. Несвязанные правки не собирайте вместе.
  Локальный pre-push hook (`cargo xtask install-hooks`) не обходите
  `--no-verify`, пока владелец явно не разрешит.
- В общем checkout не оставляйте незакоммиченную работу. На задачу —
  отдельная ветка или `git worktree`, чтобы параллельные агенты не задевали
  чужое рабочее дерево и lock на `target/`.

## Задачи и отчётность

- **Задача = GitHub issue** в `kemperrrrr/ornis`. Требования,
  замечания ревью и решения владельца живут в issue и его комментариях; перед
  работой прочитайте их: `gh issue view N --comments`. При расхождении
  с карточкой в Paperclip прав issue.
- Итог работы (что сделано, номер PR, коммит с зелёным CI), прогресс,
  блокеры и ответы на ревью пишите комментарием в issue.
- В описании PR — строка `Closes #N`.
- Карточка в Paperclip — лишь указатель («работай над #N»); туда пишите
  только короткую ссылку на комментарий в issue или PR.

## Проектирование на уровне типов

- Инварианты — в типах, а не в комментариях: newtype-обёртки
  (`BodyHandle`, `EntityId`, `Meters`, `Seconds`, `LinearRgb`,
  `UnitVec3`, `PositiveF32`, `Clamped01`), `enum` вместо `bool`/`u32`-флагов
  (`BodyRole`, `ExecMode`, `CompositeMode`), `Result` с `thiserror`
  вместо `String`/`Option`/`bool` для ошибок.
- GPU-контракт — подмена типа в derive: Rust хранит `MaterialIdx`/`TextureHandle`,
  `#[derive(WgslStruct)]`/`WgslInterface` транслируют их в стандартные `u32`
  (прецедент — `GpuBool` → `u32`); `repr(transparent)` + `Pod` дают нулевую
  стоимость на CPU, layout проверяется `offset_of!`/`size_of` + naga.
- Фазы — typestate (`World<Building/Running>`, `Engine<Building/Running>`,
  `GameWorld<Authoritative/Replica>`); `schedule_mut` — только построение,
  транспорт (`/api/*`, WASM) остаётся `u64`/`String`-совместимым.

## Документы

- `README.md` — текущее состояние (верифицировано по коду).
- `PLAN.md` — план реализации. `IDEAS.md` — архитектурные идеи.
- `PROJECT_REVIEW.md` — текущие ограничения и активный план работ.
- Меняете поведение/статусы — синхронизируйте README в том же коммите.
