const HEAVIEST: usize = 2 * 1024 * 1024;
pub const ROWS: usize = 2_000;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Table {
    pub names: Vec<String>,
    pub rows: Vec<Vec<String>>,
    comma_is_a_point: bool,
}

pub fn read(text: &str) -> Result<Table, String> {
    if text.len() > HEAVIEST {
        return Err("The file is over 2 MB.".to_owned());
    }
    let text = text.trim_start_matches('\u{feff}');
    let first = text.lines().next().unwrap_or_default();
    let mark = ['\t', ';', ',']
        .into_iter()
        .max_by_key(|mark| first.matches(*mark).count())
        .unwrap_or(',');
    let mut rows = split(text, mark).into_iter();
    let names: Vec<String> = rows
        .next()
        .unwrap_or_default()
        .into_iter()
        .map(|name| name.trim().to_owned())
        .collect();
    if names.iter().all(String::is_empty) {
        return Err("The file has no header line.".to_owned());
    }
    let rows: Vec<Vec<String>> = rows
        .filter(|row| row.iter().any(|cell| !cell.trim().is_empty()))
        .collect();
    if rows.is_empty() {
        return Err("The file has no rows under its header.".to_owned());
    }
    if rows.len() > ROWS {
        return Err(format!(
            "The file has {} rows and a chart takes {ROWS}: sum them up first.",
            rows.len()
        ));
    }
    Ok(Table {
        names,
        rows,
        comma_is_a_point: mark != ',',
    })
}

fn split(text: &str, mark: char) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut cell = String::new();
    let mut in_quotes = false;
    let mut letters = text.chars().peekable();
    while let Some(letter) = letters.next() {
        match letter {
            '"' if in_quotes && letters.peek() == Some(&'"') => {
                cell.push('"');
                letters.next();
            }
            '"' if in_quotes || cell.is_empty() => in_quotes = !in_quotes,
            '\r' if !in_quotes => {}
            '\n' if !in_quotes => {
                row.push(std::mem::take(&mut cell));
                rows.push(std::mem::take(&mut row));
            }
            _ if letter == mark && !in_quotes => row.push(std::mem::take(&mut cell)),
            _ => cell.push(letter),
        }
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        rows.push(row);
    }
    rows
}

impl Table {
    pub fn column(&self, name: &str) -> Result<usize, String> {
        let wanted = name.trim().to_lowercase();
        let found = self
            .names
            .iter()
            .position(|known| known.to_lowercase() == wanted);
        found.ok_or_else(|| {
            format!(
                "The file has no column “{name}”. It has: {}.",
                self.names.join(", ")
            )
        })
    }

    pub fn words(&self, column: usize) -> Vec<String> {
        let cell = |row: &Vec<String>| row.get(column).map_or("", String::as_str).trim().to_owned();
        self.rows.iter().map(cell).collect()
    }

    pub fn numbers(&self, column: usize) -> Vec<Option<f64>> {
        self.words(column)
            .iter()
            .map(|text| number(text, self.comma_is_a_point))
            .collect()
    }

    pub fn is_numeric(&self, column: usize) -> bool {
        let found = self.numbers(column);
        let known = found.iter().flatten().count();
        known > 0 && known * 2 >= found.len()
    }
}

pub fn number(text: &str, comma_is_a_point: bool) -> Option<f64> {
    let mut bare: String = text
        .trim()
        .chars()
        .filter(|it| !it.is_whitespace() && !"$€£₸₽%_'".contains(*it))
        .collect();
    bare = bare.replace('−', "-");
    if comma_is_a_point && bare.matches(',').count() == 1 && !bare.contains('.') {
        bare = bare.replace(',', ".");
    } else {
        bare = bare.replace(',', "");
    }
    bare.parse().ok().filter(|value: &f64| value.is_finite())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_table_is_read_with_its_quotes_and_its_marks() {
        let table = read(
            "day,\"lines, all\",note\n2026-12-01,\"1,204\",\"a \"\"b\"\"\"\n2026-12-02,980,\n\n",
        )
        .unwrap();
        assert_eq!(table.names, ["day", "lines, all", "note"]);
        assert_eq!(table.numbers(1), [Some(1204.0), Some(980.0)]);
        assert_eq!(table.words(2), ["a \"b\"", ""]);
        let russian = read("День;Время\r\n1;2,5\r\n2;3,75\r\n").unwrap();
        assert_eq!(
            russian.numbers(russian.column("время").unwrap()),
            [Some(2.5), Some(3.75)]
        );
        assert!(russian.column("Цена").unwrap_err().contains("День, Время"));
    }

    #[test]
    fn a_table_without_rows_says_so() {
        assert!(read("").is_err());
        assert!(read("a,b\n").unwrap_err().contains("no rows"));
        let long = format!("a\n{}", "1\n".repeat(ROWS + 1));
        assert!(read(&long).unwrap_err().contains("sum them up"));
    }
}
