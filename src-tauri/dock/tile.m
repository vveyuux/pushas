#import <Cocoa/Cocoa.h>

// Runs inside the Dock, so the chosen icon stays when PushAs is closed. `set_icon` in lib.rs writes the picture.
@interface PushAsDockTile : NSObject <NSDockTilePlugIn>
@end

@implementation PushAsDockTile {
    NSDockTile *_tile;
    NSString *_app;
}

- (void)setDockTile:(NSDockTile *)tile {
    NSDistributedNotificationCenter *center = NSDistributedNotificationCenter.defaultCenter;
    [center removeObserver:self];
    _tile = tile;
    if (!tile) return;
    // PushAs.app/Contents/PlugIns/PushAs.docktileplugin
    NSURL *plugin = [NSBundle bundleForClass:self.class].bundleURL;
    NSURL *app = plugin.URLByDeletingLastPathComponent.URLByDeletingLastPathComponent.URLByDeletingLastPathComponent;
    _app = [NSBundle bundleWithURL:app].bundleIdentifier;
    if (!_app) return;
    [center addObserver:self
               selector:@selector(draw)
                   name:[_app stringByAppendingString:@".icon"]
                 object:nil
     suspensionBehavior:NSNotificationSuspensionBehaviorDeliverImmediately];
    [self draw];
}

- (void)draw {
    NSString *support = NSSearchPathForDirectoriesInDomains(NSApplicationSupportDirectory, NSUserDomainMask, YES).firstObject;
    NSString *file = [NSString pathWithComponents:@[ support, _app, @"icon.png" ]];
    NSImage *image = [[NSImage alloc] initWithContentsOfFile:file];
    _tile.contentView = image ? [NSImageView imageViewWithImage:image] : nil; // nil is the icon of the app
    [_tile display];
}

@end
