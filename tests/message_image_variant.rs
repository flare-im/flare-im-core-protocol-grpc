use flare_im_core_protocol_grpc::{FILE_DESCRIPTOR_SET, media::MessageImageVariantRequest};
use prost::Message;
use prost_types::{FileDescriptorSet, field_options::JsType};

#[test]
fn variants_are_user_only_and_keep_message_sequence_precision() {
    let set = FileDescriptorSet::decode(FILE_DESCRIPTOR_SET).unwrap();
    let file = set
        .file
        .iter()
        .find(|f| f.service.iter().any(|s| s.name() == "MediaUserService"))
        .unwrap();
    for rpc in ["ResolveMessageImageVariant", "PrepareMessageImageVariant"] {
        let services: Vec<_> = file
            .service
            .iter()
            .filter(|s| s.method.iter().any(|m| m.name() == rpc))
            .map(|s| s.name())
            .collect();
        assert_eq!(services, ["MediaUserService"]);
    }
    let fields = &file
        .message_type
        .iter()
        .find(|m| m.name() == "MessageImageVariantRequest")
        .unwrap()
        .field;
    assert_eq!(
        fields.iter().map(|f| f.name()).collect::<Vec<_>>(),
        ["file_id", "conversation_id", "message_seq", "profile"]
    );
    assert_eq!(
        fields[2].options.as_ref().unwrap().jstype(),
        JsType::JsString
    );
    let input = MessageImageVariantRequest {
        message_seq: i64::MAX - 1,
        ..Default::default()
    };
    assert_eq!(
        MessageImageVariantRequest::decode(input.encode_to_vec().as_slice()).unwrap(),
        input
    );
}
