#import "native_sheet.h"

@interface NSHCSheetBackdropAnchor : UIView
@property(nonatomic, strong) UIView *backdrop;
@end

@implementation NSHCSheetBackdropAnchor
- (void)didMoveToWindow {
    [super didMoveToWindow];
    [self.backdrop removeFromSuperview];
    self.backdrop = nil;
    UIWindow *window = self.window;
    if (!window) return;

    // NSH 将页面底色同步给 UIWindow。iOS 15–18 的大档位会缩小整个呈现页，
    // 并把状态栏文字切为白色。让缩小后露出的区域为黑色，保留宿主窗口原色。
    UIView *backdrop = [[UIView alloc] initWithFrame:window.bounds];
    backdrop.autoresizingMask = UIViewAutoresizingFlexibleWidth | UIViewAutoresizingFlexibleHeight;
    backdrop.backgroundColor = UIColor.blackColor;
    backdrop.userInteractionEnabled = NO;
    [window insertSubview:backdrop atIndex:0];
    self.backdrop = backdrop;
}
@end

UIView *NSHSheetBackdropAnchor(void) {
    NSHCSheetBackdropAnchor *anchor = [NSHCSheetBackdropAnchor new];
    anchor.userInteractionEnabled = NO;
    return anchor;
}
