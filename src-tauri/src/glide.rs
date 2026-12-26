//! WebKit on a Mac jumps a whole step for every notch of a mouse wheel. This turns the notch into
//! the small moves a trackpad makes. Trackpads, and mice that already send small moves, are left alone.

use std::{cell::RefCell, ptr::null_mut, rc::Rc, time::Instant};

use block2::RcBlock;
use objc2::{rc::Retained, MainThreadMarker, Message};
use objc2_app_kit::{NSEvent, NSEventMask, NSView, NSWorkspace};
use objc2_core_graphics::{CGEvent, CGEventField as Field};
use objc2_foundation::NSTimer;

/// What WebKit scrolls for one line of a wheel.
const LINE: f64 = 40.0;
/// Seconds in which about two thirds of the way is done.
const PACE: f64 = 0.055;

struct Glide {
    view: Retained<NSView>,
    notch: Retained<NSEvent>, // knows where the pointer is
    left: [f64; 2],           // down and across, still to go
    last: Instant,
}

/// Whole pixels to move now. At least one, so it always arrives.
fn step(left: &mut f64, seconds: f64) -> i64 {
    let part = *left * (1.0 - (-seconds / PACE).exp());
    let now = if left.abs() < 1.0 { left.round() } else { part.abs().ceil().copysign(part) };
    *left = if left.abs() < 1.0 { 0.0 } else { *left - now };
    now as i64
}

fn small(notch: &NSEvent, [down, across]: [i64; 2]) -> Option<Retained<NSEvent>> {
    let event = CGEvent::new_copy(notch.CGEvent().as_deref())?;
    for (field, value) in [
        (Field::ScrollWheelEventIsContinuous, 1),
        (Field::ScrollWheelEventDeltaAxis1, 0),
        (Field::ScrollWheelEventDeltaAxis2, 0),
        (Field::ScrollWheelEventPointDeltaAxis1, down),
        (Field::ScrollWheelEventPointDeltaAxis2, across),
    ] {
        CGEvent::set_integer_value_field(Some(&event), field, value);
    }
    CGEvent::set_double_value_field(Some(&event), Field::ScrollWheelEventFixedPtDeltaAxis1, down as f64);
    CGEvent::set_double_value_field(Some(&event), Field::ScrollWheelEventFixedPtDeltaAxis2, across as f64);
    NSEvent::eventWithCGEvent(&event)
}

pub fn start(main: MainThreadMarker) {
    let glide: Rc<RefCell<Option<Glide>>> = Rc::default();

    let running = glide.clone();
    let tick = RcBlock::new(move |timer: std::ptr::NonNull<NSTimer>| {
        // Let go of it before the view scrolls, as that can bring the next notch.
        let next = running.borrow_mut().as_mut().and_then(|g| {
            let seconds = g.last.elapsed().as_secs_f64();
            g.last = Instant::now();
            let moves = [step(&mut g.left[0], seconds), step(&mut g.left[1], seconds)];
            Some((g.view.clone(), small(&g.notch, moves)?, g.left == [0.0; 2]))
        });
        if let Some((view, event, _)) = &next {
            view.scrollWheel(event);
        }
        if next.is_none_or(|(.., done)| done) {
            *running.borrow_mut() = None;
            unsafe { timer.as_ref() }.invalidate();
        }
    });

    let notched = RcBlock::new(move |event: std::ptr::NonNull<NSEvent>| -> *mut NSEvent {
        let notch = unsafe { event.as_ref() };
        let target = || notch.window(main)?.contentView()?.hitTest(notch.locationInWindow());
        if notch.hasPreciseScrollingDeltas() || NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion() {
            return event.as_ptr();
        }
        let Some(view) = target() else { return event.as_ptr() };
        let by = [notch.scrollingDeltaY() * LINE, notch.scrollingDeltaX() * LINE];
        let mut glide = glide.borrow_mut();
        let (left, last) = match &*glide {
            // Turning back stops what was left of the other way.
            Some(g) => ([0, 1].map(|i| if g.left[i] * by[i] < 0.0 { by[i] } else { g.left[i] + by[i] }), g.last),
            None => {
                unsafe { NSTimer::scheduledTimerWithTimeInterval_repeats_block(1.0 / 120.0, true, &tick) };
                (by, Instant::now())
            }
        };
        *glide = Some(Glide { view, notch: notch.retain(), left, last });
        null_mut()
    });
    // It stays for as long as the app runs.
    std::mem::forget(unsafe { NSEvent::addLocalMonitorForEventsMatchingMask_handler(NSEventMask::ScrollWheel, &notched) });
}

#[cfg(test)]
mod tests {
    use super::step;

    #[test]
    fn a_notch_arrives_in_small_moves() {
        for all in [120.0, -120.0, 4.0, 40.4] {
            let mut left = all;
            let mut moves = vec![];
            while left != 0.0 {
                moves.push(step(&mut left, 1.0 / 60.0));
                assert!(moves.len() < 60, "never arrives");
            }
            assert_eq!(moves.iter().sum::<i64>(), f64::round(all) as i64);
            assert!(moves.iter().all(|m| m.abs() as f64 <= f64::abs(all) * 0.3 + 1.0), "{moves:?}");
        }
    }
}
