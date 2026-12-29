# Казахский: что прочитать носителю (Б-12)

Здесь 331 фраз, которые появились или изменились после вычитки: всё, чего не было в 0.8.0 или что с тех пор звучит иначе. Из них 77 изменены, остальные новые. Казахский текст писали агенты, носитель его не читал.

Как собрано: файлы `crates/ade-words/words/kk/*.toml` сравнены с тегом `v0.8.0-beta.35`, версия в заголовке раздела — первый выпуск, где фраза стоит в нынешнем виде. Английский и русский взяты из `crates/ade-words/words/<область>.toml` как есть. «Где» — файл кода, который эту фразу говорит; прочерк значит, что фраза говорится не напрямую, а через общий список. Смысл фраз здесь никто не толковал: что непонятно без экрана, смотреть в окне: язык переключается в «Настройки» → «Вид» → «Язык».

Граница взята из бэклога: он говорит, что вычитка была до 0.9.0. Если 0.8.0 носитель тоже не читал, непрочитанного больше: между `v0.7.0-beta.34` и `v0.8.0-beta.35` появилось или изменилось ещё 899 фраз, их здесь нет.

Читателю: в фигурных скобках стоят подстановки (`{name}`, `{n}`), их не переводить и не менять. `⏎` — перевод строки. Запись вида `{ one = "…", other = "…" }` — формы числа. Правку пишите рядом с ключом, например `settings.glass: …`.

| Раздел | Фраз |
| - | - |
| 0.9.0 | 118 |
| 0.10.0 | 81 |
| 0.11.0 | 68 |
| 0.12.0 | 44 |
| после 0.12.0 | 20 |

## 0.9.0

| Ключ | English | Русский | Қазақша | Было в 0.8.0 | Где |
| - | - | - | - | - | - |
| `bar.limit_of_claude` | Claude limit: {used} | Лимит Claude: {used} | Claude лимиті: {used} |  | `ade-ui/src/bar/told/machine.rs` |
| `bar.limit_share_of_claude` | Claude limit {percent}% | Лимит Claude {percent}% | Claude лимиті {percent}% |  | `ade-ui/src/bar/told/machine.rs` |
| `broke.back_here` | Go back to before it broke | Вернуть, как было до поломки | Бұзылғанға дейінгіні қайтару | Осында қайту | `ade-ui/src/session/broke/mod.rs` |
| `broke.broke_from` | broke | сломалось | бұзылған |  | `ade-ui/src/session/broke/track.rs` |
| `broke.meets_a_base` | Old code will run on your database: {names} | Старый код будет работать с вашей базой: {names} | Ескі код дерекқорыңызбен жұмыс істейді: {names} | Кодтың бұрынғы нұсқалары дерекқорыңызбен жұмыс істейді: {names} | `ade-ui/src/session/broke/told.rs` |
| `broke.passed_until` | passed | проходило | өткен |  | `ade-ui/src/session/broke/track.rs` |
| `cockpit.team` | Team | Команда | Агенттер | Топ | `ade-ui/src/cockpit/navigation.rs` |
| `cockpit.team_in_short` | Team | Команда | Топ |  | `ade-ui/src/panel/mod.rs` |
| `code.not_here` | Not in this project | Не в этом проекте | Бұл жобада емес | Мұнда емес | `ade-ui/src/editor/reasons/act.rs` |
| `code.start_server` | Turn on | Включить | Қосу | Іске қосу | `ade-ui/src/editor/reasons/act.rs` |
| `collide.changes_the_same_lines` | “{title}” changes the same lines. | Те же строки меняет «{title}». | Сол жолдарды «{title}» өзгертуде. | «{title}» {file} файлында сол жолдарды өзгертуде. | `ade-ui/src/fault/worktree.rs` |
| `collide.letter_and_more` | { one = "{named} and {n} more", other = "{named} and {n} more" } | { one = "{named} и ещё {n}", few = "{named} и ещё {n}", many = "{named} и ещё {n}" } | {named} және тағы {n} |  | `ade-ui/src/cockpit/collisions/letter.rs` |
| `collide.letter_both_changed` | You both changed: {files}. | Вы обе правили: {files}. | Екеуің де өзгерткен файлдар: {files}. |  | `ade-ui/src/cockpit/collisions/letter.rs` |
| `collide.letter_of_one_folder` | Session “{title}” works in this same folder. Read a file again before you change it, do not undo or overwrite changes that are not yours, and commit only your own files. | Сессия «{title}» работает в этой же папке. Перечитывай файл перед правкой, не отменяй и не перезаписывай чужие изменения, коммить только свои файлы. | «{title}» сессиясы осы қалтада жұмыс істеп жатыр. Файлды өзгертер алдында қайта оқы, бөтен өзгерістерді болдырма да, өшірме де, тек өз файлдарыңа коммит жаса. |  | `ade-ui/src/cockpit/collisions/letter.rs` |
| `collide.letter_of_two_copies` | Session {who} changes the same lines: {files}. Keep your change there small or put it in another place, and tell me what both sides have to agree on. Do not touch the other worktree. | Сессия {who} меняет те же строки: {files}. Держи свою правку там небольшой или вынеси её в другое место и скажи мне, о чём обеим сторонам надо договориться. Чужую рабочую копию не трогай. | {who} сессиясы дәл сол жолдарды өзгертіп жатыр: {files}. Ондағы өзгерісіңді шағын ет не басқа жерге көшір, екі жақ неге келісуі керегін маған айт. Бөтен жұмыс көшірмесіне тиіспе. |  | `ade-ui/src/cockpit/collisions/letter.rs` |
| `collide.letter_who` | “{title}” | «{title}» | «{title}» |  | `ade-ui/src/cockpit/collisions/letter.rs` |
| `collide.letter_who_on_a_branch` | “{title}”, branch `{branch}`, | «{title}», ветка `{branch}`, | `{branch}` тармағындағы «{title}» |  | `ade-ui/src/cockpit/collisions/letter.rs` |
| `collide.other_places` | other lines | разные строки | жолдары басқа | Жерлері басқа | `ade-ui/src/home/collide.rs` |
| `collide.places_will_collide` | { one = "{n} place will collide", other = "{n} places will collide" } | { one = "{n} место столкнётся", few = "{n} места столкнутся", many = "{n} мест столкнутся" } | {n} жерде қақтығысады |  | `ade-ui/src/home/collide.rs` |
| `collide.will_collide` | Will collide in {file} | Столкнётся в {file} | {file} файлында қақтығысады | Басқа сессиямен қақтығысады | `ade-ui/src/fault/worktree.rs` |
| `commands.in_the_text` | In the text of the project | В тексте проекта | Жоба мәтінінде |  | `ade-ui/src/command_palette/finder.rs` |
| `commands.team` | Team | Команда | Агенттер | Топ | `ade-ui/src/shortcuts/command.rs` |
| `common.escape_key` | Esc | Esc | Esc |  | `ade-ui/src/glass/pointing/line.rs` |
| `demo.minute_asks_the_passcode` | Ask for the passcode instead | Спросить код-пароль телефона | Телефонның құлып кодын сұрау |  | `ade-core/src/demo/scene/tongue.rs` |
| `demo.minute_both_are_in` | Both are in. Now I look at it on the phone. | Оба готовы. Теперь посмотрю на телефоне. | Екеуі де дайын. Енді телефонда қараймын. |  | `ade-core/src/demo/scene/tongue.rs` |
| `demo.minute_both_ways_work` | Both ways in work on the phone. | На телефоне работают оба способа входа. | Телефонда кірудің екі жолы да істейді. |  | `ade-core/src/demo/scene/tongue.rs` |
| `demo.minute_button_stands` | The button stands under Sign in. | Кнопка стоит под Sign in. | Батырма Sign in астында тұр. |  | `ade-core/src/demo/scene/tongue.rs` |
| `demo.minute_converts` | Convert the amounts | Пересчитать суммы | Сомаларды айналдыру |  | `ade-core/src/demo/scene/tongue.rs` |
| `demo.minute_cover_with_a_test` | Cover it with a test | Покрыть тестом | Тестпен тексеру |  | `ade-core/src/demo/scene/tongue.rs` |
| `demo.minute_does_it_that_way` | Clear, I do it that way and cover it with tests. | Понятно, сделаю так и покрою тестами. | Түсінікті, солай істеп, тестпен қамтимын. |  | `ade-core/src/demo/scene/tongue.rs` |
| `demo.minute_face_id_is_in` | Face ID is in, beside the password. All 14 tests pass, and both ways were tried on the phone. | Face ID стоит рядом с паролем. Все 14 тестов прошли, оба способа проверены на телефоне. | Face ID құпиясөздің қасында тұр. 14 тесттің бәрі өтті, екі жол да телефонда тексерілді. |  | `ade-core/src/demo/scene/tongue.rs` |
| `demo.minute_face_id_on_the_screen` | Face ID on the sign-in screen | Face ID на экране входа | Кіру экранындағы Face ID |  | `ade-core/src/demo/scene/tongue.rs` |
| `demo.minute_four_steps` | It is four steps. Two helpers take the first two side by side. | Здесь четыре шага. Первые два сделают два помощника одновременно. | Мұнда төрт қадам бар. Алғашқы екеуін екі көмекші қатар істейді. |  | `ade-core/src/demo/scene/tongue.rs` |
| `demo.minute_has_a_port` | Face ID has a port of its own. | У Face ID теперь свой порт. | Енді Face ID үшін бөлек порт бар. |  | `ade-core/src/demo/scene/tongue.rs` |
| `demo.minute_hides_the_button` | Hide the button | Скрыть кнопку | Батырманы жасыру |  | `ade-core/src/demo/scene/tongue.rs` |
| `demo.minute_hired_for_a_look` | Review the change | Проверить правку | Өзгерісті қарап шығу |  | `ade-core/src/demo/scene/tongue.rs` |
| `demo.minute_hired_for_the_button` | Add the button to the sign-in screen | Добавить кнопку на экран входа | Кіру экранына батырма қосу |  | `ade-core/src/demo/scene/tongue.rs` |
| `demo.minute_hired_for_the_phone` | Walk through sign-in on the phone | Пройти вход на телефоне | Телефонда кіруді өтіп шығу |  | `ade-core/src/demo/scene/tongue.rs` |
| `demo.minute_hired_for_the_port` | Put Face ID behind a small port | Вынести Face ID в небольшой порт | Face ID үшін шағын порт жасау |  | `ade-core/src/demo/scene/tongue.rs` |
| `demo.minute_is_approved` | Approved. The password still works and no test needs a phone. | Принято. Пароль работает как раньше, тестам телефон не нужен. | Қабылданды. Құпиясөз бұрынғыдай, тестке телефон керек емес. |  | `ade-core/src/demo/scene/tongue.rs` |
| `demo.minute_no_face_id` | What should happen on a phone with no Face ID? | Что делать на телефоне без Face ID? | Face ID жоқ телефонда не істеу керек? |  | `ade-core/src/demo/scene/tongue.rs` |
| `demo.minute_no_payments_yet` | Empty state for the payments list | Пустой список платежей | Төлемдер тізімі бос кезде |  | `ade-core/src/demo/scene/tongue.rs` |
| `demo.minute_no_second_transfer` | Idempotency keys for POST /transfers | Повтор не создаёт второй перевод | Қайталау екінші аударым жасамайды |  | `ade-core/src/demo/scene/tongue.rs` |
| `demo.minute_nobody_sees_it` | Nobody sees what does not work | Никто не увидит того, что не работает | Жұмыс істемейтінді ешкім көрмейді |  | `ade-core/src/demo/scene/tongue.rs` |
| `demo.minute_one_tap_leads` | One tap leads to the settings of the phone | Одно касание ведёт в настройки телефона | Бір түрту телефон баптауларына апарады |  | `ade-core/src/demo/scene/tongue.rs` |
| `demo.minute_reads_first` | I'll read the sign-in screen first. The password stays as it is, Face ID comes beside it. | Сначала прочитаю экран входа. Пароль останется как есть, Face ID встанет рядом. | Алдымен кіру экранын оқимын. Құпиясөз сол күйінде қалады, Face ID қасына қосылады. |  | `ade-core/src/demo/scene/tongue.rs` |
| `demo.minute_remembers_the_currency` | Currency picker remembers the last choice | Выбор валюты запоминается | Валюта таңдауы есте қалады |  | `ade-core/src/demo/scene/tongue.rs` |
| `demo.minute_replays` | Replay the stored response | Вернуть сохранённый ответ | Сақталған жауапты қайтару |  | `ade-core/src/demo/scene/tongue.rs` |
| `demo.minute_shows_and_explains` | Show it and explain how to turn Face ID on | Показать и объяснить, как включить Face ID | Көрсетіп, қалай қосылатынын түсіндіру |  | `ade-core/src/demo/scene/tongue.rs` |
| `demo.minute_step_button` | Add the button | Добавить кнопку | Батырма қосу |  | `ade-core/src/demo/scene/tongue.rs` |
| `demo.minute_step_phone` | Check it on a phone | Проверить на телефоне | Телефонда тексеру |  | `ade-core/src/demo/scene/tongue.rs` |
| `demo.minute_step_port` | Put Face ID behind a port | Вынести Face ID в отдельный порт | Face ID үшін бөлек порт жасау |  | `ade-core/src/demo/scene/tongue.rs` |
| `demo.minute_step_tests` | Cover it with tests | Покрыть тестами | Тестпен қамту |  | `ade-core/src/demo/scene/tongue.rs` |
| `demo.minute_task` | Add Face ID to the sign-in screen | Добавь Face ID на экран входа | Кіру экранына Face ID қос |  | `ade-core/src/demo/scene/tongue.rs`<br>`ade-ui/src/stage/minute.rs` |
| `demo.minute_trip_totals` | Trip totals in the currency of the trip | Итоги поездки в её валюте | Сапар қорытындысы өз валютасында |  | `ade-core/src/demo/scene/tongue.rs` |
| `demo.minute_trips_are_shown` | Trips are shown after Face ID | После Face ID видны поездки | Face ID соңынан сапарлар көрінеді |  | `ade-core/src/demo/scene/tongue.rs` |
| `demo.minute_widget_refreshes` | Widget timeline refreshes after a workout sync | Виджет обновляется после тренировки | Виджет жаттығудан кейін жаңарады |  | `ade-core/src/demo/scene/tongue.rs` |
| `demo.minute_works_everywhere` | Works on every phone, less private | Есть на любом телефоне, но его могут подсмотреть | Кез келген телефонда бар, бірақ біреу көріп қоюы мүмкін |  | `ade-core/src/demo/scene/tongue.rs` |
| `demo.you_give` | This is a demo, nothing in it is real. Press Start. | Это демо, в нём нет ничего настоящего. Нажмите «Начать». | Бұл демо, мұнда ештеңе шын емес. «Бастау» түймесін басыңыз. | Бұл демо, мұнда ештеңе шын емес. Тапсырманы сіз бересіз. | `ade-ui/src/demo.rs` |
| `facts.checking` | Checking: {name} | Проверяет: {name} | Тексеруде: {name} | Тексеріп жатыр: {name} | — |
| `facts.editing` | Editing {file} | Правит {file} | Өзгертуде: {file} | Өзгертіп жатыр: {file} | — |
| `facts.let_go` | Finished, Usta closed Claude Code | Закончено, Usta закрыла Claude Code | Аяқталды, Usta Claude Code-ты жапты |  | — |
| `facts.ran_without_asking` | A command without asking | Команда без вопроса | Сұрамай орындалған команда | Мұны сұрамай орындады | — |
| `facts.reading` | Reading {file} | Читает {file} | Оқуда: {file} | Оқып жатыр: {file} | — |
| `facts.running` | Running {command} | Выполняет {command} | Орындауда: {command} | Орындап жатыр: {command} | — |
| `facts.writing` | Writing {file} | Пишет {file} | Жазуда: {file} | Жазып жатыр: {file} | — |
| `glass.agents_use_it` | Used by | Управляют | Басқаратындар |  | `ade-ui/src/glass/holder.rs`<br>`ade-ui/src/glass/room.rs` |
| `guests.may_run_without_asking` | It may run a command without asking. Usta stops what is dangerous, but only afterwards. | Он может выполнить команду без вопроса. Опасное Usta остановит, но уже после. | Ол команданы сұрамай орындауы мүмкін. Қауіптісін Usta тоқтатады, бірақ кейін ғана. |  | `ade-ui/src/session/blank.rs` |
| `guests.ran_unasked` | {agent} ran a command without asking | {agent} выполнил команду без вопроса | {agent} команданы сұрамай орындады | {agent} мұны сұрамай орындады | `ade-ui/src/trouble/guests.rs` |
| `home.what_to_do_in` | What should Claude do in {name}? | Что сделать в {name}? | {name} жобасында не істеу керек? |  | `ade-ui/src/home/stand.rs` |
| `knowledge.add_the_line` | Add the line | Добавить строку | Жолды қосу |  | `ade-ui/src/project/knowledge/lines.rs` |
| `menu.team` | Team | Команда | Агенттер | Топ | `ade-ui/src/shortcuts/menu.rs` |
| `news.ahead` | Updates come by themselves | Обновления приходят сами | Жаңарту өзі келеді |  | `ade-ui/src/about/versions.rs`<br>`ade-ui/src/news/told.rs` |
| `news.ahead_line` | Close it, open it, it is new | Закрыли, открыли, уже новая | Жауып ашсаңыз, жаңасы тұр |  | `ade-ui/src/news/told.rs` |
| `news.before` | Before and after | До и после | Бұрын және қазір |  | `ade-ui/src/about/versions.rs`<br>`ade-ui/src/news/told.rs` |
| `news.before_line` | What changed on the screen | Что изменилось на экране | Экранда не өзгергені |  | `ade-ui/src/news/told.rs` |
| `news.triage` | Everything in one pass | Разбор одним проходом | Бәрін қатарынан шешу |  | `ade-ui/src/about/versions.rs`<br>`ade-ui/src/news/told.rs` |
| `news.triage_line` | ⌘⇧A leads to the next one | ⌘⇧A ведёт к следующему | ⌘⇧A келесісіне апарады |  | `ade-ui/src/news/told.rs` |
| `open_count.count_me` | Count me in the open counter | Считать меня в открытом счётчике | Мені ашық санауышта есептеу |  | `ade-ui/src/settings/counted.rs` |
| `open_count.how_many` | How many of us | Сколько нас | Қанша адамбыз |  | `ade-ui/src/settings/counted.rs` |
| `open_count.told` | Once a day Usta adds +1 to an open counter on GitHub. No name, no ID. Switch it off in Settings | Раз в день Usta прибавляет +1 к открытому счётчику на GitHub. Без имени и номера. Выключается в Настройках | Usta күніне бір рет GitHub-тағы ашық санауышқа +1 қосады. Атыңыз да, нөмір де жоқ. Баптауларда өшіріледі |  | `ade-ui/src/release/count.rs` |
| `open_count.what_goes` | Once a day +1 on GitHub. No name, no ID | Раз в день +1 на GitHub. Без имени и номера | Күніне бір рет GitHub-та +1. Атыңыз да, нөмір де жоқ |  | `ade-ui/src/settings/counted.rs` |
| `panel.add_the_request` | Add the request | Добавить просьбу | Сұрауды қосу |  | `ade-ui/src/panel/changes/message.rs` |
| `panel.written_by_usta` | written by Usta | записала Usta | Usta жазды |  | `ade-ui/src/panel/changes/head.rs` |
| `phone.questions` | Questions only on the phone | Вопросы только на телефоне | Сұрақтар тек телефонда | Сұрақтар телефонға келмейді | `ade-ui/src/settings/phone.rs` |
| `point.click_what_you_mean` | Click what you mean | Щёлкните по элементу | Керек элементті басыңыз | Керек элементті басыңыз, шығу: Esc | `ade-ui/src/glass/pointing/face.rs`<br>`ade-ui/src/glass/pointing/line.rs` |
| `queue.after_your_chat` | when you are done in the chat of the task before it | когда вы закончите в чате прошлой задачи | сіз алдыңғы тапсырманың чатын аяқтағанда |  | `ade-ui/src/queue/words.rs` |
| `queue.first_run` | First run: {at}. Each time in a new worktree. It starts with the window closed too, while the Mac is awake. | Первый запуск: {at}. Каждый раз в новой рабочей копии. Сработает и при закрытом окне, если Mac не спит. | Алғашқы іске қосу: {at}. Әр жолы жаңа жұмыс көшірмесінде. Mac ұйықтамаса, терезе жабық тұрса да басталады. | Алғашқы іске қосу: {at}. Әр жолы жаңа жұмыс көшірмесінде. Mac ұйықтамаса, терезесіз де басталады. | `ade-ui/src/new_task/routine.rs` |
| `queue.lid_and_power` | Leave the Mac plugged in, with its lid open | Оставьте Mac на зарядке с открытой крышкой | Mac қуатта тұрсын, қақпағы ашық болсын | Қақпағын ашық, қуатын қосулы қалдырыңыз, сонда кезек түні бойы жұмыс істейді. | `ade-ui/src/new_task/told.rs`<br>`ade-ui/src/new_task/view.rs` |
| `road.unfinished` | Change not finished | Правка не закончена | Өзгеріс аяқталмаған |  | `ade-ui/src/panel/changes/opening.rs` |
| `rule.asked_often` | { one = "You asked for this {n} time", other = "You asked for this {n} times" } | { one = "Вы просили об этом {n} раз", few = "Вы просили об этом {n} раза", many = "Вы просили об этом {n} раз" } | Мұны {n} рет сұрадыңыз |  | `ade-ui/src/session/rule/card.rs` |
| `rule.asked_twice` | You asked for this twice | Вы просили об этом дважды | Мұны екі рет сұрадыңыз |  | `ade-ui/src/session/rule/card.rs` |
| `rule.kept` | Saved: {rule} | Сохранено: {rule} | Сақталды: {rule} | Ереже сақталды. | `ade-ui/src/session/rule/card.rs` |
| `rule.save_the_rule` | Save the rule | Сохранить правило | Ережені сақтау |  | `ade-ui/src/session/rule/card.rs` |
| `rule.who_reads_it` | In force from the next session, in worktrees after a commit | Действует с новой сессии, в рабочих копиях после коммита | Жаңа сессиядан бастап күшінде, жұмыс көшірмелерінде коммиттен кейін | Жоба қалтасындағы жаңа сессиялар оны оқиды, көшірмедегілер коммиттен кейін оқиды. | `ade-ui/src/session/rule/card.rs` |
| `session.went_on` | Continued | Продолжено | Жалғасты |  | `ade-ui/src/panel/changes/why/groups.rs`<br>`ade-ui/src/session/rows.rs` |
| `settings.asks_github` | Asks GitHub at a start and every 4 hours | Спрашивает GitHub при запуске и каждые 4 часа | Іске қосылғанда және 4 сағат сайын GitHub-тан сұрайды | Күніне бір рет GitHub-тан сұрайды, сіз туралы ештеңе жібермейді | `ade-ui/src/settings/usta.rs` |
| `settings.installs_at_a_quit` | Installs when you quit, if nobody works then | Ставит при выходе, если никто не работает | Шыққанда орнатады, ешкім істеп тұрмаса |  | `ade-ui/src/settings/usta.rs` |
| `settings.updates_itself` | Download and install by itself | Скачивать и ставить самой | Өзі жүктеп, өзі орнатсын |  | `ade-ui/src/settings/usta.rs` |
| `signal.checking_one_of` | Checking: {name}, {at} of {all} | Проверяет: {name}, {at} из {all} | Тексеруде: {name}, {at}/{all} | Тексеріп жатыр: {name}, {at}/{all} | `ade-ui/src/signal/line.rs` |
| `team.back` | Team | Команда | Агенттер | Топ | `ade-ui/src/team/page.rs` |
| `trouble.agent_ran_without_asking` | The agent ran a command without asking | Агент выполнил команду без вопроса | Агент команданы сұрамай орындады | Агент мұны сұрамай орындады | `ade-ui/src/trouble/words.rs` |
| `units.comes_at_clock` | {clock} | в {clock} | {clock} |  | `ade-ui/src/trouble/when.rs` |
| `units.comes_on_day` | {clock} on {day} | {day} в {clock} | {day}, {clock} |  | `ade-ui/src/trouble/when.rs` |
| `units.comes_on_weekday` | { monday = "{clock} on Monday", tuesday = "{clock} on Tuesday", wednesday = "{clock} on Wednesday", thursday = "{clock} on Thursday", friday = "{clock} on Friday", saturday = "{clock} on Saturday", sunday = "{clock} on Sunday" } | { monday = "в понедельник в {clock}", tuesday = "во вторник в {clock}", wednesday = "в среду в {clock}", thursday = "в четверг в {clock}", friday = "в пятницу в {clock}", saturday = "в субботу в {clock}", sunday = "в воскресенье в {clock}" } | { monday = "дүйсенбіде {clock}", tuesday = "сейсенбіде {clock}", wednesday = "сәрсенбіде {clock}", thursday = "бейсенбіде {clock}", friday = "жұмада {clock}", saturday = "сенбіде {clock}", sunday = "жексенбіде {clock}" } |  | — |
| `units.comes_tomorrow` | {clock} tomorrow | завтра в {clock} | ертең {clock} |  | `ade-ui/src/trouble/when.rs` |
| `update.is_downloading` | Usta {version} is downloading. | Usta {version} скачивается. | Usta {version} жүктелуде. |  | `ade-ui/src/release/acts.rs` |
| `update.is_ready` | Usta {version} is ready | Usta {version} готова | Usta {version} дайын |  | `ade-ui/src/release/offered.rs` |
| `update.why_does_not_begin` | The new version does not start on this Mac. It was not installed. | Новая версия не запускается на этом Mac. Она не установлена. | Жаңа нұсқа бұл Mac-та іске қосылмайды. Ол орнатылған жоқ. |  | `ade-ui/src/release/told.rs` |
| `variants.change_my_mind` | Change my mind | Передумать | Қайта таңдау | Ойымды өзгерттім | `ade-ui/src/variants/strip.rs` |
| `variants.expected_and_came` | All together: {came}% of the 5-hour limit, expected {low}–{high}% | Все вместе: {came}\u00A0% пятичасового лимита, ждали {low}–{high}\u00A0% | Барлығы: 5 сағаттық лимиттен {came}%, күтілгені {low}–{high}% | Күтілгені {low}–{high}%, шыққаны {came}% | `ade-ui/src/variants/words.rs` |
| `versions.team` | The team: who called whom | Команда: кто кого позвал | Агенттер: кім кімді шақырды | Топ: кім кімді шақырды | `ade-ui/src/about/versions.rs` |
| `wish.now_create_file` | Writing {file} | Пишет {file} | Жазуда: {file} | Жазып жатыр: {file} | `ade-core/src/wish/words.rs` |
| `wish.now_edit_file` | Editing {file} | Правит {file} | Өзгертуде: {file} | Өзгертіп жатыр: {file} | `ade-core/src/wish/words.rs` |
| `wish.now_open_page` | Reading {place} | Читает {place} | Оқуда: {place} | Оқып жатыр: {place} | `ade-core/src/wish/words.rs` |
| `wish.now_replace_file` | Writing {file} | Пишет {file} | Жазуда: {file} | Жазып жатыр: {file} | `ade-core/src/wish/words.rs` |
| `wish.now_script_file` | Running {name} | Запускает {name} | Іске қосуда: {name} | Іске қосып жатыр: {name} | `ade-core/src/wish/words.rs` |
| `wish.now_use_tool` | Using {tool} | Использует {tool} | Қолдануда: {tool} | Қолданып жатыр: {tool} | `ade-core/src/wish/words.rs` |

## 0.10.0

| Ключ | English | Русский | Қазақша | Было в 0.8.0 | Где |
| - | - | - | - | - | - |
| `acts.push` | Push | Отправить на сервер | Серверге жіберу | Пуш жасау | `ade-ui/src/turning.rs` |
| `acts.push_to_github` | Push to GitHub | Отправить на GitHub | GitHub-қа жіберу |  | `ade-ui/src/turning.rs` |
| `acts.pushed` | Pushed | Отправлено | Жіберілді | Пуш жасалды | `ade-ui/src/panel/changes/made.rs`<br>`ade-ui/src/turning.rs` |
| `acts.pushing` | Pushing | Отправляю | Жіберіп жатыр | Пуш жасауда | `ade-ui/src/turning.rs` |
| `cockpit.pushed` | Pushed | Отправлено | Жіберілді | Пуш жасалды | `ade-ui/src/cockpit/review/perform.rs`<br>`ade-ui/src/cockpit/stand_in.rs` |
| `cockpit.pushed_open_pull_request` | Pushed. Open the pull request on your git host. | Отправлено. Откройте pull request на своём git-сервере. | Жіберілді. Pull request-ті git серверіңізде ашыңыз. | Пуш жасалды. Pull request-ті git серверіңізде ашыңыз. | `ade-ui/src/cockpit/review/perform.rs` |
| `code.hints_run_the_code` | Show mistakes in the code? This runs {server} and code of this project. | Показывать ошибки в коде? Для этого запустится {server} и код проекта. | Кодтағы қателерді көрсету керек пе? Іске қосылады: {server} және осы жобаның коды. | Кеңестер осы жобаның кодын іске қосады: {server}. | `ade-ui/src/editor/reasons.rs` |
| `commands.push` | Push | Отправить на сервер | Серверге жіберу | Пуш жасау | `ade-ui/src/shortcuts/step.rs` |
| `commands.push_also` | git send upload server commits push | гит запушить пуш сервер коммиты | гит пуш сервер коммиттер | гит жіберу сервер коммиттер | `ade-ui/src/shortcuts/step.rs` |
| `commands.push_nick` | Push | Отправить | Жіберу | Пуш | `ade-ui/src/shortcuts/step.rs` |
| `commands.push_to_github` | Push to GitHub | Отправить на GitHub | GitHub-қа жіберу |  | `ade-ui/src/shortcuts/step.rs` |
| `fault.check_of_this_project_stopped` | A check of this project stopped the push | Проверка проекта остановила отправку | Жоба тексеруі жіберуді тоқтатты | Жоба тексеруі пушты тоқтатты | `ade-ui/src/fault/git.rs` |
| `fault.get_them_and_push` | Get them and push | Забрать и отправить | Алып, жіберу | Алып, пуш жасау | `ade-ui/src/fault/mend.rs` |
| `fault.git_does_not_ask_gh` | You are signed in with gh, but git does not ask it. One command mends that. | Вход через gh есть, но git её не спрашивает. Это чинит одна команда. | gh арқылы кіргенсіз, бірақ git одан сұрамайды. Оны бір команда түзетеді. |  | `ade-ui/src/fault/git/around.rs` |
| `fault.github_takes_no_password` | GitHub takes no password here. Sign in once, and this Mac remembers it. | Пароль здесь GitHub не принимает. Войдите один раз, Mac запомнит. | GitHub мұнда құпиясөз қабылдамайды. Бір рет кіріңіз, Mac есте сақтайды. |  | `ade-ui/src/fault/git/around.rs` |
| `fault.how_to_settle_the_merge` | Bring both sides together so that both changes keep their meaning, then run the checks and tell me what you decided. | Сведи обе стороны так, чтобы обе правки сохранили смысл, потом запусти проверки и скажи, что решено. | Екі жақты екі өзгерістің де мағынасы сақталатындай біріктір, сосын тексерулерді іске қосып, не шешкеніңді айт. |  | `ade-ui/src/fault/git/asks.rs` |
| `fault.join_them_and_push` | Join them and push | Соединить и отправить | Қосып, жіберу | Қосып, пуш жасау | `ade-ui/src/fault/mend.rs` |
| `fault.nothing_was_pushed_look` | Nothing was pushed. Look at Changes first, files of the merge may be missing there. | Ничего не отправлено. Сначала посмотрите «Правки»: там может не хватать файлов слияния. | Ештеңе жіберілмеді. Алдымен «Өзгерістер» бөлімін қараңыз: файлдар жетпеуі мүмкін. | Пуш жасалмады. Алдымен «Өзгерістер» бөлімін қараңыз: біріктіру файлдары жетпеуі мүмкін. | `ade-ui/src/fault/git.rs` |
| `fault.push_in_terminal` | Push in the terminal | Отправить в терминале | Терминалда жіберу | Терминалда пуш жасау | `ade-ui/src/fault/mend.rs` |
| `fault.push_once_in_terminal` | Push once in the terminal and answer it there. This Mac remembers the answer. | Отправьте один раз в терминале и ответьте там. Mac запомнит ответ. | Терминалда бір рет жіберіп, сонда жауап беріңіз. Mac жауапты есте сақтайды. | Терминалда бір рет пуш жасап, сонда жауап беріңіз. Mac жауапты есте сақтайды. | `ade-ui/src/fault/git/around.rs` |
| `fault.push_once_in_terminal_and` | Push once in the terminal and answer yes, if the address is the one you know. | Отправьте один раз в терминале и ответьте yes, если адрес вам знаком. | Терминалда бір рет жіберіп, мекенжай таныс болса, yes деп жауап беріңіз. | Терминалда бір рет пуш жасап, мекенжай таныс болса, yes деп жауап беріңіз. | `ade-ui/src/fault/git.rs` |
| `fault.push_took_longer_than` | The push took longer than two minutes | Отправка шла дольше двух минут | Жіберу екі минуттан ұзаққа созылды | Пуш екі минуттан ұзаққа созылды | `ade-ui/src/fault/git.rs` |
| `fault.settle_the_merge` | Resolve the merge conflicts in this folder | Решить конфликты слияния в этой папке | Осы папкадағы біріктіру қақтығыстарын шешу |  | `ade-ui/src/fault/git/asks.rs` |
| `fault.somebody_pushed_to_this` | Somebody pushed to this branch before you. Get their commits, then yours go up. | Кто-то отправил коммиты в эту ветку раньше. Заберите их, потом уйдут ваши. | Бұл тармаққа сізден бұрын коммит жіберілген. Соларды алыңыз, сосын сіздікі кетеді. | Бұл тармаққа сізден бұрын пуш жасалған. Соларды алыңыз, сосын сіздікі кетеді. | `ade-ui/src/fault/git.rs` |
| `fault.you_may_not_push` | You may not push to this repository | У вас нет права отправлять в этот репозиторий | Бұл репозиторийге жібере алмайсыз | Бұл репозиторийге пуш жасай алмайсыз | `ade-ui/src/fault/git.rs` |
| `home.not_sent` | Not sent | Не отправлено | Жіберілмеген |  | `ade-ui/src/home/entry.rs`<br>`ade-ui/src/signal/line.rs` |
| `home.sent_nowhere` | { one = "{project}: {n} commit in {base} is only on this Mac", other = "{project}: {n} commits in {base} are only on this Mac" } | { one = "{project}: {n} коммит в {base} есть только на этом Mac", few = "{project}: {n} коммита в {base} есть только на этом Mac", many = "{project}: {n} коммитов в {base} есть только на этом Mac" } | {project}: {base} тармағындағы {n} коммит тек осы Mac-та |  | `ade-ui/src/home/nowhere.rs` |
| `leaving.the_queue_goes_on` | The window closes, and the queue starts them when their time comes. | Окно закроется, а очередь начнёт их в своё время. | Терезе жабылады, ал кезек оларды уақытында бастайды. | Кезекке терезе керек емес: ол оларды уақытында бастайды. | `ade-ui/src/quit/apart.rs` |
| `new_session.not_tried` | Not tried yet with a real {agent}: tell us | С настоящим {agent} ещё не пробовали: скажите нам | Нағыз {agent} агентімен әлі сыналмады: ақау болса, айтыңыз |  | `ade-ui/src/new_session/view.rs` |
| `news.phone` | Answer from your phone | Ответ с телефона | Телефоннан жауап беру |  | `ade-ui/src/about/versions.rs`<br>`ade-ui/src/news/told.rs` |
| `news.phone_line` | Needs a Claude plan, not tried yet | Нужна подписка, ещё не проверено | Жазылым керек, әлі сыналмаған |  | `ade-ui/src/news/told.rs` |
| `news.schedule` | Tasks on a schedule | Задачи по расписанию | Кесте бойынша тапсырмалар |  | `ade-ui/src/news/told.rs` |
| `news.schedule_line` | Every weekday at nine | Каждый будний день в девять | Әр жұмыс күні сағат тоғызда |  | `ade-ui/src/news/told.rs` |
| `news.variants` | One task, several ways | Одна задача, разные пути | Бір тапсырма, бірнеше жол |  | `ade-ui/src/news/told.rs` |
| `news.variants_line` | Compare them and keep one | Сравните и оставьте одно | Салыстырып, бірін қалдырыңыз |  | `ade-ui/src/news/told.rs` |
| `panel.stays_on_this_mac` | {what}. Stays on this Mac, is sent nowhere | {what}. Останется на этом Mac, никуда не уйдёт | {what}. Осы Mac-та қалады, ешқайда жіберілмейді |  | `ade-ui/src/panel/changes/unsaved.rs` |
| `panel.stays_out` | {file}: written by Usta, stays out of the commit | {file}: записала Usta, в коммит не войдёт | {file}: Usta жазды, коммитке кірмейді |  | `ade-ui/src/panel/changes/aside.rs` |
| `panel.take_it_along` | Add | Добавить | Қосу |  | `ade-ui/src/panel/changes/aside.rs`<br>`ade-ui/src/panel/changes/before_merging.rs` |
| `pr.add_mine` | Add to the PR | Добавить в PR | PR-ға қосу |  | `ade-ui/src/panel/changes/before_merging.rs` |
| `pr.answer_the_comment` | Address the review comment on {pr} | Разобрать замечание к {pr} | {pr} бойынша пікірді қарау |  | `ade-ui/src/forge/asks.rs` |
| `pr.answer_the_comments` | Address the review comments on {pr} | Разобрать замечания к {pr} | {pr} бойынша пікірлерді қарау |  | `ade-ui/src/forge/asks.rs` |
| `pr.branch_not_sent` | The branch was not sent, so there is no PR yet. Push it first. | Ветка не отправлена, поэтому PR ещё нет. Сначала отправьте её. | Тармақ жіберілмеді, сондықтан PR әлі жоқ. Алдымен оны жіберіңіз. | Тармақ жіберілмеді, сондықтан PR әлі жоқ. Алдымен пуш жасаңыз. | `ade-ui/src/panel/changes/drafting.rs` |
| `pr.closes_when_it_is_there` | It closes by itself when the program is there | Закроется само, когда программа появится | Бағдарлама пайда болғанда өзі жабылады |  | `ade-ui/src/fault/errand.rs` |
| `pr.comments_are_open` | { one = "{n} comment is still open", other = "{n} comments are still open" } | { one = "{n} замечание без ответа", few = "{n} замечания без ответа", many = "{n} замечаний без ответа" } | {n} пікірге жауап берілмеген |  | `ade-ui/src/panel/changes/before_merging.rs` |
| `pr.download_gh` | Get gh | Скачать gh | gh жүктеу |  | `ade-ui/src/forge/way_in.rs` |
| `pr.download_glab` | Get glab | Скачать glab | glab жүктеу |  | `ade-ui/src/forge/way_in.rs` |
| `pr.fix_the_check` | Fix the {check} check | Починить проверку {check} | {check} тексеруін жөндеу |  | `ade-ui/src/forge/asks.rs` |
| `pr.how_to_settle_them` | Fetch origin, merge origin/{base} into this branch, resolve the conflicts, then commit and push. | Забери origin, влей origin/{base} в эту ветку, реши конфликты, сделай коммит и отправь на сервер. | origin-ді ал, origin/{base} тармағын осы тармаққа біріктір, қақтығыстарды шеш, коммит жасап, серверге жібер. |  | `ade-ui/src/forge/asks.rs` |
| `pr.install_gh` | Install gh | Установить gh | gh орнату |  | `ade-ui/src/fault/errand.rs`<br>`ade-ui/src/forge/way_in.rs` |
| `pr.install_glab` | Install glab | Установить glab | glab орнату |  | `ade-ui/src/fault/errand.rs`<br>`ade-ui/src/forge/way_in.rs` |
| `pr.it_failed_on` | It failed on {pr} at {sha}. Find the cause and fix it. | Она упала в {pr} на коммите {sha}. Найди причину и почини. | Ол {pr}, {sha} коммитінде өтпеді. Себебін тауып, түзет. |  | `ade-ui/src/forge/asks.rs` |
| `pr.let_git_ask` | Let git use gh | Связать git с gh | git-ті gh-қа қосу |  | `ade-ui/src/fault/errand.rs` |
| `pr.let_git_ask_dots` | Let git use gh… | Связать git с gh… | git-ті gh-қа қосу… |  | `ade-ui/src/fault/errand.rs` |
| `pr.mine_is_not_in_it` | { one = "{n} commit of yours in {base} is not in this PR", other = "{n} commits of yours in {base} are not in this PR" } | { one = "{n} ваш коммит из {base} не вошёл в этот PR", few = "{n} ваших коммита из {base} не вошли в этот PR", many = "{n} ваших коммитов из {base} не вошли в этот PR" } | {base} тармағындағы {n} коммитіңіз бұл PR-ға кірмеген |  | `ade-ui/src/panel/changes/before_merging.rs` |
| `pr.open_there_dots` | Open a PR in the browser… | Открыть PR в браузере… | PR-ды браузерде ашу… |  | `ade-ui/src/panel/changes/others.rs` |
| `pr.program_to_open` | To open a PR from here, Usta needs {program} | Чтобы открыть PR, нужна программа {program} | PR ашу үшін {program} бағдарламасы керек |  | `ade-ui/src/forge/way_in.rs` |
| `pr.settle_the_conflicts` | Resolve the conflicts of {pr} with {base} | Решить конфликты {pr} с {base} | {pr} мен {base} қақтығыстарын шешу |  | `ade-ui/src/forge/asks.rs` |
| `pr.sign_in_to` | Sign in to {server} | Войти в {server} | Кіру: {server} |  | `ade-ui/src/forge/server.rs` |
| `pr.sign_in_to_open` | To open a PR from here, sign in to {server} | Чтобы открыть PR, войдите в {server} | PR ашу үшін {server} жүйесіне кіріңіз |  | `ade-ui/src/forge/way_in.rs` |
| `project.and_pushed` | {merge}, pushed | {merge}, отправлено | {merge}, жіберілген | {merge}, пуш жасалған | `ade-ui/src/project/worktrees.rs` |
| `publish.add_and_push` | Add and push | Добавить и отправить | Қосып, жіберу | Қосып, пуш жасау | `ade-ui/src/publish.rs` |
| `publish.change_and_push` | Change and push | Изменить и отправить | Өзгертіп, жіберу | Өзгертіп, пуш жасау | `ade-ui/src/publish.rs` |
| `publish.open_a_new_one_there` | Open a new PR in the browser? | Открыть новый PR в браузере? | Жаңа PR-ды браузерде ашу керек пе? |  | `ade-ui/src/publish.rs` |
| `publish.open_it` | Open | Открыть | Ашу |  | `ade-ui/src/publish.rs` |
| `publish.push` | Push | Отправить | Жіберу | Пуш жасау | `ade-ui/src/home/row.rs`<br>`ade-ui/src/publish.rs` |
| `publish.push_and_open` | Push and open | Отправить и открыть | Жіберіп, PR ашу | Пуш жасап, PR ашу | `ade-ui/src/publish.rs` |
| `publish.sends_what_is_new` | If it has anything new, Usta pushes that first. | Если в ней есть новое, Usta сначала отправит его. | Онда жаңасы болса, Usta алдымен соны жібереді. |  | `ade-ui/src/publish.rs` |
| `publish.the_branch` | The branch is {branch}. | Ветка {branch}. | Тармақ: {branch}. |  | `ade-ui/src/publish.rs` |
| `publish.to_github` | Push to GitHub? | Отправить на GitHub? | GitHub-қа жіберу керек пе? |  | `ade-ui/src/publish.rs` |
| `publish.to_the_server` | Push to the server? | Отправить на сервер? | Серверге жіберу керек пе? |  | `ade-ui/src/publish.rs` |
| `queue.all_are_good` | { one = "{when} {n} is done and checked.", other = "{when} all {n} are done and checked." } | { one = "{when} закончена и проверена {n}.", few = "{when} закончены и проверены все {n}.", many = "{when} закончены и проверены все {n}." } | {when} дайын әрі тексерілген: {n}. | {when} {all} тапсырманың бәрі дайын әрі тексерілген. | `ade-ui/src/queue/morning.rs` |
| `queue.claude_ran_the_checks` | Claude ran the checks. | Claude прогнал проверки. | Тексеруді Claude өткізді. |  | `ade-ui/src/queue/morning.rs` |
| `queue.claude_ran_the_tests` | Claude ran the tests. | Claude прогнал тесты. | Тесттерді Claude өткізді. |  | `ade-ui/src/queue/morning.rs` |
| `queue.project_checks_are_not_set_up` | The project has no checks of its own. | Проверки проекта не настроены. | Жоба тексерулері бапталмаған. |  | `ade-ui/src/queue/morning.rs` |
| `queue.project_has_no_checks` | This project has no checks, so nobody checks the result. | У проекта нет проверок: результат никто не проверит. | Жобада тексеру жоқ: нәтижені ешкім тексермейді. |  | `ade-ui/src/new_task/told.rs` |
| `quit.push_stops` | A push stops {when} | Отправка на сервер остановится, {when} | {^when} серверге жіберу тоқтайды | {^when} пуш тоқтайды | `ade-ui/src/quit/half_done.rs` |
| `quit.push_under_way` | A push is under way and won't arrive. | Идёт отправка на сервер, она не дойдёт. | Серверге жіберіліп жатыр, ол жетпейді. | Пуш жүріп жатыр, ол серверге жетпейді. | `ade-ui/src/quit/half_done.rs` |
| `road.push` | Push | Отправка | Жіберу | Пуш | `ade-ui/src/panel/changes/road/mod.rs` |
| `signal.ready_not_sent` | Ready, not sent | Готово, не отправлено | Дайын, жіберілмеген |  | `ade-ui/src/signal/line.rs` |
| `versions.guests` | Other agents have a chat too | Чат и для других агентов | Басқа агенттерге де чат |  | `ade-ui/src/about/versions.rs` |
| `versions.not_tried` | Not tried yet with a real phone or a real Gemini: tell us | С настоящим телефоном и Gemini ещё не пробовали: скажите нам | Нағыз телефон мен Gemini-де әлі сыналмады: ақау болса, айтыңыз |  | `ade-ui/src/about/versions.rs` |

## 0.11.0

| Ключ | English | Русский | Қазақша | Было в 0.8.0 | Где |
| - | - | - | - | - | - |
| `acts.save_and_commit` | Save and commit | Сохранить и закоммитить | Сақтап, коммит жасау |  | `ade-ui/src/panel/changes/steps.rs` |
| `bar.how_much_of_the_plan` | How much of your Claude plan's limit is used up | Сколько лимита вашего тарифа Claude уже потрачено | Claude тарифіңіз лимитінің қаншасы жұмсалды |  | `ade-ui/src/bar/told/machine.rs` |
| `bar.how_much_the_chat_holds` | How much of what this chat can hold is already taken | Сколько памяти этого разговора уже занято | Осы әңгіме жадының қаншасы толды |  | `ade-ui/src/bar/told/session.rs` |
| `before.without_a_picture` | {n} without a picture | {n} без снимка | {n} суретсіз | {n} экранның скриншоты жоқ | `ade-ui/src/before/line.rs` |
| `code.all_from_a_server` | All from {server} | Всё с {server} | Бәрі {server} жағынан |  | `ade-ui/src/editor/sides.rs` |
| `code.all_from_the_server` | All from the server | Всё с сервера | Бәрі серверден |  | `ade-ui/src/editor/sides.rs` |
| `code.all_from_this_mac` | All from this Mac | Всё с этого Mac | Бәрі осы Mac-тан |  | `ade-ui/src/editor/sides.rs` |
| `code.all_mine` | All mine | Всё моё | Бәрі менікі |  | `ade-ui/src/editor/sides.rs` |
| `code.all_theirs` | All theirs | Всё их | Бәрі олардікі |  | `ade-ui/src/editor/sides.rs` |
| `code.drops` | { one = "“{side}” drops {n} line", other = "“{side}” drops {n} lines" } | { one = "«{side}» уберёт {n} строку", few = "«{side}» уберёт {n} строки", many = "«{side}» уберёт {n} строк" } | «{side}» {n} жолды алып тастайды |  | `ade-ui/src/editor/losing.rs` |
| `code.drops_here` | { one = "drops {n} line", other = "drops {n} lines" } | { one = "уберёт {n} строку", few = "уберёт {n} строки", many = "уберёт {n} строк" } | {n} жолды алып тастайды |  | `ade-ui/src/editor/three.rs` |
| `code.files_settled` | Files settled: {done} of {all} | Решено файлов: {done} из {all} | Шешілді: {done}/{all} | Шешілген файлдар: {done} / {all} | `ade-ui/src/editor/merge_bar.rs` |
| `code.on_a_server` | On {server} | На {server} | {server} жағында |  | `ade-ui/src/editor/sides.rs` |
| `code.on_the_server` | On the server | На сервере | Серверде |  | `ade-ui/src/editor/sides.rs` |
| `code.on_this_mac` | On this Mac | На этом Mac | Осы Mac-те |  | `ade-ui/src/editor/sides.rs` |
| `code.or_edit_yours` | or edit your line | или поправьте свою строку | не түзетіңіз | не өз жолыңызды түзетіңіз | `ade-ui/src/editor/sites.rs` |
| `code.save_and_finish_the_merge` | Save and finish the merge | Сохранить и завершить слияние | Сақтап, біріктіруді аяқтау |  | `ade-ui/src/editor/page/saving.rs` |
| `home.are_not_sent` | { one = "{^n} not sent.", other = "{^n} not sent." } | { one = "Не отправлена {n}.", few = "Не отправлены {n}.", many = "Не отправлены {n}." } | {^n} сессия жіберілмеген. |  | `ade-ui/src/home/stand.rs` |
| `home.goes_on_without` | Your work set up the sign in: Usta goes on without this step | Вход настроен на работе: Usta пойдёт дальше без этого шага | Кіруді жұмыс орны баптаған: Usta бұл қадамсыз жалғастырады | Бұл қадамсыз жалғастыру | `ade-ui/src/home/welcome/stage.rs` |
| `home.one_is_not_sent` | {name} is not sent. | Не отправлено: {name}. | Жіберілмеген: {name}. |  | `ade-ui/src/home/stand.rs` |
| `line.a_commit` | Commit | Коммит | Коммит |  | `ade-ui/src/workline/told.rs` |
| `line.commit` | Commit: {subject} | Коммит: {subject} | Коммит: {subject} |  | `ade-ui/src/workline/told.rs` |
| `line.earlier` | {n} earlier | Ещё {n} раньше | Бұған дейін тағы {n} |  | `ade-ui/src/workline/view.rs` |
| `line.edits_of_this` | Edits of this request, {at} | Правки этой просьбы, {at} | Осы өтініштің өзгерістері, {at} |  | `ade-ui/src/panel/of_request.rs` |
| `line.files_returned` | files were put back | файлы вернули к прежним | файлдар қайтарылды |  | `ade-ui/src/workline/told.rs` |
| `line.later` | {n} later | Ещё {n} позже | Одан кейін тағы {n} |  | `ade-ui/src/workline/view.rs` |
| `line.line_of_work` | Line of work | Линия работы | Жұмыс сызығы |  | `ade-ui/src/session/workline.rs` |
| `line.next_request` | Next request | Следующая просьба | Келесі өтініш |  | `ade-ui/src/shortcuts/requests.rs` |
| `line.no_file_changed` | No file changed | Файлы не менялись | Файлдар өзгермеді |  | `ade-ui/src/panel/of_request.rs` |
| `line.not_checked` | not checked | не проверено | тексерілмеген |  | `ade-ui/src/workline/told.rs` |
| `line.previous_request` | Previous request | Предыдущая просьба | Алдыңғы өтініш |  | `ade-ui/src/shortcuts/requests.rs` |
| `line.request_of` | Request {at} of {all} | Просьба {at} из {all} | Өтініш: {all} ішінен {at} |  | `ade-ui/src/workline/told.rs` |
| `line.requests_also` | message prompt line of work up down jump | сообщение линия работы вверх вниз перейти | хабарлама жұмыс сызығы жоғары төмен өту |  | `ade-ui/src/shortcuts/requests.rs` |
| `line.step_of` | step {at} of {all} | шаг {at} из {all} | қадам: {all} ішінен {at} |  | `ade-ui/src/workline/told.rs` |
| `line.to_the_present` | Back to now | К нынешним | Қазіргіге |  | `ade-ui/src/panel/of_request.rs` |
| `news.line` | The line of work | Линия работы | Жұмыс сызығы |  | `ade-ui/src/about/versions.rs`<br>`ade-ui/src/news/told.rs` |
| `news.line_line` | Every request is a dot on it | Каждая просьба это точка | Әр өтініш бір нүкте |  | `ade-ui/src/news/told.rs` |
| `queue.overnight_at_two` | Overnight, at 02:00 | На ночь, в 02:00 | Түнде, 02:00-де |  | `ade-ui/src/new_task/view.rs` |
| `queue.starts_while_you_sleep` | Starts while you sleep, the time can be changed | Начнёт, пока вы спите, время можно поменять | Сіз ұйықтап жатқанда басталады, уақытын өзгертуге болады |  | `ade-ui/src/new_task/view.rs` |
| `readiness.brings_claude_code_up_to_date` | Brings Claude Code up to date | Обновит Claude Code | Claude Code жаңартылады |  | `ade-ui/src/readiness/mend.rs` |
| `readiness.downloads_claude_code` | Downloads Claude Code and sets it up | Скачает и поставит Claude Code | Claude Code жүктеліп, орнатылады |  | `ade-ui/src/readiness/mend.rs` |
| `readiness.the_button_runs_it` | The button runs this command for you inside Usta | Кнопка сама выполнит эту команду внутри Usta | Батырма бұл пәрменді Usta ішінде өзі орындайды |  | `ade-ui/src/readiness/mend.rs` |
| `readiness.with_anthropic_console_account` | Pay for each request with an Anthropic Console account, no subscription | Оплата за каждый запрос с аккаунта Anthropic Console, без подписки | Жазылымсыз, Anthropic Console аккаунтынан әр сұраныс үшін төлем | Anthropic Console аккаунтымен | `ade-ui/src/readiness/mend.rs` |
| `services.healthy` | healthy | здорова | дұрыс | бәрі дұрыс | `ade-ui/src/panel/services/told.rs` |
| `session.model_effort_permissions` | Which model answers, how long it thinks and when it asks you first | Какая модель отвечает, как долго думает и когда сначала спросит вас | Қай модель жауап береді, қанша ойлайды және алдымен қашан сізден сұрайды | Модель, тереңдік, рұқсаттар | `ade-ui/src/session/choices.rs` |
| `settings.format_on_save` | Format on save | Форматировать при сохранении | Сақтағанда пішімдеу |  | `ade-ui/src/settings/saves.rs` |
| `settings.in_no_language` | Off | Выключено | Өшірулі |  | `ade-ui/src/settings/saves.rs` |
| `signal.asks_you` | Asks you | Спрашивает вас | Сізден сұрап тұр |  | `ade-ui/src/session/status_line.rs`<br>`ade-ui/src/signal/line.rs` |
| `taking.another_branch` | The project folder is on another branch: {branch} | В папке проекта открыта другая ветка: {branch} | Жоба қалтасында басқа тармақ ашық: {branch} |  | `ade-ui/src/cockpit/taking.rs` |
| `taking.came` | { one = "{n} new commit in the project folder", other = "{n} new commits in the project folder" } | { one = "В папке проекта {n} новый коммит", few = "В папке проекта {n} новых коммита", many = "В папке проекта {n} новых коммитов" } | Жоба қалтасында {n} жаңа коммит |  | `ade-ui/src/cockpit/taking.rs` |
| `taking.did_not` | It did not come, the folder is as it was | Не получилось забрать, папка осталась как была | Алынбады, қалта бұрынғыдай қалды |  | `ade-ui/src/cockpit/taking.rs` |
| `taking.is_taking` | Bringing it in | Забираю | Алып жатыр |  | `ade-ui/src/cockpit/taking.rs` |
| `taking.lags` | Merged into {base}. The project folder still has the old files | Влит в {base}. В папке проекта пока старые файлы | {base} тармағына қосылды. Жоба қалтасында әлі ескі файлдар |  | `ade-ui/src/session/status_line/taking.rs` |
| `taking.loose` | { one = "{n} file in the project folder is not committed", other = "{n} files in the project folder are not committed" } | { one = "В папке проекта не закоммичен {n} файл", few = "В папке проекта не закоммичены {n} файла", many = "В папке проекта не закоммичено {n} файлов" } | Жоба қалтасында {n} файл коммитке қосылмаған |  | `ade-ui/src/cockpit/taking.rs` |
| `taking.own_edit` | The new commits bring {file}, and your version is not committed | С новыми коммитами приходит {file}, а ваш вариант не закоммичен | Жаңа коммиттермен {file} келеді, ал сіздің нұсқаңыз коммитсіз |  | `ade-ui/src/cockpit/taking.rs` |
| `taking.own_file` | The new commits bring {file}, and the project folder already has yours | С новыми коммитами приходит {file}, а в папке проекта уже лежит ваш | Жаңа коммиттермен {file} келеді, ал жоба қалтасында өзіңіздікі бар |  | `ade-ui/src/cockpit/taking.rs` |
| `taking.still_old` | The project folder still has the old files | В папке проекта пока старые файлы | Жоба қалтасында әлі ескі файлдар |  | `ade-ui/src/panel/changes/taking.rs` |
| `taking.take` | Bring into the project | Забрать в проект | Жобаға алу |  | `ade-ui/src/cockpit/taking.rs` |
| `taking.unfinished` | A merge is not finished in the project folder | В папке проекта не закончено слияние | Жоба қалтасында біріктіру аяқталмаған |  | `ade-ui/src/cockpit/taking.rs` |
| `versions.asks_you` | A question is not “Ready”: it says Asks you | Вопрос больше не «Готово»: «Спрашивает вас» | Сұрақ «Дайын» емес: «Сізден сұрап тұр» |  | `ade-ui/src/about/versions.rs` |
| `versions.nothing_lost` | A commit and a merge lose no text | Коммит и слияние не теряют текст | Коммит пен біріктіру мәтін жоғалтпайды |  | `ade-ui/src/about/versions.rs` |
| `wish.and_so_many_more` | { one = "{names} and {n} more", other = "{names} and {n} more" } | { one = "{names} и ещё {n}", few = "{names} и ещё {n}", many = "{names} и ещё {n}" } | { one = "{names} және тағы {n}", other = "{names} және тағы {n}" } |  | `ade-ui/src/session/cards/stated.rs` |
| `wish.fetches_for_python` | Downloads {names} for Python. | Скачает {names} для Python. | {names} Python үшін жүктеледі. |  | `ade-ui/src/session/cards/stated.rs` |
| `wish.fetches_into_project` | Downloads {names} into this project. | Скачает {names} в этот проект. | {names} осы жобаға жүктеледі. |  | `ade-ui/src/session/cards/stated.rs` |
| `wish.fetches_what_is_listed` | Downloads everything on the project's own list of what it needs. | Скачает всё, что нужно проекту по его списку. | Жобаның тізіміндегі барлық қажеттісі жүктеледі. |  | `ade-ui/src/session/cards/stated.rs` |
| `wish.installs_onto_the_mac` | Installs {names} on this Mac. | Поставит {names} на этот Mac. | {names} осы Mac-қа орнатылады. |  | `ade-ui/src/session/cards/stated.rs` |
| `wish.runs_a_fetched` | Runs {name}, downloading it first if the project has none. | Запустит {name}, а если его в проекте нет, сначала скачает. | {name} іске қосылады; жобада болмаса, алдымен жүктеледі. |  | `ade-ui/src/session/cards/stated.rs` |
| `wish.you_may_refuse` | You can say no: the agent will ask what to do next. | Можно отказать, агент спросит, что дальше. | Бас тартуға болады, агент әрі қарай не істеу керегін сұрайды. |  | `ade-ui/src/session/cards/stated.rs` |

## 0.12.0

| Ключ | English | Русский | Қазақша | Было в 0.8.0 | Где |
| - | - | - | - | - | - |
| `fault.claude_settings_are_a_link` | Claude settings here are a link | Настройки Claude здесь лежат по ссылке | Мұндағы Claude баптаулары сілтеме арқылы тұр |  | `ade-ui/src/fault/project.rs` |
| `fault.free_worktrees` | Free | Освободить | Босату |  | `ade-ui/src/fault/mend.rs`<br>`ade-ui/src/fault/worktree.rs` |
| `fault.one_only_answered` | “{title}” only answered. Free its worktree, the conversation stays. | «{title}» только ответила. Освободите её копию, разговор останется. | «{title}» тек жауап берді. Көшірмесін босатыңыз, әңгіме қалады. |  | `ade-ui/src/fault/worktree.rs` |
| `fault.some_only_answered` | { one = "“{title}” and {n} more only answered. Free them, the conversations stay.", other = "“{title}” and {n} more only answered. Free them, the conversations stay." } | { one = "«{title}» и ещё {n} только ответили. Освободите их копии, разговоры останутся.", few = "«{title}» и ещё {n} только ответили. Освободите их копии, разговоры останутся.", many = "«{title}» и ещё {n} только ответили. Освободите их копии, разговоры останутся." } | «{title}» және тағы {n} тек жауап берді. Босатыңыз, әңгімелер қалады. |  | `ade-ui/src/fault/worktree.rs` |
| `fault.usta_writes_through_no_link` | Usta leaves it alone. Its agents are heard, a claude typed in a terminal here is not. | Usta его не трогает. Её агентов слышно, а claude, набранный здесь в терминале, нет. | Usta оған тимейді. Өз агенттері естіледі, ал осында терминалда терілген claude естілмейді. |  | `ade-ui/src/fault/project.rs` |
| `git.commit_still_runs` | The commit is still running | Коммит ещё идёт | Коммит әлі жүріп жатыр |  | `ade-ui/src/panel/changes/stopping.rs` |
| `git.commit_stopped_by_hand` | Stopped. Nothing was committed, your message is kept. | Остановлено. Коммита нет, сообщение сохранено. | Тоқтатылды. Коммит жасалмады, хабарлама сақталды. |  | `ade-ui/src/cockpit/review/stopping.rs` |
| `git.is_stopping` | Stopping | Останавливается | Тоқтатылып жатыр |  | `ade-ui/src/panel/changes/stopping.rs` |
| `git.push_still_runs` | The push is still running | Отправка ещё идёт | Жіберу әлі жүріп жатыр |  | `ade-ui/src/panel/changes/stopping.rs` |
| `git.push_stopped_by_hand` | Stopped. Your commits are safe on this Mac. | Остановлено. Коммиты целы на этом Mac. | Тоқтатылды. Коммиттеріңіз осы Mac-та аман. |  | `ade-ui/src/cockpit/review/stopping.rs` |
| `home.waits` | Waits | Ждёт | Күтуде |  | `ade-ui/src/home/line.rs`<br>`ade-ui/src/home/overview/branches.rs` |
| `home.waits_for` | Waits {age} | Ждёт {age} | {age} күтуде |  | `ade-ui/src/home/line.rs` |
| `panel.not_followed_live` | Changes are not followed live here | Изменения здесь не отслеживаются сами | Мұнда өзгерістер өздігінен бақыланбайды |  | `ade-ui/src/panel/changes/blind.rs` |
| `panel.not_on_this_mac` | Its content in git is not downloaded to this Mac | Содержимое из git не загружено на этот Mac | Git-тегі мазмұны бұл Mac-қа жүктелмеген |  | `ade-ui/src/panel/changes/file.rs` |
| `projects.files_stay` | The files on disk stay. | Файлы на диске останутся. | Дискідегі файлдар қалады. |  | `ade-ui/src/cockpit/farewell.rs` |
| `projects.its_sessions_and_their` | Its sessions and their history leave Usta. The copy from before the last update keeps them for up to 30 days, older copies go now. | Его сессии и их история уйдут из Usta. Копия перед последним обновлением хранит их не дольше 30 дней, старые копии удалятся сразу. | Сессиялары мен олардың тарихы Usta-дан кетеді. Соңғы жаңарту алдындағы көшірме оларды 30 күнге дейін сақтайды, ескілері қазір жойылады. | Сессиялары мен олардың тарихы Usta-дан кетеді. Соңғы жаңарту алдындағы көшірме оларды 30 күнге дейін сақтайды, ескілері қазір жойылады. Дискідегі файлдар қалады. | `ade-ui/src/projects.rs` |
| `projects.line_stays` | The line for it stays in .git/info/exclude. | Строка о нём останется в .git/info/exclude. | Ол туралы жол .git/info/exclude ішінде қалады. |  | `ade-ui/src/cockpit/farewell.rs` |
| `projects.settings_come_back` | The files on disk stay, and .claude/settings.local.json is again as it was before Usta. | Файлы на диске останутся, а .claude/settings.local.json станет таким, каким был до Usta. | Дискідегі файлдар қалады, ал .claude/settings.local.json Usta-ға дейінгі күйіне қайтады. |  | `ade-ui/src/cockpit/farewell.rs` |
| `projects.settings_go` | The files on disk stay, only .claude/settings.local.json goes: it held nothing but Usta's lines. | Файлы на диске останутся, удалится только .claude/settings.local.json: в нём были одни строки Usta. | Дискідегі файлдар қалады, тек .claude/settings.local.json жойылады: онда Usta жолдарынан басқа ештеңе болған жоқ. |  | `ade-ui/src/cockpit/farewell.rs` |
| `projects.settings_stay_as_they_are` | The files on disk stay, also .claude/settings.local.json with Usta's lines: it cannot be changed. | Файлы на диске останутся, и .claude/settings.local.json со строками Usta тоже: его нельзя изменить. | Дискідегі файлдар қалады, Usta жолдары бар .claude/settings.local.json да қалады: оны өзгерту мүмкін емес. |  | `ade-ui/src/cockpit/farewell.rs` |
| `projects.settings_written_anew` | The files on disk stay, and .claude/settings.local.json is written anew without Usta's lines. | Файлы на диске останутся, а .claude/settings.local.json будет записан заново без строк Usta. | Дискідегі файлдар қалады, ал .claude/settings.local.json Usta жолдарынсыз қайта жазылады. |  | `ade-ui/src/cockpit/farewell.rs` |
| `settings.desktop_through_the_window` | How much of the desktop shows through the window | Насколько рабочий стол виден сквозь окно | Жұмыс үстелі терезе арқылы қаншалықты көрінеді |  | `ade-ui/src/settings/looks.rs` |
| `settings.glass` | Glass | Стекло | Шыны |  | `ade-ui/src/settings/looks.rs` |
| `settings.glass_clear` | Clear | Прозрачное | Мөлдір |  | `ade-ui/src/settings/looks.rs` |
| `settings.glass_off` | Off | Выключено | Өшірулі |  | `ade-ui/src/settings/looks.rs` |
| `settings.glass_tinted` | Tinted | Тонированное | Күңгірт |  | `ade-ui/src/settings/looks.rs` |
| `settings.go` | { one = "{n} file goes: it held only Usta's lines.", other = "{n} files go: they held only Usta's lines." } | { one = "{n} файл удалится: в нём были только строки Usta.", few = "{n} файла удалятся: в них были только строки Usta.", many = "{n} файлов удалятся: в них были только строки Usta." } | {n} файл жойылады: онда тек Usta жолдары болған. |  | `ade-ui/src/cockpit/farewell.rs` |
| `settings.leaves` | Usta's lines leave .claude/settings.local.json, everything of yours stays. | Из .claude/settings.local.json уйдут строки Usta, всё ваше останется. | .claude/settings.local.json ішінен Usta қосқан жолдар кетеді, сіздікінің бәрі қалады. | .claude/settings.local.json ішінен Usta қосқан жолдар кетеді, сіздікінің бәрі қалады. Чат оларды қайтаруды ұсынады. | `ade-ui/src/cockpit/farewell.rs` |
| `settings.line_stays` | { one = "In {n} project the line for this file stays in .git/info/exclude.", other = "In {n} projects the line for this file stays in .git/info/exclude." } | { one = "В {n} проекте строка об этом файле останется в .git/info/exclude.", few = "В {n} проектах строка об этом файле останется в .git/info/exclude.", many = "В {n} проектах строка об этом файле останется в .git/info/exclude." } | {n} жобада осы файл туралы жол .git/info/exclude ішінде қалады. |  | `ade-ui/src/cockpit/farewell.rs` |
| `settings.lines_come_again` | Usta writes its lines again when Claude Code is started there. | Usta запишет свои строки снова, когда там запустят Claude Code. | Сол жерде Claude Code іске қосылғанда Usta өз жолдарын қайта жазады. |  | `ade-ui/src/cockpit/farewell.rs` |
| `settings.nothing_to_take_out` | No project has a line of Usta in its settings | Строк Usta нет в настройках ни одного проекта | Usta жолдары ешбір жобаның баптауларында жоқ |  | `ade-ui/src/settings/projects.rs` |
| `settings.stay_as_they_are` | { one = "{n} file cannot be changed and stays as it is.", other = "{n} files cannot be changed and stay as they are." } | { one = "{n} файл нельзя изменить, он останется как есть.", few = "{n} файла нельзя изменить, они останутся как есть.", many = "{n} файлов нельзя изменить, они останутся как есть." } | {n} файлды өзгерту мүмкін емес, ол сол күйінде қалады. |  | `ade-ui/src/cockpit/farewell.rs` |
| `settings.written_again` | Usta writes them again when Claude Code is started | Usta запишет их снова при запуске Claude Code | Claude Code іске қосылғанда Usta оларды қайта жазады |  | `ade-ui/src/settings/projects.rs` |
| `settings.written_anew` | { one = "{n} file is written anew, in Usta's layout.", other = "{n} files are written anew, in Usta's layout." } | { one = "{n} файл будет записан заново, в оформлении Usta.", few = "{n} файла будут записаны заново, в оформлении Usta.", many = "{n} файлов будут записаны заново, в оформлении Usta." } | {n} файл Usta пішімімен қайта жазылады. |  | `ade-ui/src/cockpit/farewell.rs` |
| `sidebar.settings_are_a_link` | Claude settings are a link | Настройки Claude лежат по ссылке | Claude баптаулары сілтеме арқылы тұр |  | `ade-ui/src/sidebar/menu.rs` |
| `taking.both_change` | Not merged: your commits and the new ones change the same place in {file}. The folder is as it was | Не объединено: ваши коммиты и новые меняют одно место в {file}. Папка осталась как была | Біріктірілмеді: сіздің коммиттеріңіз бен жаңалары {file} ішіндегі бір жерді өзгертеді. Қалта бұрынғыдай қалды |  | `ade-ui/src/cockpit/taking.rs` |
| `taking.join` | Merge | Объединить | Біріктіру |  | `ade-ui/src/cockpit/taking.rs` |
| `taking.own_commits` | { one = "Not brought in: the project folder has {n} commit of yours", other = "Not brought in: the project folder has {n} commits of yours" } | { one = "Не забрано: в папке проекта ваш {n} коммит", few = "Не забрано: в папке проекта ваши {n} коммита", many = "Не забрано: в папке проекта ваши {n} коммитов" } | Алынбады: жоба қалтасында сіздің {n} коммитіңіз бар |  | `ade-ui/src/cockpit/taking.rs` |
| `team.again_draft` | The agent {name} failed: {why}. Start it again with the same task. | Агент «{name}» не справился: {why}. Запусти его снова с той же задачей. | «{name}» агенті істей алмады: {why}. Оны сол тапсырмамен қайта іске қос. |  | `ade-ui/src/team/fell.rs` |
| `team.ask_again` | Ask to start again | Попросить запустить снова | Қайта іске қосуды сұрау |  | `ade-ui/src/team/fell.rs` |
| `team.nobody_starts_again` | Nobody will start it again by itself. You can ask the main agent to. | Сам его никто не перезапустит. Об этом можно попросить главного агента. | Оны өздігінен ешкім қайта іске қоспайды. Мұны негізгі агенттен сұрауға болады. |  | `ade-ui/src/team/words.rs` |
| `versions.glass` | A window of glass, three flat sheets | Окно из стекла, три плоских листа | Шыны терезе, үш жазық парақ |  | `ade-ui/src/about/versions.rs` |
| `versions.moves_softly` | Words and signs change without a jump | Слова и знаки меняются без скачка | Сөздер мен белгілер секірмей өзгереді |  | `ade-ui/src/about/versions.rs` |
| `versions.several_answers` | Several answers in a card, a commit can be stopped | Несколько ответов в карточке, коммит можно остановить | Карточкада бірнеше жауап, коммитті тоқтатуға болады |  | `ade-ui/src/about/versions.rs` |

## После 0.12.0, ещё не выпущено

| Ключ | English | Русский | Қазақша | Было в 0.8.0 | Где |
| - | - | - | - | - | - |
| `cockpit.changes_it_elsewhere` | Usta is already changing this repository elsewhere. Try again in a moment. | Usta уже меняет этот репозиторий в другом месте. Попробуйте ещё раз чуть позже. | Usta бұл репозиторийді басқа жерде өзгертіп жатыр. Сәлден кейін қайталап көріңіз. |  | `ade-ui/src/cockpit/agent.rs`<br>`ade-ui/src/cockpit/farewell.rs` |
| `cockpit.could_not_change` | Usta could not change {path}. Its lines there do nothing without Usta. | Usta не смогла изменить {path}. Её строки там ничего не делают без Usta. | Usta {path} файлын өзгерте алмады. Ондағы жолдары Usta-сыз ештеңе істемейді. |  | `ade-ui/src/cockpit/farewell.rs` |
| `home.branches` | Branches | Ветки | Тармақтар |  | `ade-ui/src/home/overview/branches.rs` |
| `home.branches_into` | Branches into {base} | Ветки в {base} | {base} тармағына баратын тармақтар |  | `ade-ui/src/home/overview/branches.rs` |
| `home.checks` | Checks | Проверки | Тексерулер |  | `ade-ui/src/home/overview/mod.rs` |
| `home.checks_told` | {passed} of {all} passed | прошло {passed} из {all} | {all} ішінен {passed} өтті |  | `ade-ui/src/home/overview/mod.rs` |
| `home.limits` | Limits | Лимиты | Лимиттер |  | `ade-ui/src/home/overview/mod.rs` |
| `home.overview` | Overview | Обзор | Шолу |  | `ade-ui/src/home/overview/mod.rs` |
| `home.spend` | Spend | Расход | Шығын |  | `ade-ui/src/home/overview/mod.rs` |
| `home.spent_by_these` | ≈ ${dollars} by these sessions | ≈ ${dollars} на эти сессии | Осы сессияларға ≈ ${dollars} |  | `ade-ui/src/home/overview/mod.rs` |
| `projects.copies_too` | Its working copies lose Usta's lines too. | Из его рабочих копий строки Usta тоже уйдут. | Оның жұмыс көшірмелерінен де Usta жолдары кетеді. |  | `ade-ui/src/cockpit/farewell.rs` |
| `queue.copies_in_use` | needs a free copy: all {copies} are held by tasks that have not ended | нужна свободная копия: все {copies} заняты задачами, которые ещё не закончились | бос көшірме керек: {copies} көшірменің бәрін әлі аяқталмаған тапсырмалар ұстап тұр |  | `ade-ui/src/queue/copies.rs` |
| `queue.copies_in_use_short` | { one = "the {copies} copy is in use", other = "all {copies} copies are in use" } | { one = "{copies} копия занята", few = "все {copies} копии заняты", many = "все {copies} копий заняты" } | {copies} көшірменің бәрі бос емес |  | `ade-ui/src/queue/copies.rs` |
| `queue.no_copy_yet` | needs a free copy: all {copies} are taken until you look at tasks that ended | нужна свободная копия: все {copies} заняты, пока вы не посмотрите законченные задачи | бос көшірме керек: аяқталған тапсырмаларды қарағаныңызша {copies} көшірменің бәрі бос емес |  | `ade-ui/src/queue/copies.rs` |
| `queue.no_copy_yet_short` | { one = "the {copies} copy is taken: look at ended tasks", other = "all {copies} copies taken: look at ended tasks" } | { one = "{copies} копия занята: см. законченные", few = "все {copies} копии заняты: см. законченные", many = "все {copies} копий заняты: см. законченные" } | {copies} көшірме бос емес: біткенін қараңыз |  | `ade-ui/src/queue/copies.rs` |
| `queue.no_space` | No copy of the project was free. | Не нашлось свободной копии проекта. | Жобаның бос көшірмесі табылмады. | Осы Mac-та орын қалмады. | `ade-ui/src/queue/words.rs` |
| `settings.folder_goes` | { one = "{n} empty .claude folder that Usta made goes.", other = "{n} empty .claude folders that Usta made go." } | { one = "{n} пустая папка .claude, которую создала Usta, удалится.", few = "{n} пустые папки .claude, которые создала Usta, удалятся.", many = "{n} пустых папок .claude, которые создала Usta, удалятся." } | Usta жасаған {n} бос .claude қалтасы жойылады. |  | `ade-ui/src/cockpit/farewell.rs` |
| `settings.in_copies` | { one = "In the working copies {n} more file loses Usta's lines.", other = "In the working copies {n} more files lose Usta's lines." } | { one = "В рабочих копиях строки Usta уйдут ещё из {n} файла.", few = "В рабочих копиях строки Usta уйдут ещё из {n} файлов.", many = "В рабочих копиях строки Usta уйдут ещё из {n} файлов." } | Жұмыс көшірмелерінде тағы {n} файлдан Usta жолдары кетеді. |  | `ade-ui/src/cockpit/farewell.rs` |
| `settings.line_goes` | { one = "In {n} project Usta's line leaves .git/info/exclude.", other = "In {n} projects Usta's line leaves .git/info/exclude." } | { one = "В {n} проекте строка Usta уйдёт из .git/info/exclude.", few = "В {n} проектах строка Usta уйдёт из .git/info/exclude.", many = "В {n} проектах строка Usta уйдёт из .git/info/exclude." } | {n} жобада Usta жолы .git/info/exclude ішінен кетеді. |  | `ade-ui/src/cockpit/farewell.rs` |
| `settings.not_its_copies` | { one = "{n} folder that git still lists as a working copy of a project is not one. Usta leaves it alone:", other = "{n} folders that git still lists as working copies of a project are not ones. Usta leaves them alone:" } | { one = "{n} папку git ещё числит рабочей копией проекта, но это не она. Usta её не тронет:", few = "{n} папки git ещё числит рабочими копиями проекта, но это не они. Usta их не тронет:", many = "{n} папок git ещё числит рабочими копиями проекта, но это не они. Usta их не тронет:" } | git әлі де жобаның жұмыс көшірмесі деп санайтын {n} қалта оның көшірмесі емес. Usta оларға тиіспейді: |  | `ade-ui/src/cockpit/farewell.rs` |
