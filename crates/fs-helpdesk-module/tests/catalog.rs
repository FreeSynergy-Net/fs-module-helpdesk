//! The catalog the crate carries is the sheet's catalog: the kind `HelpRequest` extends Task and keeps the musts of the joint cut.
use serde_json::Value;

fn catalog() -> Value {
    serde_json::from_str(fs_helpdesk_module::CATALOG).expect("the catalog is JSON")
}

fn kind(name: &str) -> Value {
    catalog()["kinds"]
        .as_array()
        .expect("kinds")
        .iter()
        .find(|k| k["kind"] == name)
        .unwrap_or_else(|| panic!("kind {name}"))
        .clone()
}

fn field(kind: &Value, name: &str) -> Value {
    kind["fields"]
        .as_array()
        .expect("fields")
        .iter()
        .find(|f| f["name"] == name)
        .unwrap_or_else(|| panic!("field {name}"))
        .clone()
}

#[test]
fn the_catalog_names_the_module_and_its_two_kinds() {
    let c = catalog();
    assert_eq!(c["module"], "helpdesk");
    let names: Vec<&str> = c["kinds"]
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
    assert_eq!(k["extends"], serde_json::json!(["Task"]));
    let absent: Vec<&str> = k["absent"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["function"].as_str().unwrap())
        .collect();
    assert_eq!(absent, ["assign", "unassign", "respond", "clone"]);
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
        assert_eq!(field(&k, name)["read_only"], true, "{name}");
    }
    let owned = serde_json::to_string(&k["owned"]).unwrap();
    assert!(owned.contains("context"), "{owned}");
}

#[test]
fn the_context_part_has_no_write_words_and_every_field_of_it_is_read_only() {
    let part = kind("help-contexts");
    assert!(part["sets"].as_array().is_none_or(Vec::is_empty));
    for f in part["fields"].as_array().unwrap() {
        assert_eq!(f["read_only"], true, "{}", f["name"]);
    }
}

#[test]
fn the_desk_changes_only_through_pass_on() {
    let c = catalog();
    let caps: Vec<&str> = c["commands"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x["capability"].as_str().unwrap())
        .collect();
    assert_eq!(caps, ["help-request.pass-on"]);
}

#[test]
fn the_crate_copy_is_the_generated_catalog() {
    let generated = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../catalog/commands.json"
    ))
    .expect("the generated catalog");
    assert_eq!(
        fs_helpdesk_module::CATALOG,
        generated,
        "run `fs-blueprint commands` and copy catalog/commands.json to crates/fs-helpdesk-module/data/"
    );
}
