//! PushAs in the menu bar of a Mac. The page says what is in the menu, so the words and counts stay in one place,
//! and hears what was pressed in a `bar` event.

use std::{
    cell::{Cell, RefCell},
    f64::consts::TAU,
    thread,
    time::Duration,
};

use block2::RcBlock;
use objc2::{
    define_class, msg_send,
    rc::Retained,
    runtime::{Bool, NSObject, NSObjectProtocol, ProtocolObject},
    sel, AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly,
};
use objc2_app_kit::{
    NSActionCell, NSApplication, NSAutoresizingMaskOptions as Mask, NSBezierPath, NSButton, NSCell, NSColor, NSControlStateValueOn, NSEvent,
    NSFont, NSImage,
    NSImageSymbolConfiguration, NSMenu, NSMenuDelegate, NSMenuItem, NSStatusBar, NSStatusItem, NSSlider, NSSliderCell, NSTextField,
    NSUserInterfaceItemIdentification, NSVariableStatusItemLength, NSView, NSWorkspace,
};
use objc2_core_foundation::CGAffineTransform;
use objc2_foundation::{NSCopying, NSData, NSDataBase64DecodingOptions, NSNumber, NSPoint, NSRect, NSSize, NSString};
use objc2_quartz_core::{CABasicAnimation, CALayer, CAMediaTiming, CATransaction};
use serde::Deserialize;
use tauri::{AppHandle, Emitter, Manager, Window, WindowEvent};

#[derive(Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Item {
    /// What the page gets back.
    id: String,
    /// None is a line between two groups.
    text: Option<String>,
    /// Small, under the text.
    note: String,
    color: Option<[u8; 3]>,
    chosen: bool,
    items: Vec<Item>,
}

/// The record on the player.
#[derive(Deserialize)]
pub struct Song {
    name: String,
    color: [u8; 3],
    on: bool,
    /// From 0 to 10, and what that is called.
    volume: f64,
    loudness: String,
    /// The record without its label, and the label. Both are PNG in base64.
    disc: [String; 2],
    /// What each button does, in the language of the app.
    keys: Vec<Key>,
}

#[derive(Deserialize)]
struct Key {
    id: String,
    label: String,
    /// An SF Symbol.
    icon: String,
    chosen: bool,
}

/// A row of its own, which stays open when a button in it is pressed.
struct Player {
    row: Retained<NSMenuItem>,
    /// Like in the app, the light on the record stays where it is and only the label turns.
    plate: Retained<CALayer>,
    label: Retained<CALayer>,
    angle: Cell<f64>,
    on: Cell<bool>,
    name: Retained<NSTextField>,
    volume: Retained<NSSlider>,
    track: Retained<Track>,
    keys: Vec<Retained<NSButton>>,
}

struct Bar {
    status: Retained<NSStatusItem>,
    menu: Retained<NSMenu>,
    target: Retained<Target>,
    items: Vec<Item>,
    player: Player,
}

thread_local! {
    static BAR: RefCell<Option<Bar>> = const { RefCell::new(None) };
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "PushAsBar"]
    #[ivars = AppHandle]
    struct Target;

    unsafe impl NSObjectProtocol for Target {}

    unsafe impl NSMenuDelegate for Target {
        #[unsafe(method(menuWillOpen:))]
        fn will_open(&self, menu: &NSMenu) {
            let _ = self.ivars().emit("bar", "look");
            face(menu, self.mtm());
            // A closed menu forgets that it was turning.
            BAR.with_borrow(|bar| bar.iter().for_each(|bar| bar.player.turn()));
        }
    }

    impl Target {
        #[unsafe(method(pick:))]
        fn pick(&self, item: &NSMenuItem) {
            let app = self.ivars();
            let Some(id) = item.representedObject().and_then(|o| o.downcast::<NSString>().ok()) else { return };
            let id = id.to_string();
            if id == "quit" {
                return app.exit(0);
            }
            if !id.starts_with("assign") {
                show(app);
            }
            let _ = app.emit("bar", id);
        }

        #[unsafe(method(play:))]
        fn play(&self, key: &NSButton) {
            if let Some(id) = key.identifier() {
                let _ = self.ivars().emit("bar", format!("music\n{id}"));
            }
        }

        #[unsafe(method(louder:))]
        fn louder(&self, volume: &NSSlider) {
            let _ = self.ivars().emit("bar", format!("volume\n{:.1}", volume.doubleValue()));
        }
    }
);

define_class!(
    /// A slider in a menu is always gray, so this one draws itself in the color of the record.
    #[unsafe(super(NSSliderCell, NSActionCell, NSCell, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "PushAsTrack"]
    #[ivars = Cell<[u8; 3]>]
    struct Track;

    impl Track {
        #[unsafe(method(drawBarInside:flipped:))]
        fn draw_bar(&self, area: NSRect, flipped: bool) {
            let knob = self.knobRectFlipped(flipped);
            let to = knob.origin.x + knob.size.width / 2.0 - area.origin.x;
            let middle = area.origin.y + area.size.height / 2.0;
            for (wide, color) in [(area.size.width, NSColor::tertiaryLabelColor()), (to, rgb(self.ivars().get()))] {
                color.setFill();
                let line = NSRect::new(NSPoint::new(area.origin.x, middle - 2.0), NSSize::new(wide, 4.0));
                NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(line, 2.0, 2.0).fill();
            }
        }

        #[unsafe(method(drawKnob:))]
        fn draw_knob(&self, knob: NSRect) {
            let (x, y) = (knob.origin.x + knob.size.width / 2.0, knob.origin.y + knob.size.height / 2.0);
            dot(x, y, 7.0, &rgb(self.ivars().get()));
            dot(x, y, 5.5, &NSColor::whiteColor());
        }
    }
);

/// The icon the user chose, on the first row. It can change at any time.
fn face(menu: &NSMenu, main: MainThreadMarker) {
    let icon = NSApplication::sharedApplication(main).applicationIconImage();
    if let (Some(first), Some(icon)) = (menu.itemAtIndex(0), icon) {
        let icon = icon.copy();
        icon.setSize(NSSize::new(32.0, 32.0));
        first.setImage(Some(&icon));
    }
}

const WIDE: f64 = 256.0;
const TALL: f64 = 96.0;
const DISC: f64 = 60.0;
const LABEL: f64 = DISC * 0.47;
/// Middle and size of shuffle, back, play, on and repeat.
const KEYS: [(f64, f64); 5] = [(93.0, 12.0), (125.0, 14.0), (162.0, 28.0), (199.0, 14.0), (231.0, 12.0)];

fn picture(base64: &str) -> Option<Retained<NSImage>> {
    let text = NSString::from_str(base64);
    let data = NSData::initWithBase64EncodedString_options(NSData::alloc(), &text, NSDataBase64DecodingOptions(0))?;
    NSImage::initWithData(NSImage::alloc(), &data)
}

impl Player {
    fn new(target: &Target, main: MainThreadMarker) -> Self {
        let rect = |x, y, w, h| NSRect::new(NSPoint::new(x, y), NSSize::new(w, h));
        let view = NSView::initWithFrame(NSView::alloc(main), rect(0.0, 0.0, WIDE, TALL));
        view.setAutoresizingMask(Mask::ViewWidthSizable);
        // The menu grows with its longest row, and this stays in the middle.
        let middle = NSView::initWithFrame(NSView::alloc(main), rect(0.0, 0.0, WIDE, TALL));
        middle.setAutoresizingMask(Mask::ViewMinXMargin | Mask::ViewMaxXMargin);
        let name = NSTextField::labelWithString(&NSString::new(), main);
        name.setFont(Some(&NSFont::menuFontOfSize(0.0)));
        name.setFrame(rect(84.0, 71.0, WIDE - 94.0, 18.0));
        let keys = KEYS.map(|(x, _)| {
            let key = NSButton::initWithFrame(NSButton::alloc(main), rect(x - 16.0, 32.0, 32.0, 34.0));
            key.setBordered(false);
            key.setTitle(&NSString::new());
            unsafe {
                key.setTarget(Some(target));
                key.setAction(Some(sel!(play:)));
            }
            middle.addSubview(&key);
            key
        });
        middle.addSubview(&name);
        let volume = NSSlider::new(main);
        let track: Retained<Track> = unsafe { msg_send![super(Track::alloc(main).set_ivars(Cell::new([0; 3]))), init] };
        volume.setCell(Some(&track));
        volume.setMaxValue(10.0);
        volume.setContinuous(true);
        unsafe {
            volume.setTarget(Some(target));
            volume.setAction(Some(sel!(louder:)));
        }
        volume.setFrame(rect(84.0, 8.0, WIDE - 100.0, 18.0));
        middle.addSubview(&volume);
        let disc = NSView::initWithFrame(NSView::alloc(main), rect(12.0, (TALL - DISC) / 2.0, DISC, DISC));
        disc.setWantsLayer(true);
        let (plate, label) = (CALayer::new(), CALayer::new());
        plate.setFrame(rect(0.0, 0.0, DISC, DISC));
        label.setFrame(rect((DISC - LABEL) / 2.0, (DISC - LABEL) / 2.0, LABEL, LABEL));
        if let Some(layer) = disc.layer() {
            layer.addSublayer(&plate);
            layer.addSublayer(&label);
        }
        middle.addSubview(&disc);
        view.addSubview(&middle);
        let row = NSMenuItem::new(main);
        row.setView(Some(&view));
        Self { row, plate, label, angle: Cell::new(0.0), on: Cell::new(false), name, volume, track, keys: keys.into() }
    }

    /// Turns the label while the record plays, and leaves it where it was after that.
    fn turn(&self) {
        let key = NSString::from_str("turn");
        let turning = unsafe { self.label.animationForKey(&key) }.is_some();
        if self.on.get() == turning || (!turning && NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion()) {
            return;
        }
        if turning {
            if let Some(now) = unsafe { self.label.presentationLayer() } {
                let CGAffineTransform { a, b, .. } = now.affineTransform();
                self.angle.set(b.atan2(a));
            }
            let (sin, cos) = self.angle.get().sin_cos();
            CATransaction::begin();
            CATransaction::setDisableActions(true);
            self.label.setAffineTransform(CGAffineTransform { a: cos, b: sin, c: -sin, d: cos, tx: 0.0, ty: 0.0 });
            self.label.removeAnimationForKey(&key);
            CATransaction::commit();
            return;
        }
        let from = self.angle.get();
        let spin = CABasicAnimation::animationWithKeyPath(Some(&NSString::from_str("transform.rotation.z")));
        unsafe {
            spin.setFromValue(Some(&NSNumber::new_f64(from)));
            spin.setToValue(Some(&NSNumber::new_f64(from - TAU)));
        }
        spin.setDuration(1.8); // as in Vinyl
        spin.setRepeatCount(f32::INFINITY);
        spin.setRemovedOnCompletion(false);
        self.label.addAnimation_forKey(&spin, Some(&key));
    }

    fn show(&self, song: &Song) {
        let color = rgb(song.color);
        CATransaction::begin();
        CATransaction::setDisableActions(true); // it would fade from one record to the next
        for (layer, image) in [&self.plate, &self.label].into_iter().zip(&song.disc) {
            unsafe { layer.setContents(picture(image).as_deref().map(|i| i as _)) };
        }
        CATransaction::commit();
        self.on.set(song.on);
        self.turn();
        let quiet = NSColor::secondaryLabelColor();
        self.name.setStringValue(&NSString::from_str(&song.name));
        // Not under a hand, that one knows better.
        if NSEvent::pressedMouseButtons() == 0 {
            self.volume.setDoubleValue(song.volume);
        }
        self.track.ivars().set(song.color);
        NSView::setNeedsDisplay(&self.volume, true);
        self.volume.setToolTip(Some(&NSString::from_str(&song.loudness)));
        let ink = NSColor::labelColor();
        self.name.setTextColor(Some(if song.on { &ink } else { &quiet }));
        for ((button, key), (_, size)) in self.keys.iter().zip(&song.keys).zip(KEYS) {
            let label = NSString::from_str(&key.label);
            let image = NSImage::imageWithSystemSymbolName_accessibilityDescription(&NSString::from_str(&key.icon), Some(&label));
            let sized = NSImageSymbolConfiguration::configurationWithPointSize_weight(size, 0.0);
            button.setImage(image.and_then(|i| i.imageWithSymbolConfiguration(&sized)).as_deref());
            button.setContentTintColor(Some(if key.chosen { &color } else { &ink }));
            button.setToolTip(Some(&label));
            button.setIdentifier(Some(&NSString::from_str(&key.id)));
        }
    }
}

fn draw(size: f64, paint: impl Fn() + 'static) -> Retained<NSImage> {
    let block = RcBlock::new(move |_: NSRect| {
        paint();
        Bool::YES
    });
    NSImage::imageWithSize_flipped_drawingHandler(NSSize::new(size, size), true, &block)
}

fn dot(x: f64, y: f64, r: f64, color: &NSColor) {
    color.setFill();
    NSBezierPath::bezierPathWithOvalInRect(NSRect::new(NSPoint::new(x - r, y - r), NSSize::new(r * 2.0, r * 2.0))).fill();
}

fn rgb([r, g, b]: [u8; 3]) -> Retained<NSColor> {
    let part = |n: u8| f64::from(n) / 255.0;
    NSColor::colorWithSRGBRed_green_blue_alpha(part(r), part(g), part(b), 1.0)
}

/// The arrow of the logo. Its tip is orange when there is something to fix.
fn logo(alert: bool) -> Retained<NSImage> {
    const ARROW: [(f64, f64); 9] =
        [(2.0, 0.0), (1.0, 1.0), (2.0, 1.0), (3.0, 1.0), (0.0, 2.0), (2.0, 2.0), (4.0, 2.0), (2.0, 3.0), (2.0, 4.0)];
    let image = draw(18.0, move || {
        for (i, (x, y)) in ARROW.into_iter().enumerate() {
            let color = if alert && i == 0 { rgb([240, 120, 50]) } else { NSColor::labelColor() };
            dot(9.0 + (x - 2.0) * 3.7, 9.0 + (y - 2.0) * 3.7, if alert && i == 0 { 1.9 } else { 1.5 }, &color);
        }
    });
    image.setTemplate(!alert); // the system colors a template like the other icons, but in one color
    image
}

fn fill(menu: &NSMenu, items: &[Item], target: &Target, main: MainThreadMarker) {
    menu.removeAllItems();
    for item in items {
        let Some(text) = &item.text else {
            menu.addItem(&NSMenuItem::separatorItem(main));
            continue;
        };
        let key = NSString::from_str(if item.id == "quit" { "q" } else { "" });
        let row = unsafe {
            let row = NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(main),
                &NSString::from_str(text),
                Some(sel!(pick:)),
                &key,
            );
            row.setTarget(Some(target));
            row.setRepresentedObject(Some(&NSString::from_str(&item.id)));
            row
        };
        // From macOS 14.4 on.
        if !item.note.is_empty() && row.respondsToSelector(sel!(setSubtitle:)) {
            row.setSubtitle(Some(&NSString::from_str(&item.note)));
        }
        if let Some(color) = item.color {
            row.setImage(Some(&draw(10.0, move || dot(5.0, 5.0, 4.0, &rgb(color)))));
        }
        if item.chosen {
            row.setState(NSControlStateValueOn);
        }
        if !item.items.is_empty() {
            let more = NSMenu::new(main);
            fill(&more, &item.items, target, main);
            row.setSubmenu(Some(&more));
        }
        menu.addItem(&row);
    }
}

/// Without items it goes away.
pub fn set(app: AppHandle, items: Vec<Item>, alert: bool, song: &Song, main: MainThreadMarker) {
    BAR.with_borrow_mut(|bar| {
        if items.is_empty() {
            if let Some(bar) = bar.take() {
                NSStatusBar::systemStatusBar().removeStatusItem(&bar.status);
            }
            return;
        }
        let bar = bar.get_or_insert_with(|| {
            let target: Retained<Target> = unsafe { msg_send![super(Target::alloc(main).set_ivars(app)), init] };
            let menu = NSMenu::new(main);
            menu.setDelegate(Some(ProtocolObject::from_ref(&*target)));
            let status = NSStatusBar::systemStatusBar().statusItemWithLength(NSVariableStatusItemLength);
            status.setMenu(Some(&menu));
            let player = Player::new(&target, main);
            Bar { status, menu, target, items: Vec::new(), player }
        });
        if let Some(button) = bar.status.button(main) {
            button.setImage(Some(&logo(alert)));
            button.setToolTip(Some(&NSString::from_str("PushAs")));
        }
        bar.player.show(song);
        // It may be open, and new rows would close what the pointer is on.
        if bar.items != items {
            fill(&bar.menu, &items, &bar.target, main);
            bar.menu.insertItem_atIndex(&NSMenuItem::separatorItem(main), 1);
            bar.menu.insertItem_atIndex(&bar.player.row, 2);
            face(&bar.menu, main);
            bar.items = items;
        }
    });
}

pub fn show(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// While it is in the menu bar, closing the window doesn't quit PushAs.
pub fn closing(window: &Window, event: &WindowEvent) {
    let WindowEvent::CloseRequested { api, .. } = event else { return };
    if BAR.with_borrow(|bar| bar.is_none()) {
        return;
    }
    api.prevent_close();
    if !window.is_fullscreen().unwrap_or(false) {
        let _ = window.hide();
        return;
    }
    // Hidden at once, it would leave its black screen behind.
    let _ = window.set_fullscreen(false);
    let window = window.clone();
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(900));
        let _ = window.hide();
    });
}
