use std::fmt::Write as _;

pub fn paragraph(number: usize) -> String {
    format!(
        "Разблокировка по отпечатку {number} проверяет ключ в связке, и только потом открывает счёт. \
         Если ключ сменился, приложение просит код ещё раз, а прежний ключ `biometric_key_{number}` \
         стирает. **Ничего** не уходит в сеть, пока человек не подтвердил вход, даже строка журнала.\n\n"
    )
}

fn table(rows: usize) -> String {
    let head = "| Файл | Было | Стало | Что изменилось |\n| - | - | - | - |\n";
    let rows = (0..rows).map(|row| {
        format!(
            "| `lib/unlock_{row}.dart` | {row} мс | {} мс | проверка ключа вынесена |\n",
            row * 3
        )
    });
    format!("{head}{}\n", rows.collect::<String>())
}

fn code(lines: usize) -> String {
    let lines = (0..lines).map(|line| format!("    let step_{line} = unlock(key, {line})?;\n"));
    format!(
        "```rust\nfn unlock_all(key: &Key) -> Result<()> {{\n{}}}\n```\n\n",
        lines.collect::<String>()
    )
}

pub fn diagram(number: usize, nodes: usize) -> String {
    let mut told = String::from("```mermaid\nflowchart TD\n");
    for node in 1..nodes {
        let _ = writeln!(
            told,
            "  N{}[Шаг {number}.{}] --> N{node}[Шаг {number}.{node}]",
            node / 2,
            node / 2
        );
    }
    told + "```\n\n"
}

pub fn answer(number: usize) -> String {
    let mut told = format!("## Ответ {number}\n\n{}", paragraph(number));
    if number.is_multiple_of(4) {
        return told;
    }
    told +=
        "- ключ лежит в связке\n- код спрашивается один раз\n  - и второй, если ключ сменился\n\n";
    told += &table(3 + number % 5);
    if number % 4 >= 2 {
        told += &code(8 + number);
        told += &(0..4)
            .map(|at| paragraph(number * 10 + at))
            .collect::<String>();
        told += "![Снимок экрана](https://example.com/unlock.png)\n\n";
    }
    if number % 4 == 3 {
        told += &diagram(number, 4);
        told += "### Почему так\n\n";
        told += &(0..12)
            .map(|at| paragraph(number * 100 + at))
            .collect::<String>();
        told += "1. собрать\n2. проверить\n3. выпустить\n";
    }
    told
}
