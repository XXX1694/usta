use std::fs;

use crate::pretend::Says;
use crate::support::{Shop, at};

const ASKS: [&str; 8] = [
    "compose",
    "-p",
    "usta-apart",
    "--profile",
    "*",
    "config",
    "--format",
    "json",
];
const CONFIG: &str = r#"{"name":"usta-apart","services":{},"volumes":{
"cache":{"name":"usta-apart_cache"},
"ledger":{"name":"ledger","external":true},
"pgdata":{"name":"harbor_pgdata"},
"scoped":{"name":"usta-apart-files"}}}"#;

#[test]
fn a_volume_with_a_name_of_its_own_is_met_by_every_copy_and_the_others_are_not() {
    let shop = Shop::open();
    let docker = at(shop.docker().on(&ASKS, Says::printed(CONFIG)));
    let met = docker.volumes_met_in(&shop.root).unwrap();
    let names: Vec<&str> = met.iter().map(|met| met.name.as_str()).collect();
    assert_eq!(names, ["harbor_pgdata", "ledger"]);
    fs::remove_file(shop.root.join("compose.yaml")).unwrap();
    assert_eq!(docker.volumes_met_in(&shop.root).unwrap(), []);
    assert_eq!(shop.pretend.lines().len(), 1);
}
