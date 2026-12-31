use crate::hear::HearFail;

#[cfg(target_os = "macos")]
pub fn may_listen() -> Result<(), HearFail> {
    use std::sync::mpsc;
    use std::time::Duration;

    use block2::RcBlock;
    use objc2::runtime::Bool;
    use objc2_av_foundation::{AVAuthorizationStatus, AVCaptureDevice, AVMediaTypeAudio};

    const ANSWERS_WITHIN: Duration = Duration::from_secs(180);

    let sound = unsafe { AVMediaTypeAudio }.ok_or(HearFail::Unavailable)?;
    let status = unsafe { AVCaptureDevice::authorizationStatusForMediaType(sound) };
    if status == AVAuthorizationStatus::Authorized {
        return Ok(());
    }
    if status != AVAuthorizationStatus::NotDetermined {
        return Err(HearFail::NoPermission);
    }
    let (says, answer) = mpsc::channel();
    let asked = RcBlock::new(move |may: Bool| {
        says.send(may.as_bool()).ok();
    });
    unsafe { AVCaptureDevice::requestAccessForMediaType_completionHandler(sound, &asked) };
    match answer.recv_timeout(ANSWERS_WITHIN) {
        Ok(true) => Ok(()),
        Ok(false) | Err(_) => Err(HearFail::NoPermission),
    }
}

#[cfg(not(target_os = "macos"))]
pub fn may_listen() -> Result<(), HearFail> {
    Ok(())
}
