use crate::{
    helpers::http_adapter_host::HttpAdapterHost,
    unit_tests::support::executor::{assert_pending, block_on},
};
use std::sync::{Arc, Barrier, mpsc};

#[test]
fn adapter_init_replays_and_replacement_preserves_latest_adapter() {
    let host = HttpAdapterHost::new();
    assert!(host.httpAdapter().is_none());
    assert_pending(host.init_async());
    let before = host.init_events();
    host.set_httpAdapter(Arc::new(42usize));
    assert_eq!(before.try_recv(), Ok(()));
    block_on(host.init_async());
    assert_eq!(host.init_events().try_recv(), Ok(()));
    host.set_httpAdapter(Arc::new(7usize));
    assert_eq!(*host.httpAdapter().unwrap().downcast::<usize>().unwrap(), 7);
}

#[test]
fn listening_event_is_one_shot_not_replayed() {
    let host = HttpAdapterHost::new();
    assert!(!host.listening());
    host.set_listening(false);
    assert_pending(host.listen_async());
    let waiting = host.listen_async();
    let receiver = host.listen_events();
    host.set_listening(true);
    assert!(host.listening());
    assert!(block_on(waiting));
    assert_eq!(receiver.try_recv(), Ok(()));
    assert!(!block_on(host.listen_async()));
    assert_eq!(
        host.listen_events().try_recv(),
        Err(mpsc::TryRecvError::Disconnected)
    );
    host.set_listening(false);
    host.set_listening(true);
    assert!(!block_on(host.listen_async()));
}

#[test]
fn async_host_events_wake_all_eight_os_threads() {
    let host = Arc::new(HttpAdapterHost::new());
    let ready = Arc::new(Barrier::new(9));
    std::thread::scope(|scope| {
        for _ in 0..8 {
            let host = host.clone();
            let ready = ready.clone();
            scope.spawn(move || {
                let listening = host.listen_async();
                ready.wait();
                block_on(host.init_async());
                assert!(block_on(listening));
            });
        }
        ready.wait();
        host.set_httpAdapter(Arc::new(1usize));
        host.set_listening(true);
    });
}
