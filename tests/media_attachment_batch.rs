use flare_im_core_protocol_grpc::google::rpc::Status;
use flare_im_core_protocol_grpc::media::{
    GetFileUrlRequest, GetFileUrlResponse, ResolveSdkMediaAttachmentResult,
    ResolveSdkMediaAttachmentsRequest, ResolveSdkMediaAttachmentsResponse,
    resolve_sdk_media_attachment_result::Outcome,
};
use prost::Message;
use prost_types::FileDescriptorSet;

#[test]
fn attachment_batch_contract_preserves_reference_and_result_order() {
    let descriptor = FileDescriptorSet::decode(flare_im_core_protocol_grpc::FILE_DESCRIPTOR_SET)
        .expect("generated descriptor");
    assert!(
        descriptor
            .file
            .iter()
            .flat_map(|file| &file.service)
            .any(|service| {
                service.name() == "MediaUserService"
                    && service
                        .method
                        .iter()
                        .any(|method| method.name() == "ResolveSdkMediaAttachments")
            })
    );

    let request = ResolveSdkMediaAttachmentsRequest {
        requests: vec![
            GetFileUrlRequest {
                file_id: "file".into(),
                conversation_id: "chat".into(),
                message_seq: i64::MAX - 1,
                ..Default::default()
            },
            GetFileUrlRequest {
                file_id: "file".into(),
                conversation_id: "different-chat".into(),
                message_seq: 7,
                ..Default::default()
            },
        ],
    };
    let decoded =
        ResolveSdkMediaAttachmentsRequest::decode(request.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded, request);

    let response = ResolveSdkMediaAttachmentsResponse {
        results: vec![
            ResolveSdkMediaAttachmentResult {
                outcome: Some(Outcome::Access(GetFileUrlResponse {
                    url: "https://media.example/attachment".into(),
                    success: true,
                    ..Default::default()
                })),
            },
            ResolveSdkMediaAttachmentResult {
                outcome: Some(Outcome::Error(Status {
                    code: i32::from(tonic::Code::PermissionDenied),
                    message: "attachment resolution failed".into(),
                    details: vec![],
                })),
            },
        ],
    };
    let decoded =
        ResolveSdkMediaAttachmentsResponse::decode(response.encode_to_vec().as_slice()).unwrap();
    assert_eq!(decoded, response);
}
