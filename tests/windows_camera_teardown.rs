#![cfg(all(windows, feature = "input-msmf", not(feature = "docs-only")))]

use nokhwa::{
    pixel_format::RgbAFormat,
    utils::{CameraIndex, RequestedFormat, RequestedFormatType},
    Camera, NokhwaError,
};

#[test]
#[ignore = "requires an accessible Windows camera"]
fn reopen_camera_after_querying_resolution() -> Result<(), NokhwaError> {
    let format = RequestedFormat::new::<RgbAFormat>(RequestedFormatType::AbsoluteHighestResolution);
    let open = || Camera::new(CameraIndex::Index(0), format);

    let resolution = open()?.resolution();
    assert_eq!(open()?.resolution(), resolution);
    Ok(())
}
