#import <UIKit/UIKit.h>

// 零尺寸的菜单节点只负责给外层行挂交互。预览使用这条真实的行，保留输入内容和尾部按钮。
@interface NSHBasicRowMenu : UIView <UIContextMenuInteractionDelegate>
@property(nonatomic,strong) UIContextMenuInteraction *menu;
@property(nonatomic,copy) NSArray<NSString *> *actions;
@property(nonatomic,copy) void (^selectAction)(const char *);
@end

@implementation NSHBasicRowMenu
- (void)didMoveToWindow {
    [super didMoveToWindow];
    UIView *row = self.superview.superview;
    if (self.window && row && self.menu.view != row) [row addInteraction:self.menu];
}
- (void)willMoveToWindow:(UIWindow *)window {
    if (!window) [self.menu.view removeInteraction:self.menu];
    [super willMoveToWindow:window];
}
- (UIContextMenuConfiguration *)contextMenuInteraction:(UIContextMenuInteraction *)interaction
                       configurationForMenuAtLocation:(CGPoint)location {
    UIView *row = interaction.view;
    if (!row.window || !self.actions.count) return nil;
    for (UIView *v = [row hitTest:location withEvent:nil]; v && v != row; v = v.superview) {
        if ([v isKindOfClass:UIControl.class] || [v isKindOfClass:UITextView.class]) return nil;
    }
    __weak NSHBasicRowMenu *weak = self;
    return [UIContextMenuConfiguration configurationWithIdentifier:nil previewProvider:nil
        actionProvider:^UIMenu *(__unused NSArray<UIMenuElement *> *suggested) {
            NSMutableArray *items = [NSMutableArray array];
            for (NSString *title in weak.actions) {
                [items addObject:[UIAction actionWithTitle:title image:nil identifier:nil handler:^(__unused UIAction *action) {
                    NSHBasicRowMenu *menu = weak;
                    if (menu.window && menu.selectAction) menu.selectAction(title.UTF8String);
                }]];
            }
            return [UIMenu menuWithChildren:items];
        }];
}
- (UITargetedPreview *)preview {
    UIView *row = self.menu.view;
    if (!row.window) return nil;
    UIPreviewParameters *params = [UIPreviewParameters new];
    params.backgroundColor = row.backgroundColor ?: UIColor.clearColor;
    CAShapeLayer *mask = [row.layer.mask isKindOfClass:CAShapeLayer.class] ? (CAShapeLayer *)row.layer.mask : nil;
    params.visiblePath = mask.path ? [UIBezierPath bezierPathWithCGPath:mask.path] : [UIBezierPath bezierPathWithRoundedRect:row.bounds
        byRoundingCorners:(UIRectCorner)row.layer.maskedCorners
        cornerRadii:CGSizeMake(row.layer.cornerRadius, row.layer.cornerRadius)];
    return [[UITargetedPreview alloc] initWithView:row parameters:params];
}
- (UITargetedPreview *)contextMenuInteraction:(UIContextMenuInteraction *)interaction
    previewForHighlightingMenuWithConfiguration:(UIContextMenuConfiguration *)configuration {
    return [self preview];
}
- (UITargetedPreview *)contextMenuInteraction:(UIContextMenuInteraction *)interaction
    previewForDismissingMenuWithConfiguration:(UIContextMenuConfiguration *)configuration {
    return [self preview];
}
@end

void *nsh_basic_menu_create(void (^callback)(const char *)) {
    NSHBasicRowMenu *view = [NSHBasicRowMenu new];
    view.userInteractionEnabled = NO;
    view.selectAction = callback;
    view.menu = [[UIContextMenuInteraction alloc] initWithDelegate:view];
    return (__bridge_retained void *)view;
}
void nsh_basic_menu_update(NSHBasicRowMenu *view, NSString *items) {
    view.actions = [NSJSONSerialization JSONObjectWithData:[items dataUsingEncoding:NSUTF8StringEncoding] options:0 error:nil];
}
void nsh_basic_menu_detach(NSHBasicRowMenu *view) {
    view.selectAction = nil;
    [view.menu.view removeInteraction:view.menu];
}

// 返回只改变背景层的可见性。路由和无障碍选中状态仍由 opened 控制。
@interface NSHBasicSelection : UIView
@property(nonatomic,weak) UIView *leaving;
@property(nonatomic,strong) CADisplayLink *frames;
@property(nonatomic,assign) BOOL selected;
@end

@implementation NSHBasicSelection
- (void)stop {
    [self.frames invalidate];
    self.frames = nil;
    self.leaving = nil;
}
- (void)frameChanged {
    UIView *page = self.leaving;
    CALayer *layer = page.layer.presentationLayer;
    if (!self.window || !self.selected || !page.window) {
        [self stop];
        return;
    }
    if (!layer || !page.superview) return;
    CGRect visible = CGRectIntersection(layer.frame, page.superview.bounds);
    if (CGRectGetWidth(visible) <= CGRectGetWidth(page.bounds) * 0.2) {
        self.alpha = 0;
        [self stop];
    }
}
- (void)didMoveToWindow {
    [super didMoveToWindow];
    [self stop];
    self.alpha = 1;
    if (!self.window || !self.selected) return;
    // 等 UIKit 将页面装入转场容器后再读取协调器，避免在 push 途中误认成返回。
    dispatch_async(dispatch_get_main_queue(), ^{ [self observeReturn]; });
}
- (void)observeReturn {
    if (!self.window || !self.selected) return;
    UIResponder *owner = self;
    while (owner && ![owner isKindOfClass:UIViewController.class]) owner = owner.nextResponder;
    UIViewController *vc = (UIViewController *)owner;
    id<UIViewControllerTransitionCoordinator> transition = vc.navigationController.transitionCoordinator;
    UIViewController *to = [transition viewControllerForKey:UITransitionContextToViewControllerKey];
    if (!to || ![self isDescendantOfView:to.view] || self.frames) return;
    __weak NSHBasicSelection *weak = self;
    void (^confirmed)(id<UIViewControllerTransitionCoordinatorContext>) = ^(id<UIViewControllerTransitionCoordinatorContext> context) {
        NSHBasicSelection *view = weak;
        if (!view.window || !view.selected || context.isCancelled) return;
        UIView *page = [context viewForKey:UITransitionContextFromViewKey] ?: [context viewControllerForKey:UITransitionContextFromViewControllerKey].view;
        // iOS 26 可能移动页面外的包装视图，取容器内实际参与滑动的那一层。
        if (![page isDescendantOfView:context.containerView] || page == context.containerView) return;
        while (page.superview != context.containerView) page = page.superview;
        [view stop];
        view.leaving = page;
        view.frames = [CADisplayLink displayLinkWithTarget:view selector:@selector(frameChanged)];
        [view.frames addToRunLoop:NSRunLoop.mainRunLoop forMode:NSRunLoopCommonModes];
    };
    BOOL observing = [transition animateAlongsideTransition:nil completion:^(id<UIViewControllerTransitionCoordinatorContext> context) {
        [weak stop];
        if (context.isCancelled) weak.alpha = 1;
    }];
    if (!observing) return;
    if (transition.isInteractive) [transition notifyWhenInteractionChangesUsingBlock:confirmed];
    else confirmed(transition);
}
@end

void *nsh_basic_selection_create(void) {
    NSHBasicSelection *view = [NSHBasicSelection new];
    view.userInteractionEnabled = NO;
    return (__bridge_retained void *)view;
}
void nsh_basic_selection_update(NSHBasicSelection *view, BOOL selected, uint32_t rgba) {
    if (selected != view.selected) {
        [view stop];
        view.selected = selected;
        view.alpha = 1;
    }
    view.backgroundColor = selected ? [UIColor colorWithRed:(rgba>>24)/255. green:((rgba>>16)&255)/255.
        blue:((rgba>>8)&255)/255. alpha:(rgba&255)/255.] : nil;
}
