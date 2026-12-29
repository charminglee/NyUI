use super::*;

#[test]
fn duplicate_closes_its_own_handle_and_drop_allows_reacquisition() {
    let name = format!("Local\\NyUI.实例.{}", std::process::id());
    let InstanceAcquire::Primary(guard) = acquire_single_instance(&name).unwrap() else {
        panic!("首次获取锁失败");
    };
    assert!(matches!(
        acquire_single_instance(&name).unwrap(),
        InstanceAcquire::AlreadyRunning
    ));
    let other = acquire_single_instance(&format!("{name}.other")).unwrap();
    assert!(matches!(other, InstanceAcquire::Primary(_)));
    drop(guard);
    assert!(matches!(
        acquire_single_instance(&name).unwrap(),
        InstanceAcquire::Primary(_)
    ));
}

#[test]
fn invalid_names_never_match_unrelated_windows_or_locks() {
    for name in ["", "x\0y"] {
        assert_eq!(
            acquire_single_instance(name).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
        assert!(!wake_existing(name, Some(name)));
    }
    assert!(!wake_existing(
        &format!("NyUI.not-running.{}", std::process::id()),
        None
    ));
}
