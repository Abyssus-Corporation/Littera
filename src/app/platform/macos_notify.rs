//! Posting notifications with a sound, which GPUI cannot ask for. GPUI still receives
//! the clicks, through the delegate it installs.

use block2::RcBlock;
use gpui::SystemNotification;
use objc2::runtime::Bool;
use objc2_app_kit::NSSound;
use objc2_foundation::{NSError, NSString};
use objc2_user_notifications::{
    UNAuthorizationOptions, UNMutableNotificationContent, UNNotificationRequest,
    UNNotificationSound, UNUserNotificationCenter,
};

/// Must only be called from the app bundle: the framework aborts outside one.
pub fn post(notification: &SystemNotification, sound: bool) {
    let tag = notification.tag.to_string();
    let title = notification.title.to_string();
    let body = notification.body.to_string();
    let add = RcBlock::new(move |granted: Bool, _: *mut NSError| {
        if !granted.as_bool() {
            return;
        }
        let content = UNMutableNotificationContent::new();
        content.setTitle(&NSString::from_str(&title));
        content.setBody(&NSString::from_str(&body));
        if sound {
            content.setSound(Some(&UNNotificationSound::defaultSound()));
        }
        let request = UNNotificationRequest::requestWithIdentifier_content_trigger(
            &NSString::from_str(&tag),
            &content,
            None,
        );
        UNUserNotificationCenter::currentNotificationCenter()
            .addNotificationRequest_withCompletionHandler(&request, None);
    });
    UNUserNotificationCenter::currentNotificationCenter()
        .requestAuthorizationWithOptions_completionHandler(
            UNAuthorizationOptions::Alert | UNAuthorizationOptions::Sound,
            &add,
        );
}

/// The system only plays a notification's sound while the app is in the background.
pub fn chime() {
    if let Some(sound) = NSSound::soundNamed(&NSString::from_str("Glass")) {
        sound.play();
    }
}
