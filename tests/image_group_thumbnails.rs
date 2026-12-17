use flare_im_core_protocol::common::{
    ImageGroupContent, ImageGroupThumbnail, ImageInfo, Message, MessageContent,
    message_content::Content,
};
use flare_im_core_protocol_grpc::{FILE_DESCRIPTOR_SET, message::SendMessageRequest};
use prost::Message as _;
use prost_types::{
    FileDescriptorSet,
    field_descriptor_proto::{Label, Type},
};

#[test]
fn send_request_descriptor_and_payload_use_the_shared_thumbnail_field() {
    let descriptor = FileDescriptorSet::decode(FILE_DESCRIPTOR_SET).unwrap();
    let common = descriptor
        .file
        .iter()
        .find(|file| file.name() == "message_content.proto")
        .unwrap();
    let group = common
        .message_type
        .iter()
        .find(|message| message.name() == "ImageGroupContent")
        .unwrap();
    let field = group
        .field
        .iter()
        .find(|field| field.number() == 4)
        .unwrap();
    assert_eq!(field.name(), "thumbnails");
    assert_eq!(field.label(), Label::Repeated);
    assert_eq!(field.r#type(), Type::Message);
    assert_eq!(field.type_name(), ".flare.common.v1.ImageGroupThumbnail");

    let request = SendMessageRequest {
        message: Some(Message {
            content: Some(MessageContent {
                content: Some(Content::ImageGroup(ImageGroupContent {
                    images: vec![ImageInfo {
                        image_id: "full".into(),
                        ..Default::default()
                    }],
                    thumbnails: vec![ImageGroupThumbnail {
                        image_index: 0,
                        thumbnail: Some(ImageInfo {
                            image_id: "thumb".into(),
                            ..Default::default()
                        }),
                    }],
                    ..Default::default()
                })),
            }),
            ..Default::default()
        }),
        ..Default::default()
    };
    assert_eq!(
        SendMessageRequest::decode(request.encode_to_vec().as_slice()).unwrap(),
        request
    );
}
