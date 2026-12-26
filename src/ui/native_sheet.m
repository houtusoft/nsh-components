#import "native_sheet.h"

extern BOOL NSHCToastSwipe(UIGestureRecognizer *gesture);
extern BOOL NSHCToastHit(UIView *hit);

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
    if (@available(iOS 26.0, *)) return;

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

// NSH 的触摸响应者能保留后续事件，但 UIKit 的 Sheet 拖动仍可同时开始。
// 命中控件时立即识别，只阻止外层的平移，不取消控件自己的触摸。
@interface NSHCSheetControlDrag : UILongPressGestureRecognizer <UIGestureRecognizerDelegate>
@end

@implementation NSHCSheetControlDrag
- (BOOL)canPreventGestureRecognizer:(UIGestureRecognizer *)other {
    return [other isKindOfClass:UIPanGestureRecognizer.class] && !NSHCToastSwipe(other) &&
           [self.view isDescendantOfView:other.view];
}

static BOOL enabledThumb(UIView *view) {
    UIAccessibilityTraits traits = view.accessibilityTraits;
    return (traits & UIAccessibilityTraitAdjustable) && !(traits & UIAccessibilityTraitNotEnabled)
        && !view.hidden && view.alpha > 0.01;
}

- (BOOL)gestureRecognizer:(UIGestureRecognizer *)gesture shouldReceiveTouch:(UITouch *)touch {
    UIView *hit = touch.view;
    if (!hit || [hit isKindOfClass:UIScrollView.class]) return NO;
    if (NSHCToastHit(hit)) return YES;
    if ([hit isKindOfClass:UISlider.class]) return ((UISlider *)hit).enabled;
    if (enabledThumb(hit)) return YES;
    // NSH 色区与通道滑块直接包含调节柄。普通 Slider 的调节柄位于
    // 指示条上，指示条沿轨道铺满一轴，另一轴比触摸区窄。
    for (UIView *part in hit.subviews) {
        if (part.hidden || part.alpha <= 0.01) continue;
        if (enabledThumb(part)) return YES;
        CGSize rail = part.bounds.size, track = hit.bounds.size;
        if (!((rail.width == track.width && rail.height < track.height) ||
              (rail.height == track.height && rail.width < track.width))) continue;
        for (UIView *thumb in part.subviews) {
            if (enabledThumb(thumb)) return YES;
        }
    }
    return NO;
}
@end

@interface NSHCSheetAnchor : NSHCSheetBackdropAnchor
@property(nonatomic, strong) NSHCSheetControlDrag *drag;
@end

@implementation NSHCSheetAnchor
- (void)didMoveToWindow {
    [super didMoveToWindow];
    [self.drag.view removeGestureRecognizer:self.drag];
    self.drag = nil;
    if (!self.window) return;
    // 锚点自己的宿主尺寸为零。只在它所属的 Sheet 内容视图上监听。
    UIView *content = self.superview;
    while (content && ![content.nextResponder isKindOfClass:UIViewController.class]) {
        content = content.superview;
    }
    if (!content || [content isKindOfClass:UIWindow.class]) return;
    NSHCSheetControlDrag *drag = [[NSHCSheetControlDrag alloc] initWithTarget:nil action:NULL];
    drag.minimumPressDuration = 0;
    drag.cancelsTouchesInView = NO;
    drag.delaysTouchesEnded = NO;
    drag.delegate = drag;
    [content addGestureRecognizer:drag];
    self.drag = drag;
}
@end

UIView *NSHSheetAnchor(void) {
    NSHCSheetAnchor *anchor = [NSHCSheetAnchor new];
    anchor.userInteractionEnabled = NO;
    return anchor;
}
