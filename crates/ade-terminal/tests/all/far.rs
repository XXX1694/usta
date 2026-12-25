use ade_terminal::{Command, GridSize, Scroll, SpawnOptions, Terminal};

fn lines(from: usize, to: usize) -> Vec<u8> {
    let all = (from..to).map(|line| format!("line {line}\r\n"));
    all.collect::<String>().into_bytes()
}

#[test]
fn who_reads_above_stays_there_when_the_whole_screen_comes_anew() {
    let size = GridSize::new(40, 5);
    let options = SpawnOptions::new(Command::new("/bin/sh", ["-c", "true"])).with_size(size);
    let (terminal, end, _events) = Terminal::far(options, |_| true);
    end.output(&lines(0, 50));
    terminal.scroll(Scroll::Lines(20));
    let read = terminal.screen_text();
    assert!(read.contains("line 27"), "{read}");
    assert!(!read.contains("line 49"), "{read}");
    end.shows(size, None, &lines(0, 60));
    assert_eq!(terminal.screen_text(), read);
    terminal.scroll(Scroll::Bottom);
    end.shows(size, None, &lines(0, 70));
    let last = terminal.screen_text();
    assert!(last.contains("line 69"), "{last}");
}
