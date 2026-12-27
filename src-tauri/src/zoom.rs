//! A double click on the top of the window. The zoom of macOS keeps the main thread to itself until it is done,
//! so the page stood still for a third of a second and then jumped to its new size. Here it is drawn all the way.

use block2::RcBlock;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSAnimatablePropertyContainer, NSAnimationContext, NSScreen, NSWindow, NSWindowStyleMask, NSWorkspace};
use objc2_foundation::{NSRect, NSString, NSUserDefaults};
use objc2_quartz_core::CAMediaTimingFunction;
use std::{cell::Cell, ptr::NonNull};

thread_local! {
    /// Where the window was before.
    static BEFORE: Cell<Option<NSRect>> = const { Cell::new(None) };
}

pub fn double_click(window: &NSWindow, main: MainThreadMarker) {
    let wish = NSUserDefaults::standardUserDefaults().stringForKey(&NSString::from_str("AppleActionOnDoubleClick")).map(|s| s.to_string());
    match wish.as_deref() {
        Some("None") => {}
        Some("Minimize") => window.miniaturize(None),
        _ if window.styleMask().contains(NSWindowStyleMask::FullScreen) => {}
        _ => zoom(window, main),
    }
}

fn zoom(window: &NSWindow, main: MainThreadMarker) {
    let Some(screen) = window.screen().or_else(|| NSScreen::mainScreen(main)) else { return };
    let to = if window.isZoomed() {
        // Something else made it big, so only macOS knows how it was.
        let Some(before) = BEFORE.take() else { return window.zoom(None) };
        before
    } else {
        BEFORE.set(Some(window.frame()));
        screen.visibleFrame()
    };
    if NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion() {
        return window.setFrame_display(to, true);
    }
    let window = window.animator();
    let group = RcBlock::new(move |context: NonNull<NSAnimationContext>| {
        let context = unsafe { context.as_ref() };
        context.setDuration(0.36);
        context.setTimingFunction(Some(&CAMediaTimingFunction::functionWithControlPoints(0.4, 0.0, 0.2, 1.0)));
        window.setFrame_display(to, true);
    });
    NSAnimationContext::runAnimationGroup(&group);
}
