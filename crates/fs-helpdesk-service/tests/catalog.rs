//! The sheet of the module (`sheet/commands.toml`) is the source: the kind `HelpRequest` extends Task and keeps the musts of the joint cut.
//!
//! Pattern: Test Kit over data: the sheet is read as TOML, nothing generated is committed.

use std::path::Path;

fn sheet() -> toml::Table {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../sheet/commands.toml");
    std::fs::read_to_string(path)
        .expect("the sheet is there")
        .parse()
        .expect("the sheet is TOML")
}

fn kind(name: &str) -> toml::Table {
    sheet()["kinds"]
        .as_array()
        .expect("kinds")
        .iter()
        .find(|k| k["kind"].as_str() == Some(name))
        .unwrap_or_else(|| panic!("kind {name}"))
        .as_table()
        .expect("table")
        .clone()
}

fn field(kind: &toml::Table, name: &str) -> toml::Table {
    kind["field"]
        .as_array()
        .expect("fields")
        .iter()
        .find(|f| f["name"].as_str() == Some(name))
        .unwrap_or_else(|| panic!("field {name}"))
        .as_table()
        .expect("table")
        .clone()
}

fn command(capability: &str) -> toml::Table {
    sheet()["commands"]
        .as_array()
        .expect("commands")
        .iter()
        .find(|c| c["capability"].as_str() == Some(capability))
        .unwrap_or_else(|| panic!("{capability}"))
        .as_table()
        .expect("table")
        .clone()
}

#[test]
fn the_sheet_names_the_module_and_its_two_kinds() {
    let sheet = sheet();
    assert_eq!(sheet["module"].as_str(), Some("helpdesk"));
    let names: Vec<&str> = sheet["kinds"]
        .as_array()
        .unwrap()
        .iter()
        .map(|k| k["kind"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["help-requests", "help-contexts"]);
}

#[test]
fn a_help_request_is_a_kind_of_task_and_help_is_taken_not_handed_out() {
    let k = kind("help-requests");
    let extends: Vec<&str> = k["extends"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e.as_str().unwrap())
        .collect();
    assert_eq!(extends, ["Task"]);
    let absent: Vec<&str> = k["absent"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["function"].as_str().unwrap())
        .collect();
    assert_eq!(
        absent,
        ["assign", "unassign", "respond", "clone", "create"],
        "no generic create: asker and context would be forgeable"
    );
}

#[test]
fn asker_conversation_origin_desk_and_context_are_never_free_params() {
    let k = kind("help-requests");
    for name in [
        "asker",
        "conversation",
        "origin",
        "originRef",
        "desk",
        "context",
    ] {
        assert_eq!(field(&k, name)["read_only"].as_bool(), Some(true), "{name}");
    }
    assert_eq!(field(&k, "context")["owned"].as_bool(), Some(true));
}

#[test]
fn the_context_part_has_no_write_words_and_every_field_of_it_is_read_only() {
    let part = kind("help-contexts");
    assert!(part["sets"].as_array().is_none_or(Vec::is_empty));
    for f in part["field"].as_array().unwrap() {
        assert_eq!(f["read_only"].as_bool(), Some(true), "{}", f["name"]);
    }
}

#[test]
fn a_request_is_opened_only_by_the_human_only_open_word_and_passing_on_needs_the_revision() {
    let open = command("help-request.open");
    assert_eq!(open["human_only"].as_bool(), Some(true));
    let params: Vec<&str> = open["params"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["path"].as_str().unwrap())
        .collect();
    assert!(
        !params.contains(&"asker"),
        "the asker is the door-stamped initiator, never a param"
    );
    assert_eq!(
        command("help-request.pass-on")["expect"].as_str(),
        Some("required")
    );
}

#[test]
fn only_the_two_natives_write_what_the_sheet_keeps_read_only() {
    let sheet = sheet();
    let caps: Vec<&str> = sheet["commands"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["capability"].as_str().unwrap())
        .collect();
    assert_eq!(caps, ["help-request.pass-on", "help-request.open"]);
}
