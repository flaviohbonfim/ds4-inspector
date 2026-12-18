#![allow(unsafe_code)]

use std::ffi::c_void;

use objc2::rc::{Allocated, Retained};
use objc2::runtime::AnyObject;
use objc2::{class, msg_send};

/// Sets the macOS Dock and app-switcher icon from embedded PNG bytes.
/// Must be called on the main UI thread after `NSApplication` is initialized.
pub fn set_dock_icon(png_bytes: &[u8]) {
    if png_bytes.is_empty() {
        return;
    }
    unsafe {
        let data: Option<Retained<AnyObject>> = msg_send![
            class!(NSData),
            dataWithBytes: png_bytes.as_ptr() as *const c_void,
            length: png_bytes.len()
        ];
        let Some(data) = data else {
            return;
        };
        let alloc: Allocated<AnyObject> = msg_send![class!(NSImage), alloc];
        let image: Option<Retained<AnyObject>> = msg_send![alloc, initWithData: &*data];
        let Some(image) = image else {
            return;
        };
        let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        if !app.is_null() {
            let (): () = msg_send![app, setApplicationIconImage: &*image];
        }
    }
}
