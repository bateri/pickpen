// What `boot` tells a view: the command line's at the first, and what the picker holds from then on,
// for a view that begins again over a program that ran on.

use super::*;
use crate::args::{Parsed, parse};
use crate::input::Record;

fn run(args: &[&str]) -> Run {
    let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    match parse(&args) {
        Ok(Parsed::Run(run)) => run,
        other => panic!("{args:?} gave {other:?}"),
    }
}

/// Three rows of two columns, under the picker the command line of `run` makes.
fn picker(run: &Run) -> Picker {
    let mut picker = Picker::new(&run.query, None, run.fuzzy);
    picker.columns(vec!["NAME".into(), "CPU".into()], None);
    for (name, cpu) in [("api", "7"), ("web", "40"), ("worker", "12")] {
        let cells = vec![name.to_owned(), cpu.to_owned()];
        picker.record(Record {
            raw: cells.join(","),
            cells,
            value: None,
        });
    }
    picker
}

#[test]
fn the_first_view_is_told_the_command_line() {
    let run = run(&["--query", "w", "--sort", "CPU"]);
    let mut picker = picker(&run);
    let boot = boot_of(&mut picker, &run, true, "0");
    assert_eq!(boot["query"], "w");
    assert_eq!(boot["fuzzy"], false);
    assert_eq!(boot["order"], json!({ "column": 1, "descending": false }));
    assert_eq!(boot["summary"]["shown"], 2);
}

#[test]
fn a_view_that_begins_again_is_told_the_query_and_the_order_the_person_left() {
    let run = run(&["--query", "w", "--sort", "CPU"]);
    let mut picker = picker(&run);
    boot_of(&mut picker, &run, true, "0");
    // The person types other words, looks for them letter by letter and orders by the other column.
    picker.set_query("api");
    picker.set_fuzzy(true);
    let left = Order {
        column: 0,
        descending: true,
    };
    picker.set_order(Some(left));

    let again = boot_of(&mut picker, &run, false, "0");
    assert_eq!(again["query"], "api");
    assert_eq!(again["fuzzy"], true);
    assert_eq!(again["order"], json!({ "column": 0, "descending": true }));
    assert_eq!(again["summary"]["shown"], 1);
    // The picker is as the person left it: the command line's order is not put back.
    assert_eq!(picker.order, Some(left));
    assert_eq!(picker.query_text, "api");
}

#[test]
fn an_order_the_person_took_off_is_not_put_back_by_the_command_line() {
    let run = run(&["--sort", "CPU"]);
    let mut picker = picker(&run);
    boot_of(&mut picker, &run, true, "0");
    picker.set_order(None);

    let again = boot_of(&mut picker, &run, false, "0");
    assert!(again.get("order").is_none());
    assert_eq!(picker.order, None);
}

#[test]
fn a_column_the_command_line_names_wrongly_is_said_once() {
    let run = run(&["--sort", "MEMORY"]);
    let mut picker = picker(&run);
    let first = boot_of(&mut picker, &run, true, "0");
    assert!(first["sort_problem"].is_string());
    let again = boot_of(&mut picker, &run, false, "0");
    assert!(again.get("sort_problem").is_none());
}
