#import <UIKit/UIKit.h>

// 仅在当前窗口有提示时监听。NSH 将弹窗中的提示移到同一窗口的另一个视图树。
@interface NSHCToastPan : UIPanGestureRecognizer <UIGestureRecognizerDelegate>
@property(nonatomic, weak) UIView *root;
@property(nonatomic, copy) NSDictionary<NSString *, NSString *> *targets;
@property(nonatomic, copy) void (^dismiss)(NSString *);
@property(nonatomic, weak) UIView *card;
@property(nonatomic) CGPoint origin;
@property(nonatomic) CGFloat offset;
@property(nonatomic, copy) NSString *identifier;
@end

@implementation NSHCToastPan
- (UIView *)cardAt:(UIView *)hit {
    for (UIView *view = hit; view; view = view.superview) {
        NSString *key = view.accessibilityIdentifier;
        if (key && self.targets[key]) return view;
    }
    return nil;
}

- (BOOL)gestureRecognizer:(UIGestureRecognizer *)gesture shouldReceiveTouch:(UITouch *)touch {
    if (!self.root.window || self.numberOfTouches) return NO;
    self.origin = [touch locationInView:self.view];
    self.offset = 0;
    self.card = [self cardAt:touch.view];
    self.identifier = self.card ? self.targets[self.card.accessibilityIdentifier] : nil;
    return self.identifier != nil;
}

- (BOOL)gestureRecognizerShouldBegin:(UIGestureRecognizer *)gesture {
    // UIKit 刚进入识别阶段时 translation 可能仍为零，以按下点判断方向。
    CGPoint point = [self locationInView:self.view];
    CGPoint d = CGPointMake(point.x - self.origin.x, point.y - self.origin.y);
    if (CGPointEqualToPoint(d, CGPointZero)) d = [self velocityInView:self.view];
    return self.card && fabs(d.x) > fabs(d.y);
}

// NSH 退场会读取 presentationLayer.transform 作为动画起点。
// 单独叠加 position.x，防止横移被计入退场变换并再次回到中心。
- (void)slide:(CGFloat)x to:(CGFloat)end duration:(CGFloat)seconds {
    CABasicAnimation *move = [CABasicAnimation animationWithKeyPath:@"position.x"];
    move.additive = YES;
    move.fromValue = @(x);
    move.toValue = @(end);
    move.duration = seconds;
    move.timingFunction = [CAMediaTimingFunction functionWithName:kCAMediaTimingFunctionEaseOut];
    move.removedOnCompletion = end == 0;
    move.fillMode = kCAFillModeForwards;
    [self.card.layer addAnimation:move forKey:@"nsh-components.toast.slide"];
}

- (void)pan {
    NSString *key = self.card.accessibilityIdentifier;
    if (!self.card.window || !key || ![self.identifier isEqual:self.targets[key]]) {
        [self.card.layer removeAnimationForKey:@"nsh-components.toast.slide"];
        self.card = nil;
        return;
    }
    CGFloat x = [self locationInView:self.view].x - self.origin.x;
    if (self.state == UIGestureRecognizerStateBegan || self.state == UIGestureRecognizerStateChanged) {
        self.offset = x;
        [self slide:x to:x duration:0];
        return;
    }
    // 从最后送到屏幕的位移继续，结束事件的触点可能已有偏差。
    x = self.offset;
    CGFloat speed = [self velocityInView:self.view].x;
    BOOL close = self.state == UIGestureRecognizerStateEnded &&
        (fabs(x) >= 50 || (fabs(speed) >= 500 && x * speed > 0));
    CGFloat end = close ? copysign(self.view.bounds.size.width, x) : 0;
    [self slide:x to:end duration:UIAccessibilityIsReduceMotionEnabled() ? 0 : 0.18];
    if (close) {
        self.dismiss(self.identifier);
        // 队列在退出期间仍允许同 ID 更新，避免复用视图时残留横向偏移。
        __weak CALayer *layer = self.card.layer;
        CAAnimation *exit = [layer animationForKey:@"nsh-components.toast.slide"];
        dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 250 * NSEC_PER_MSEC), dispatch_get_main_queue(), ^{
            if ([layer animationForKey:@"nsh-components.toast.slide"] == exit)
                [layer removeAnimationForKey:@"nsh-components.toast.slide"];
        });
    }
    self.card = nil;
}
@end

BOOL NSHCToastSwipe(UIGestureRecognizer *gesture) {
    return [gesture isKindOfClass:NSHCToastPan.class];
}

BOOL NSHCToastHit(UIView *hit) {
    for (UIGestureRecognizer *item in hit.window.gestureRecognizers) {
        if ([item isKindOfClass:NSHCToastPan.class] && [(NSHCToastPan *)item cardAt:hit]) return YES;
    }
    return NO;
}

void NSHCToastStop(UIView *root) {
    for (UIGestureRecognizer *item in root.window.gestureRecognizers) {
        if ([item isKindOfClass:NSHCToastPan.class] && ((NSHCToastPan *)item).root == root)
            [item.view removeGestureRecognizer:item];
    }
}

void NSHCToastWatch(UIView *root, NSString *json, void (^dismiss)(NSString *)) {
    NSDictionary *targets = [NSJSONSerialization JSONObjectWithData:[json dataUsingEncoding:NSUTF8StringEncoding] options:0 error:nil];
    // 更新其他提示时保留正在拖动的卡片和起点。
    for (UIGestureRecognizer *item in root.window.gestureRecognizers) {
        if (![item isKindOfClass:NSHCToastPan.class]) continue;
        NSHCToastPan *existing = (NSHCToastPan *)item;
        if (existing.root == root) {
            existing.targets = targets;
            existing.dismiss = dismiss;
            return;
        }
    }
    NSHCToastPan *pan = [NSHCToastPan new];
    [pan addTarget:pan action:@selector(pan)];
    pan.root = root;
    pan.targets = targets;
    pan.dismiss = dismiss;
    pan.maximumNumberOfTouches = 1;
    pan.delegate = pan;
    pan.delaysTouchesEnded = NO;
    [root.window addGestureRecognizer:pan];
}
