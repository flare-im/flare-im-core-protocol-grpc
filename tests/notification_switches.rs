use flare_im_core_protocol::common::{UserNotificationSettings, UserNotificationSettingsSync};
use flare_im_core_protocol_grpc::conversation::UpdateUserNotificationSettingsRequest;
use prost::Message;

#[test]
fn explicit_off_is_distinct_from_omission_on_both_write_paths_and_the_snapshot() {
    for index in 0..2 {
        for value in [0, 1] {
            let patch = [(7 + index) << 3, value];
            let sync = UserNotificationSettingsSync::decode(patch.as_slice()).unwrap();
            let rpc = UpdateUserNotificationSettingsRequest::decode(patch.as_slice()).unwrap();
            assert_eq!(sync.encode_to_vec(), patch);
            assert_eq!(rpc.encode_to_vec(), patch);

            let state = [(6 + index) << 3, value];
            let settings = UserNotificationSettings::decode(state.as_slice()).unwrap();
            assert_eq!(settings.encode_to_vec(), state);
        }
    }
}

#[test]
fn retired_foreground_alerts_tag_is_ignored_when_decoded() {
    for value in [0, 1] {
        let patch = [6 << 3, value];
        assert!(UserNotificationSettingsSync::decode(patch.as_slice())
            .unwrap()
            .encode_to_vec()
            .is_empty());
        assert!(UpdateUserNotificationSettingsRequest::decode(patch.as_slice())
            .unwrap()
            .encode_to_vec()
            .is_empty());

        let state = [5 << 3, value];
        assert!(UserNotificationSettings::decode(state.as_slice())
            .unwrap()
            .encode_to_vec()
            .is_empty());
    }
}
