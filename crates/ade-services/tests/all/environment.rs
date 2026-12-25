use std::fs;

use ade_core::Program;
use ade_services::Docker;

use crate::pretend::Says;
use crate::script::script;
use crate::support::Shop;

#[test]
fn docker_is_asked_with_what_the_terminal_of_the_person_knows() {
    let shop = Shop::open();
    let shell = shop.root.join("shell");
    script(
        &shell,
        "echo 'Good morning'\nDOCKER_CONTEXT=far\nDATA_DIR='two\nlines'\n\
         export DOCKER_CONTEXT DATA_DIR\n[ \"$1 $2 $3\" = '-l -i -c' ] && eval \"$4\"",
    );
    let told = shop.root.join("told");
    let says = format!(
        "printf '%s|%s|%s|%s' \"$DOCKER_CONTEXT\" \"$DATA_DIR\" \
         \"$COMPOSE_EXPERIMENTAL_GIT_REMOTE$COMPOSE_EXPERIMENTAL_OCI_REMOTE\" \"$PAGER\" > '{}'",
        told.display()
    );
    let tool = shop.docker().on(&["ps"], Says::does(&says)).ready();
    let docker = Docker::at(Program::at(tool));
    let docker = docker.as_in_the_terminal(&shell, &shop.root).unwrap();
    assert!(docker.containers().unwrap().is_empty());
    assert_eq!(fs::read_to_string(&told).unwrap(), "far|two\nlines|00|cat");
    assert!(
        !format!("{docker:?}").contains("two"),
        "it is not told to anybody"
    );

    script(&shell, "exit 3");
    let tool = shop.docker().on(&["ps"], Says::silent()).ready();
    let silent = Docker::at(Program::at(tool)).as_in_the_terminal(&shell, &shop.root);
    assert!(silent.is_err(), "nothing is guessed");
}
