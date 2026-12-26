use super::*;

#[test]
fn a_big_base_is_not_copied_and_the_new_work_does_not_see_the_old_data() {
    let shop = Shop::open();
    fs::write(shop.root.join(".env"), ENV).unwrap();
    let copy = copy_of(&shop, "slot-1");
    let gives =
        |docker, work| Bases::of(&shop.root, Some(docker), vec![harbor()]).gives(&copy, work);
    let too_big = |given: &ade_services::Given| {
        let [Trouble::IsTooBig { name, size, most }] = &given.troubles[..] else {
            panic!("{given:?}");
        };
        assert_eq!((name.as_str(), *size), ("harbor_dev", BIG));
        assert!(most < size);
    };
    let big = |shop| server(shop, BIG, "echo made");
    let given = gives(big(&shop), of("task/one"));
    too_big(&given);
    assert_eq!(
        (given.names.len(), verbs(&shop)),
        (0, vec!["look".to_owned()])
    );

    gives(working(&shop), of("task/one"));
    let kept = gives(big(&shop), of("task/one"));
    assert_eq!((kept.names.len(), kept.troubles.len()), (1, 0), "it stands");
    too_big(&gives(big(&shop), of("task/two")));
    assert_eq!(verbs(&shop).last().unwrap(), "drop");
    assert!(!shop.root.join("stands/harbor_dev_copy_1").exists());
}

#[test]
fn a_base_whose_making_was_not_finished_is_ours_to_make_anew_and_to_drop() {
    let shop = Shop::open();
    fs::write(shop.root.join(".env"), ENV).unwrap();
    let copy = copy_of(&shop, "slot-1");
    let own = shop.root.join("stands/harbor_dev_copy_1");
    let gives =
        |docker| Bases::of(&shop.root, Some(docker), vec![harbor()]).gives(&copy, of("one"));
    let broken = |shop| server(shop, SMALL, "echo 'it takes too long' >&2; exit 1");
    let given = gives(broken(&shop));
    assert!(
        matches!(&given.troubles[..], [Trouble::Said { .. }]),
        "{given:?}"
    );
    assert_eq!((given.names.len(), own.exists()), (0, true));
    let given = gives(working(&shop));
    assert_eq!((given.names.len(), given.troubles), (1, Vec::new()));
    assert_eq!(
        verbs(&shop),
        ["look", "make", "look", "make"],
        "not half of it"
    );

    gives(broken(&shop));
    let other = copy_of(&shop, "slot-2");
    Bases::of(&shop.root, Some(broken(&shop)), vec![harbor()]).gives(&other, of("two"));
    fs::remove_dir(&other).unwrap();
    let folder = shop.root.join("copies");
    assert_eq!(
        given_in(&shop.root, &folder),
        ["harbor_dev_copy_1", "harbor_dev_copy_2"]
    );
    let bases = Bases::of(&shop.root, Some(working(&shop)), vec![harbor()]);
    bases.takes_back_from_the_gone(&folder);
    assert!(!shop.root.join("stands/harbor_dev_copy_2").exists());
}

#[test]
fn a_base_taken_off_the_list_goes_with_its_copy() {
    let shop = Shop::open();
    fs::write(shop.root.join(".env"), ENV).unwrap();
    let copy = copy_of(&shop, "slot-1");
    let gives = |list| Bases::of(&shop.root, Some(working(&shop)), list).gives(&copy, of("one"));
    gives(vec![harbor()]);
    let file = vec![Base::File {
        path: "dev.sqlite3".to_owned(),
    }];
    let given = gives(file.clone());
    assert_eq!(given.names, [""; 0]);
    assert_eq!(
        given_in(&shop.root, &shop.root.join("copies")),
        ["harbor_dev_copy_1"]
    );
    fs::remove_dir(&copy).unwrap();
    let bases = Bases::of(&shop.root, Some(working(&shop)), file);
    bases.takes_back_from_the_gone(&shop.root.join("copies"));
    assert_eq!(verbs(&shop).last().unwrap(), "drop");
    assert_eq!(record_of(&shop, "slot-1"), "");
}

#[test]
fn the_base_of_a_copy_that_is_gone_is_dropped_and_only_that() {
    let shop = Shop::open();
    fs::write(shop.root.join(".env"), ENV).unwrap();
    let (gone, stays) = (copy_of(&shop, "slot-1"), copy_of(&shop, "slot-2"));
    let bases = Bases::of(&shop.root, Some(working(&shop)), vec![harbor()]);
    for copy in [&gone, &stays] {
        assert_eq!(bases.gives(copy, of("one")).names.len(), 1);
    }
    fs::remove_dir(&gone).unwrap();
    let folder = shop.root.join("copies");
    let sleeping = Bases::of(&shop.root, None, vec![harbor()]);
    sleeping.takes_back_from_the_gone(&folder);
    assert!(
        folder.join("slot-1.base.json").exists(),
        "without Docker it waits"
    );
    bases.takes_back_from_the_gone(&folder);
    let dropped = asked(&shop).pop().unwrap();
    assert_eq!(dropped[..3], ["drop", "harbor_dev", "harbor_dev_copy_1"]);
    assert!(!folder.join("slot-1.base.json").exists());
    assert!(folder.join("slot-2.base.json").exists());
    let off = |docker| Bases::of(&shop.root, docker, Vec::new()).gives(&stays, of("one"));
    assert_eq!(off(None).env, []);
    let env = ade_services::env_of_a_copy(&stays).unwrap();
    assert!(env.is_empty(), "its checks go where its agent goes");
    assert!(folder.join("slot-2.base.json").exists(), "Docker is silent");
    off(Some(working(&shop)));
    assert!(!folder.join("slot-2.base.json").exists(), "turned off");
}
