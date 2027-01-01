# Taking part in Usta

[По-русски](#как-помочь-usta)

**Something is broken.** Press `Report a Problem…` in the menu of Usta, or open [a new issue](https://github.com/XXX1694/usta/issues/new/choose) and choose `Problem`. Issues are open to everybody: leave out keys and the names of private projects.

**You have an idea.** Choose `Idea`. Say what is hard today, then what you would like. Before you build something large, wait for a word there: Usta stays small on purpose, and [docs/VISION.md](docs/VISION.md) says what it is not.

**What becomes of an issue.** The open issues are the backlog of Usta, there is no other list. One that is taken gets a title `Б-<n>: …` and a label from a maintainer: `backlog:next` is decided, `backlog:debt` repairs what is there, `backlog:idea` waits for the owner. Leave titles and labels to them. The rules are in [docs/backlog/README.md](docs/backlog/README.md), in Russian.

**You want to change the code.** You need a Mac with Apple Silicon, Xcode and Rust 1.100 or newer.

1. Fork the repository and cut a branch from `beta`. `main` is behind.
2. Look at Usta: `cargo run -p ade-ui -- --demo`. It needs no account.
3. Find the place in [docs/CRATES.md](docs/CRATES.md) and read [CLAUDE.md](CLAUDE.md). It is written for agents and holds for people too. What surprises most: no comments in the code, no words for people outside `crates/ade-words`, files under 400 lines.
4. Write a test that fails without your change, and run the crate you touched: `cargo test -p ade-git`. Before the pull request run `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings`. `./scripts/check.sh` is the whole check and takes long, GitHub runs it too.
5. Leave `CHANGELOG.md`, `docs/PROGRESS.md` and `docs/DESIGN.md` alone. What belongs there goes into a [note of your branch](docs/notes/README.md).
6. Open one pull request into `beta` for one thing. Its form asks when it is done and how you know. Say what you could not try, that is not held against you.
7. Somebody who did not write the change reviews it and leaves a short verdict at the pull request: what was found, what is fixed and in which commit, what is open. A commit after it is reviewed again.

An agent may write the code. You answer for it, and commits carry no `Co-Authored-By` of an agent.

What you contribute is licensed as Usta is: [Apache 2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT).

# Как помочь Usta

**Что-то сломано.** Нажмите `Сообщить о проблеме…` в меню Usta или откройте [новую заявку](https://github.com/XXX1694/usta/issues/new/choose) и выберите `Проблема`. Заявки видны всем: не пишите ключи и названия закрытых проектов.

**Есть идея.** Выберите `Идея`. Скажите, что сейчас неудобно, потом как хотелось бы. Прежде чем делать что-то большое, дождитесь ответа: Usta намеренно остаётся небольшой, и [docs/VISION.md](docs/VISION.md) говорит, чем она не будет.

**Что будет с заявкой.** Открытые заявки и есть бэклог Usta, другого списка нет. Заявке, которую берут в работу, мейнтейнер даёт заголовок `Б-<n>: …` и метку: `backlog:next` значит решено делать, `backlog:debt` чинит то, что уже есть, `backlog:idea` ждёт решения владельца. Заголовки и метки оставьте им. Правила в [docs/backlog/README.md](docs/backlog/README.md).

**Хотите поправить код.** Нужны Mac с Apple Silicon, Xcode и Rust 1.100 или новее.

1. Сделайте форк и ветку от `beta`. `main` отстаёт.
2. Посмотрите на Usta: `cargo run -p ade-ui -- --demo`. Аккаунт не нужен.
3. Найдите место в [docs/CRATES.md](docs/CRATES.md) и прочтите [CLAUDE.md](CLAUDE.md). Он написан для агентов, но действует и для людей. Что удивляет чаще всего: в коде нет комментариев, слова для людей живут только в `crates/ade-words`, файлы короче 400 строк.
4. Напишите тест, который без вашей правки падает, и запустите тесты своего крейта: `cargo test -p ade-git`. Перед pull request запустите `cargo fmt --all` и `cargo clippy --workspace --all-targets -- -D warnings`. `./scripts/check.sh` это полная проверка, она долгая, и GitHub её тоже запускает.
5. Не правьте `CHANGELOG.md`, `docs/PROGRESS.md` и `docs/DESIGN.md`. То, что должно туда попасть, пишется в [заметку ветки](docs/notes/README.md).
6. Один pull request в `beta` на одно дело. Его форма спросит, когда оно готово и откуда вы это знаете. Напишите, чего проверить не смогли, это не упрёк.
7. Правку смотрит тот, кто её не писал, и оставляет у pull request короткий вердикт: что нашёл, что исправлено и в каком коммите, что открыто. Коммит после вердикта смотрят снова.

Код может написать агент. Отвечаете за него вы, и в коммитах нет `Co-Authored-By` агента.

Ваши правки попадают под те же условия, что и Usta: [Apache 2.0](LICENSE-APACHE) или [MIT](LICENSE-MIT).
