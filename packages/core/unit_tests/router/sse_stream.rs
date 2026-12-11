use crate::{
    adapters::HttpValue,
    router::sse_stream::{MessageEvent, SseStream},
};
#[test]
fn multiline_and_comment_id_generation() {
    let mut stream = SseStream::new();
    let comment = MessageEvent {
        comment: Some("heartbeat\r\nalive".into()),
        ..Default::default()
    };
    assert_eq!(
        stream.writeMessage(&comment).unwrap(),
        ": heartbeat\n: alive\n\n"
    );
    let event = MessageEvent {
        r#type: Some("new\nid: evil".into()),
        retry: Some(0),
        data: Some(HttpValue::from("hello\rworld")),
        ..Default::default()
    };
    assert_eq!(
        stream.writeMessage(&event).unwrap(),
        "event: newid: evil\nid: 1\nretry: 0\ndata: hello\ndata: world\n\n"
    );
    assert!(event.id.is_none());
    assert!(stream.writeMessage(&event).unwrap().contains("id: 2\n"));
}
