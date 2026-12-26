use std::path::PathBuf;
use std::time::Duration;

use anyhow::{Context as _, Result, bail};

use super::film::{Crop, Film};

const RATE: u32 = 60;
const RATES: std::ops::RangeInclusive<u32> = 1..=120;
const FILM: &str = ".mp4";

pub enum Order {
    Wait(Duration),
    Rest(Duration),
    Start(Film),
    Stop,
    Next(usize),
    Repeat(usize, String),
    Type { delay: Duration, text: String },
    Carry(Carry),
    Kit(String),
    Quit,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Carry {
    Over(f32, f32, Vec<PathBuf>),
    Gift(f32, f32, String, PathBuf),
    LetGo,
    Away,
}

pub fn orders(script: &str) -> Result<Vec<(String, Order)>> {
    script
        .lines()
        .map(str::trim)
        .enumerate()
        .filter(|(_, line)| !line.is_empty() && !line.starts_with('#'))
        .map(|(number, line)| {
            let order = order(line).with_context(|| format!("line {}: {line}", number + 1))?;
            Ok((line.to_owned(), order))
        })
        .collect()
}

fn order(line: &str) -> Result<Order> {
    let (verb, rest) = line.split_once(' ').unwrap_or((line, ""));
    let rest = rest.trim();
    Ok(match verb {
        "wait" => Order::Wait(millis(rest)?),
        "rest" => Order::Rest(millis(rest)?),
        "next" if rest.is_empty() => Order::Next(1),
        "next" => Order::Next(rest.parse().context("`next` takes a number")?),
        "record" if rest == "stop" => Order::Stop,
        "record" => Order::Start(film(rest)?),
        "repeat" => {
            let (count, line) = rest
                .split_once(' ')
                .context("`repeat` takes a number and a command")?;
            let count = count.parse().context("`repeat` takes a number first")?;
            Order::Repeat(count, line.trim().to_owned())
        }
        "type" => match rest.strip_prefix("delay=") {
            Some(slow) => {
                let (delay, text) = slow.split_once(' ').context("nothing to type")?;
                Order::Type {
                    delay: millis(delay)?,
                    text: text.to_owned(),
                }
            }
            None => Order::Kit(line.to_owned()),
        },
        "drag" if rest.contains("duration=") => {
            bail!("a slow drag is `down`, `move` with `wait` between, then `up`")
        }
        "carry" => Order::Carry(carry(rest)?),
        "quit" => Order::Quit,
        _ => Order::Kit(line.to_owned()),
    })
}

fn millis(text: &str) -> Result<Duration> {
    let millis: f64 = text.parse().context("a number of milliseconds is needed")?;
    Duration::try_from_secs_f64(millis / 1_000.0).context("a time that has passed")
}

fn carry(rest: &str) -> Result<Carry> {
    match rest {
        "drop" => return Ok(Carry::LetGo),
        "away" => return Ok(Carry::Away),
        _ => {}
    }
    if let Some(gift) = rest.strip_prefix("gift ") {
        let words: Vec<&str> = gift.splitn(4, ' ').collect();
        let [x, y, kind, file] = words.as_slice() else {
            bail!("`carry gift <x> <y> <type> <file>`");
        };
        return Ok(Carry::Gift(
            x.parse()?,
            y.parse()?,
            (*kind).to_owned(),
            PathBuf::from(file),
        ));
    }
    let mut words = rest.splitn(3, ' ');
    let mut side = || -> Result<f32> {
        let word = words.next().unwrap_or_default();
        word.parse()
            .context("`carry <x> <y> [file|file]`, `carry drop` or `carry away`")
    };
    let (x, y) = (side()?, side()?);
    let files = words.next().unwrap_or_default().split('|');
    let files = files.filter(|file| !file.is_empty()).map(PathBuf::from);
    Ok(Carry::Over(x, y, files.collect()))
}

fn film(rest: &str) -> Result<Film> {
    let mut words = rest.split_whitespace();
    let (Some("start"), Some(file)) = (words.next(), words.next()) else {
        bail!("`record start <file.mp4> [fps=60] [crop=x,y,width,height]` or `record stop`");
    };
    if !file.ends_with(FILM) {
        bail!("a recording is an {FILM} file");
    }
    let (mut rate, mut crop) = (RATE, None);
    for word in words {
        match word.split_once('=') {
            Some(("fps", given)) => {
                rate = given.parse().context("fps is a number")?;
                if !RATES.contains(&rate) {
                    bail!("fps is from {} to {}", RATES.start(), RATES.end());
                }
            }
            Some(("crop", given)) => crop = Some(cut(given)?),
            _ => bail!("unknown option {word}"),
        }
    }
    Ok(Film::new(PathBuf::from(file), rate, crop))
}

fn cut(given: &str) -> Result<Crop> {
    let numbers: Vec<f32> = given
        .split(',')
        .map(|number| number.trim().parse().context("crop is x,y,width,height"))
        .collect::<Result<_>>()?;
    let &[left, top, width, height] = numbers.as_slice() else {
        bail!("crop is x,y,width,height in points");
    };
    if left < 0.0 || top < 0.0 || width < 2.0 || height < 2.0 {
        bail!("crop has to lie inside the window");
    }
    Ok(Crop {
        left,
        top,
        width,
        height,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_script_mixes_its_own_marks_with_the_commands_of_the_kit() -> Result<()> {
        let told = orders(
            "# opening\nwait 1500\nrecord start row.mp4 crop=264,52,696,600\nnext\n\nrepeat 30 scroll id:session-timeline 0 -20\ntype delay=40 Да, всё так\nclick id:composer\nrecord stop\nquit\n",
        )?;
        let orders: Vec<&Order> = told.iter().map(|(_, order)| order).collect();
        assert!(matches!(orders[0], Order::Wait(span) if span.as_millis() == 1_500));
        let Order::Start(film) = orders[1] else {
            bail!("the mark of a recording was not read");
        };
        assert_eq!(film.rate(), 60);
        assert!(matches!(orders[2], Order::Next(1)));
        assert!(
            matches!(orders[3], Order::Repeat(30, line) if line == "scroll id:session-timeline 0 -20")
        );
        assert!(matches!(orders[4], Order::Type { text, .. } if text == "Да, всё так"));
        assert!(matches!(orders[5], Order::Kit(line) if line == "click id:composer"));
        assert!(matches!(orders[6], Order::Stop));
        assert!(matches!(orders[7], Order::Quit));
        Ok(())
    }

    #[test]
    fn a_file_is_carried_over_and_dropped() -> Result<()> {
        let over = carry("10 20.5 /a/my shot.png|/b.pdf")?;
        let files = vec!["/a/my shot.png".into(), "/b.pdf".into()];
        assert_eq!(over, Carry::Over(10.0, 20.5, files));
        assert_eq!(carry("10 20")?, Carry::Over(10.0, 20.0, Vec::new()));
        assert_eq!(carry("drop")?, Carry::LetGo);
        assert!(carry("there").is_err());
        Ok(())
    }

    #[test]
    fn a_wrong_line_is_named_before_anything_runs() {
        for line in [
            "wait soon",
            "wait -5",
            "record start row.gif",
            "record start row.mp4 fps=0",
            "record start row.mp4 crop=1,2,3",
            "record begin",
            "repeat 5",
            "drag 1 1 9 9 duration=300",
        ] {
            let refused = orders(&format!("wait 10\n{line}")).err();
            let said = refused.map(|error| error.to_string()).unwrap_or_default();
            assert!(said.starts_with("line 2: "), "{line}: {said}");
        }
    }
}
