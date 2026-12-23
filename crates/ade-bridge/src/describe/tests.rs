use serde_json::json;

use super::{first_line, output, said_line};

#[test]
fn what_a_tool_wrote_in_blocks_is_read_as_text() {
    let blocks =
        json!([{ "type": "text", "text": "## Done" }, { "type": "text", "text": "Two files." }]);
    let report = json!({ "status": "completed", "agentId": "a1", "content": blocks });
    assert_eq!(output(&report, 80), "## Done\n\nTwo files.");
    assert_eq!(output(&blocks, 80), "## Done\n\nTwo files.");
    let picture = json!([{ "type": "image" }]);
    assert_eq!(output(&picture, 80), picture.to_string());
}

#[test]
fn what_the_agent_said_is_summed_up_without_markdown_marks() {
    assert_eq!(said_line("## Summary\n\nDone.", 80), "Summary");
    assert_eq!(
        said_line("- renamed `Money` to **Amount**", 80),
        "renamed Money to Amount"
    );
    assert_eq!(said_line("```rust\nfn main() {}\n```", 80), "fn main() {}");
    assert_eq!(said_line("---\n> quoted words", 80), "quoted words");
}

#[test]
fn marks_that_are_not_markdown_stay_in_the_summary() {
    assert_eq!(said_line("#include is missing", 80), "#include is missing");
    assert_eq!(said_line("2 * 3 - 1 is 5", 80), "2 * 3 - 1 is 5");
    assert_eq!(
        said_line("-v prints the version", 80),
        "-v prints the version"
    );
}

#[test]
fn code_and_arithmetic_are_summed_up_as_they_were_written() {
    assert_eq!(
        said_line("```python\nprint(f\"**{name}**\")\n```", 80),
        "print(f\"**{name}**\")"
    );
    assert_eq!(said_line("```sh\n# install it\n```", 80), "# install it");
    assert_eq!(
        said_line("~~~\n# kept as it is\n~~~", 80),
        "# kept as it is"
    );
    assert_eq!(
        said_line("call f(**kwargs) with 2 ** 10", 80),
        "call f(**kwargs) with 2 ** 10"
    );
    assert_eq!(
        said_line("use `f(**kwargs)` here", 80),
        "use f(**kwargs) here"
    );
    assert_eq!(
        said_line("handlers[0](event) runs", 80),
        "handlers[0](event) runs"
    );
}

#[test]
fn a_link_is_summed_up_by_its_words() {
    assert_eq!(
        said_line(
            "See [the **payment** flow](https://example.com/pay) first.",
            80
        ),
        "See the payment flow first."
    );
    assert_eq!(
        said_line("Read [the notes](docs/notes.md).", 80),
        "Read the notes."
    );
}

#[test]
fn a_command_keeps_its_backticks_in_its_summary() {
    assert_eq!(first_line("echo `date`\nexit", 80), "echo `date`");
}
