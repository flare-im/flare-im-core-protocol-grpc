use flare_im_core_protocol::common::{
    ImageContent, MessageRetentionLifecycle, MessageRetentionState,
};
use flare_im_core_protocol_grpc::capability::HookMessageDraft;
use flare_im_core_protocol_grpc::message::{ConsumeMessageRequest, ConsumeMessageResponse};
use prost::Message;

#[test]
fn transient_content_is_opt_in_on_the_hook_wire() {
    let mut draft = HookMessageDraft::decode(&[][..]).unwrap();
    assert!(!draft.transient_content);
    draft.transient_content = true;
    let bytes = draft.encode_to_vec();
    assert_eq!(bytes, [11 << 3, 1]);
    assert!(
        HookMessageDraft::decode(bytes.as_slice())
            .unwrap()
            .transient_content
    );
}

#[test]
fn retained_image_and_single_use_response_roundtrip_without_media_references() {
    let image = ImageContent {
        inline_content: vec![0xff, 0xd8, 0xff, 0, 0x80],
        ..Default::default()
    };
    let decoded = ImageContent::decode(image.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded, image);
    assert!(decoded.source.is_none() && decoded.thumbnail.is_none());
    let request = ConsumeMessageRequest {
        conversation_id: "c1".into(),
        message_id: "m1".into(),
    };
    assert_eq!(
        ConsumeMessageRequest::decode(request.encode_to_vec().as_slice()).unwrap(),
        request
    );
    let response = ConsumeMessageResponse {
        content: decoded.inline_content,
        state: Some(MessageRetentionState {
            lifecycle: MessageRetentionLifecycle::Scheduled.into(),
            first_triggered_at: Some(1_900_000_000_000),
            expire_at: Some(1_900_000_010_000),
            ..Default::default()
        }),
        server_time_ms: 1_900_000_000_001,
    };
    assert_eq!(
        ConsumeMessageResponse::decode(response.encode_to_vec().as_slice()).unwrap(),
        response
    );
}
