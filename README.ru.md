<p align="center"><a href="README.md">English</a> · Русский · <a href="README.kk.md">Қазақша</a></p>

<p align="center">
  <img src="assets/icon/usta-alive.svg" width="160" alt="Знак Usta: голова орла печатается строка за строкой, потом загорается глаз">
</p>

<h1 align="center">Usta</h1>

<p align="center"><b>Вы ставите задачи. Агенты делают. Usta зовёт, когда нужны вы.</b></p>

<p align="center">
  <a href="https://github.com/XXX1694/usta/releases/latest"><img src="https://img.shields.io/github/v/release/XXX1694/usta?style=flat-square&color=2fd3c1&label=download" alt="Скачать последнюю версию"></a>
  <img src="https://img.shields.io/badge/macOS-Apple%20Silicon-18181b?style=flat-square&logo=apple" alt="macOS, Apple Silicon">
  <a href="#license"><img src="https://img.shields.io/badge/license-MIT%20or%20Apache--2.0-18181b?style=flat-square" alt="MIT, Apache-2.0"></a>
</p>

<p align="center">Приложение для Mac вокруг вашего Claude Code. <a href="https://github.com/XXX1694/usta/releases/latest/download/Usta.dmg">Скачайте</a>, откройте и нажмите <i>Открыть демо</i>: одна минута, без аккаунта.</p>

![Главная: вопрос, который ждёт, потом кто работает, потом что готово](docs/screens/home.png)

**Они зовут вас.** Первый вопрос стоит на Главной крупно. Ответьте клавишей, и поднимется следующий.

![Команда за работой: кто кого позвал, кто работает, кто ждёт, кто закончил](docs/screens/team.png)

**Команда за работой.** Агент берёт помощников, и видно, кто что делает и кто кого ждёт.

![Сессия за работой и живой телефон рядом](docs/screens/session.png)

**Проверено на телефоне и закоммичено.** Агент проходит ваше приложение на симуляторе, вы читаете правки и нажимаете «Закоммитить».

## Что вы получаете

- **Главная.** Кому нужны вы, кто работает и что готово, по всем проектам и простыми словами.
- **Чат, который можно читать.** Что агент сделал, это одна тихая строка, что он спрашивает, это карточка с ответом на месте. Агент здесь ваш настоящий Claude Code, и сама Usta в него ничего не печатает.
- **Правки.** Дифф сессии, замечание к любой строке, коммит, push и pull request. Агенты, которые работают рядом, получают каждый свой worktree.
- **Превью.** Симуляторы iPhone, эмуляторы Android и веб-страницы живьём в окне. Коснитесь экрана, и агент подождёт.
- **Проверки.** Ваши команды после каждого хода, только те, что вы одобрили.
- **Неполадки простыми словами.** Нет сети, кончился лимит, слетел вход: что случилось и следующий шаг на кнопке.

*Usta* по-казахски мастер. Код открыт, проект молодой и быстро меняется. Все клавиши в [docs/KEYS.md](docs/KEYS.md), их можно поменять.

## Скачать

[**Usta.dmg**](https://github.com/XXX1694/usta/releases/latest/download/Usta.dmg), для macOS 13 и новее на Apple Silicon.

1. Откройте файл и перетащите Usta в «Программы».
2. Откройте Usta. Если Claude Code не стоит или вы в него не вошли, Usta настроит его вместе с вами.

Все версии в [Releases](https://github.com/XXX1694/usta/releases), что изменилось, в [списке изменений](CHANGELOG.md).

**Чтобы удалить**, откройте Настройки → Проекты, нажмите «Убрать», потом перетащите приложение в Корзину. История останется в `~/Library/Application Support/Usta`, журнал в `~/Library/Logs/Usta`, worktree агентов в `~/.ade/worktrees`, пока вы их не удалите. В worktree может лежать работа, которую никто не влил.

## Что нужно

- Mac на Apple Silicon, macOS 13 или новее.
- [Claude Code](https://claude.com/claude-code) с вашим аккаунтом. Демо идёт без него.
- Для частей, которые могут и не понадобиться: Google Chrome для веб-страниц, Xcode для симуляторов iPhone, Android SDK для эмуляторов. Usta скажет, чего не хватает.

## Что уходит с вашего Mac

У Usta нет ни сервера, ни аккаунта, и она ничего не считает.

- Раз в день она спрашивает GitHub, не вышла ли новая версия. Это выключается в Настройках.
- Она открывает пустое соединение с `api.anthropic.com`, чтобы узнать, есть ли связь с Claude, и ничего по нему не передаёт.
- Claude Code общается с Anthropic, как и всегда.
- Отчёт о проблеме это текст, который вы видите, копируете и публикуете сами.

Сессии хранятся в файле на этом Mac. Когда вы добавляете проект, в его `.claude/settings.local.json` появляются строки, через которые Claude Code рассказывает Usta на этом же Mac, что он делает.

## Чего пока нет

- Codex работает во вкладке терминала, чата для него здесь нет.
- Живые телефоны проверены на одном симуляторе iPhone (iOS 26.4) и одном эмуляторе Android (API 35). Настоящие телефоны в Превью не работают.
- Живая картинка симулятора держится на закрытых частях Xcode, и новый Xcode может её сломать. Тогда Usta скажет об этом и покажет картинку помедленнее.

## Сборка

Нужны Rust 1.100 или новее и Xcode.

```sh
cargo run -p ade-ui
cargo run -p ade-ui -- --demo
cargo run -p ade-ui -- --data /tmp/try.db ~/code/app
./scripts/bundle-macos.sh
```

Части программы описаны в [docs/CRATES.md](docs/CRATES.md), правила правок в [CLAUDE.md](CLAUDE.md), замысел в [docs/VISION.md](docs/VISION.md).

<h2 id="license">Лицензия</h2>

[Apache 2.0](LICENSE-APACHE) или [MIT](LICENSE-MIT), на ваш выбор. Ваши правки попадают под те же условия. Шрифты JetBrains Mono и Manrope под SIL Open Font License 1.1. Логотипы других продуктов принадлежат их владельцам ([подробнее](crates/ade-ui/assets/brands/NOTICE.md)).
