#import <UIKit/UIKit.h>
#import <stdint.h>
#import <stdbool.h>
#import <string.h>

static NSString *const kNshLaunchAppearanceKey = @"nsh-components.launch.appearance";
static NSString *const kNshLaunchOverrideMarkerKey = @"nsh-components.splashboard.overridden";

static uint32_t gNshLaunchLightRgba = 0xF2F2F7FF;
static uint32_t gNshLaunchDarkRgba = 0x000000FF;
static BOOL gNshLaunchSyncSnapshots = YES;
static BOOL gNshLaunchInstalled = NO;
static id gNshLaunchWindowObserver = nil;
static NSArray<id> *gNshLaunchLifecycleObservers = nil;

static UIColor *nshLaunchColorFromRgba(uint32_t rgba) {
    CGFloat r = ((rgba >> 24) & 0xFF) / 255.0;
    CGFloat g = ((rgba >> 16) & 0xFF) / 255.0;
    CGFloat b = ((rgba >> 8) & 0xFF) / 255.0;
    CGFloat a = (rgba & 0xFF) / 255.0;
    return [UIColor colorWithRed:r green:g blue:b alpha:a];
}

static uint32_t nshReadU32(const uint8_t *bytes, size_t offset, BOOL bigEndian) {
    uint32_t b0 = bytes[offset];
    uint32_t b1 = bytes[offset + 1];
    uint32_t b2 = bytes[offset + 2];
    uint32_t b3 = bytes[offset + 3];
    if (bigEndian) {
        return (b0 << 24) | (b1 << 16) | (b2 << 8) | b3;
    }
    return b0 | (b1 << 8) | (b2 << 16) | (b3 << 24);
}

// 解析现有 SplashBoard 启动快照像素尺寸（支持 KTX1、KTX2、PNG IHDR 与 UIImage 回退），
// 仅依赖 UIKit / Foundation，无需宿主额外链接 ImageIO。
static CGSize nshReadSnapshotPixelSize(NSURL *url) {
    NSFileHandle *handle = [NSFileHandle fileHandleForReadingFromURL:url error:nil];
    if (handle != nil) {
        NSData *header = [handle readDataUpToLength:44 error:nil];
        [handle closeFile];
        if (header.length >= 24) {
            const uint8_t *bytes = (const uint8_t *)header.bytes;
            static const uint8_t ktx1Magic[12] = {0xAB, 0x4B, 0x54, 0x58, 0x20, 0x31, 0x31, 0xBB, 0x0D, 0x0A, 0x1A, 0x0A};
            static const uint8_t ktx2Magic[12] = {0xAB, 0x4B, 0x54, 0x58, 0x20, 0x32, 0x30, 0xBB, 0x0D, 0x0A, 0x1A, 0x0A};
            static const uint8_t pngMagic[8] = {0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A};

            if (header.length >= 44 && memcmp(bytes, ktx1Magic, sizeof(ktx1Magic)) == 0) {
                uint32_t endianness = nshReadU32(bytes, 12, NO);
                BOOL bigEndian = (endianness == 0x01020304u);
                uint32_t width = nshReadU32(bytes, 36, bigEndian);
                uint32_t height = nshReadU32(bytes, 40, bigEndian);
                if (width > 0 && height > 0) {
                    return CGSizeMake((CGFloat)width, (CGFloat)height);
                }
            } else if (header.length >= 28 && memcmp(bytes, ktx2Magic, sizeof(ktx2Magic)) == 0) {
                uint32_t width = nshReadU32(bytes, 20, NO);
                uint32_t height = nshReadU32(bytes, 24, NO);
                if (width > 0 && height > 0) {
                    return CGSizeMake((CGFloat)width, (CGFloat)height);
                }
            } else if (memcmp(bytes, pngMagic, sizeof(pngMagic)) == 0 &&
                       bytes[12] == 'I' && bytes[13] == 'H' && bytes[14] == 'D' && bytes[15] == 'R') {
                uint32_t width = nshReadU32(bytes, 16, YES);
                uint32_t height = nshReadU32(bytes, 20, YES);
                if (width > 0 && height > 0) {
                    return CGSizeMake((CGFloat)width, (CGFloat)height);
                }
            }
        }
    }

    UIImage *image = [UIImage imageWithContentsOfFile:url.path];
    if (image != nil && image.size.width > 0.0 && image.size.height > 0.0) {
        CGFloat scale = image.scale > 0.0 ? image.scale : 1.0;
        return CGSizeMake(image.size.width * scale, image.size.height * scale);
    }
    return CGSizeZero;
}

static NSData *nshRenderSolidSnapshot(UIColor *color, CGSize pixelSize, BOOL jpeg) {
    UIGraphicsImageRendererFormat *format = [[UIGraphicsImageRendererFormat alloc] init];
    format.scale = 1.0;
    format.opaque = YES;
    format.preferredRange = UIGraphicsImageRendererFormatRangeStandard;
    UIGraphicsImageRenderer *renderer = [[UIGraphicsImageRenderer alloc] initWithSize:pixelSize format:format];
    UIImage *image = [renderer imageWithActions:^(UIGraphicsImageRendererContext *ctx) {
        [color setFill];
        [ctx fillRect:CGRectMake(0.0, 0.0, pixelSize.width, pixelSize.height)];
    }];
    return jpeg ? UIImageJPEGRepresentation(image, 0.9) : UIImagePNGRepresentation(image);
}

static CGSize nshFallbackScreenPixelSize(void) {
    for (UIScene *scene in UIApplication.sharedApplication.connectedScenes) {
        if ([scene isKindOfClass:[UIWindowScene class]]) {
            CGSize size = ((UIWindowScene *)scene).screen.nativeBounds.size;
            if (size.width > 0.0 && size.height > 0.0) {
                return size;
            }
        }
    }
    return CGSizeZero;
}

static void nshSyncLaunchSnapshotsOnMain(void) {
    if (!gNshLaunchSyncSnapshots) {
        return;
    }
    NSFileManager *fm = NSFileManager.defaultManager;
    NSURL *libraryDir = [fm URLsForDirectory:NSLibraryDirectory inDomains:NSUserDomainMask].firstObject;
    if (libraryDir == nil) {
        return;
    }
    NSURL *snapshotsRoot = [libraryDir URLByAppendingPathComponent:@"SplashBoard/Snapshots" isDirectory:YES];
    if (![fm fileExistsAtPath:snapshotsRoot.path]) {
        return;
    }

    NSArray<NSURL *> *topItems = [fm contentsOfDirectoryAtURL:snapshotsRoot
                                   includingPropertiesForKeys:@[NSURLIsDirectoryKey]
                                                      options:0
                                                        error:nil];
    if (topItems == nil) {
        return;
    }

    // `sceneID:` 存放退后台实时截图，不改动；其余目录（如 `<BundleID> - {DEFAULT GROUP}`）为静态启动快照。
    NSMutableArray<NSURL *> *launchContainers = [NSMutableArray array];
    for (NSURL *item in topItems) {
        if (![item.lastPathComponent hasPrefix:@"sceneID:"]) {
            [launchContainers addObject:item];
        }
    }

    NSUserDefaults *defaults = NSUserDefaults.standardUserDefaults;
    NSInteger mode = [defaults integerForKey:kNshLaunchAppearanceKey];

    // 0 = 跟随系统：仅当此前覆写过时清理静态启动快照目录，交由系统自动重建浅/深双份缓存。
    if (mode != 1 && mode != 2) {
        if ([defaults boolForKey:kNshLaunchOverrideMarkerKey]) {
            for (NSURL *container in launchContainers) {
                [fm removeItemAtURL:container error:nil];
            }
            [defaults setBool:NO forKey:kNshLaunchOverrideMarkerKey];
        }
        return;
    }

    UIColor *targetColor = nshLaunchColorFromRgba(mode == 2 ? gNshLaunchDarkRgba : gNshLaunchLightRgba);
    NSSet<NSString *> *imageExts = [NSSet setWithObjects:@"ktx", @"png", @"jpg", @"jpeg", nil];
    CGSize fallbackSize = nshFallbackScreenPixelSize();
    NSUInteger replacedCount = 0;

    for (NSURL *container in launchContainers) {
        NSDirectoryEnumerator<NSURL *> *enumerator = [fm enumeratorAtURL:container
                                              includingPropertiesForKeys:@[NSURLIsRegularFileKey]
                                                                 options:0
                                                            errorHandler:nil];
        for (NSURL *fileURL in enumerator) {
            NSString *ext = fileURL.pathExtension.lowercaseString;
            if (![imageExts containsObject:ext]) {
                continue;
            }
            CGSize size = nshReadSnapshotPixelSize(fileURL);
            if (size.width <= 0.0 || size.height <= 0.0) {
                size = fallbackSize;
            }
            if (size.width <= 0.0 || size.height <= 0.0) {
                continue;
            }
            BOOL isJpeg = [ext isEqualToString:@"jpg"] || [ext isEqualToString:@"jpeg"];
            NSData *bytes = nshRenderSolidSnapshot(targetColor, size, isJpeg);
            if (bytes == nil) {
                continue;
            }
            if ([bytes writeToURL:fileURL options:NSDataWritingAtomic error:nil] ||
                [bytes writeToURL:fileURL options:0 error:nil]) {
                replacedCount += 1;
            }
        }
    }

    if (replacedCount > 0) {
        [defaults setBool:YES forKey:kNshLaunchOverrideMarkerKey];
    }
}

void nsh_launch_install(uint32_t light_rgba, uint32_t dark_rgba, bool sync_snapshots) {
    gNshLaunchLightRgba = light_rgba;
    gNshLaunchDarkRgba = dark_rgba;
    gNshLaunchSyncSnapshots = sync_snapshots ? YES : NO;

    if (gNshLaunchInstalled) {
        return;
    }
    gNshLaunchInstalled = YES;

    NSNotificationCenter *center = NSNotificationCenter.defaultCenter;

    // `queue:nil` 确保在 `window.makeKeyAndVisible()` 内部、`scene:willConnectToSession:` 返回前同步执行，
    // 在后台引擎首帧抵达前把 `UIWindow` 与状态栏外观切到已保存的明暗模式。
    gNshLaunchWindowObserver = [center addObserverForName:UIWindowDidBecomeVisibleNotification
                                                   object:nil
                                                    queue:nil
                                               usingBlock:^(NSNotification *note) {
        UIWindow *window = [note.object isKindOfClass:[UIWindow class]] ? (UIWindow *)note.object : nil;
        if (window == nil) {
            return;
        }
        NSInteger mode = [NSUserDefaults.standardUserDefaults integerForKey:kNshLaunchAppearanceKey];
        if (mode == 1 || mode == 2) {
            UIUserInterfaceStyle style = (mode == 2) ? UIUserInterfaceStyleDark : UIUserInterfaceStyleLight;
            UIColor *bg = nshLaunchColorFromRgba(mode == 2 ? gNshLaunchDarkRgba : gNshLaunchLightRgba);
            window.overrideUserInterfaceStyle = style;
            window.rootViewController.overrideUserInterfaceStyle = style;
            window.backgroundColor = bg;
            window.rootViewController.viewIfLoaded.backgroundColor = bg;
            [window.rootViewController setNeedsStatusBarAppearanceUpdate];
        }
        if (gNshLaunchWindowObserver != nil) {
            [NSNotificationCenter.defaultCenter removeObserver:gNshLaunchWindowObserver];
            gNshLaunchWindowObserver = nil;
        }
    }];

    NSArray<NSNotificationName> *names = @[
        UIApplicationDidBecomeActiveNotification,
        UIApplicationWillResignActiveNotification,
        UIApplicationDidEnterBackgroundNotification,
        UIApplicationWillTerminateNotification,
    ];
    NSMutableArray<id> *observers = [NSMutableArray arrayWithCapacity:names.count];
    for (NSNotificationName name in names) {
        id obs = [center addObserverForName:name
                                     object:nil
                                      queue:NSOperationQueue.mainQueue
                                 usingBlock:^(__unused NSNotification *note) {
            nshSyncLaunchSnapshotsOnMain();
        }];
        [observers addObject:obs];
    }
    gNshLaunchLifecycleObservers = [observers copy];
}

void nsh_launch_sync(uint8_t mode) {
    NSInteger normalized = (mode == 1 || mode == 2) ? (NSInteger)mode : 0;
    [NSUserDefaults.standardUserDefaults setInteger:normalized forKey:kNshLaunchAppearanceKey];
    if ([NSThread isMainThread]) {
        nshSyncLaunchSnapshotsOnMain();
    } else {
        dispatch_async(dispatch_get_main_queue(), ^{
            nshSyncLaunchSnapshotsOnMain();
        });
    }
}
