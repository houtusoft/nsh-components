#import <UIKit/UIKit.h>

// 锚点只负责找到当前窗口。胶囊直接挂在窗口上，手势不经过下方 Sheet。
@interface NSHCNotice : UIView
@property(nonatomic, strong) UIVisualEffectView *material;
@property(nonatomic) BOOL loading;
@property(nonatomic, strong) UIActivityIndicatorView *spinner;
@property(nonatomic, copy) void (^dismiss)(void);
@end

@implementation NSHCNotice
- (void)layoutSubviews {
    [super layoutSubviews];
    CGFloat radius = self.loading ? 20 : MIN(32, self.bounds.size.height / 2);
    self.material.layer.cornerRadius = radius;
    self.layer.shadowPath = [UIBezierPath bezierPathWithRoundedRect:self.bounds cornerRadius:radius].CGPath;
}

- (void)drag:(UIPanGestureRecognizer *)pan {
    CGFloat y = [pan translationInView:self.window].y;
    if (pan.state == UIGestureRecognizerStateChanged || pan.state == UIGestureRecognizerStateBegan) {
        self.transform = CGAffineTransformMakeTranslation(0, MIN(y, y * 0.18));
    } else if (pan.state == UIGestureRecognizerStateEnded &&
               (y < -24 || [pan velocityInView:self.window].y < -450)) {
        self.dismiss();
    } else {
        [UIView animateWithDuration:0.28 delay:0 usingSpringWithDamping:0.82 initialSpringVelocity:0
                            options:UIViewAnimationOptionBeginFromCurrentState | UIViewAnimationOptionAllowUserInteraction
                         animations:^{ self.transform = CGAffineTransformIdentity; } completion:nil];
    }
}

- (BOOL)accessibilityPerformEscape {
    if (self.loading) return NO;
    self.dismiss();
    return YES;
}

- (CGAffineTransform)outside {
    if (UIAccessibilityIsReduceMotionEnabled()) return CGAffineTransformIdentity;
    if (self.loading) return CGAffineTransformMakeScale(0.9, 0.9);
    return CGAffineTransformMakeTranslation(0, -self.center.y - self.bounds.size.height / 2 - 10);
}

- (void)leave {
    self.userInteractionEnabled = NO;
    [UIView animateWithDuration:0.19 delay:0 options:UIViewAnimationOptionBeginFromCurrentState | UIViewAnimationOptionCurveEaseIn
        animations:^{ self.transform = self.outside; self.alpha = 0; }
        completion:^(__unused BOOL finished) { [self removeFromSuperview]; }];
}
@end

static UILabel *label(NSString *text, CGFloat size, BOOL secondary) {
    UILabel *v = [UILabel new];
    v.text = text;
    v.font = [[UIFontMetrics defaultMetrics] scaledFontForFont:
        [UIFont systemFontOfSize:size weight:secondary ? UIFontWeightRegular : UIFontWeightSemibold]
        maximumPointSize:24];
    v.textColor = secondary ? UIColor.secondaryLabelColor : UIColor.labelColor;
    v.textAlignment = NSTextAlignmentCenter;
    v.numberOfLines = 2;
    return v;
}

static UIColor *primary(NSDictionary *message) {
    uint32_t c = [message[@"primary"] unsignedIntValue];
    return [UIColor colorWithRed:(c>>24)/255. green:((c>>16)&255)/255. blue:((c>>8)&255)/255. alpha:1];
}

// 入场后再落笔。两条斜线共用起点时间，减少动态效果时直接显示最终路径。
static UIView *statusIcon(BOOL success) {
    UIView *icon = [UIView new];
    CGFloat side = success ? 24 : 18;
    [NSLayoutConstraint activateConstraints:@[
        [icon.widthAnchor constraintEqualToConstant:side],
        [icon.heightAnchor constraintEqualToConstant:side],
    ]];
    CFTimeInterval start = CACurrentMediaTime() + 0.20;
    for (int i = 0; i < (success ? 1 : 2); i++) {
        UIBezierPath *path = [UIBezierPath bezierPath];
        if (success) {
            [path moveToPoint:CGPointMake(2, 12)];
            [path addLineToPoint:CGPointMake(9, 19)];
            [path addLineToPoint:CGPointMake(22, 5)];
        } else {
            [path moveToPoint:CGPointMake(2, i ? 16 : 2)];
            [path addLineToPoint:CGPointMake(16, i ? 2 : 16)];
        }
        CAShapeLayer *stroke = [CAShapeLayer layer];
        stroke.path = path.CGPath;
        stroke.fillColor = nil;
        stroke.strokeColor = (success ? UIColor.systemBlueColor : UIColor.systemRedColor).CGColor;
        stroke.lineWidth = 4;
        stroke.lineJoin = kCALineJoinRound;
        stroke.lineCap = kCALineCapRound;
        [icon.layer addSublayer:stroke];
        if (!UIAccessibilityIsReduceMotionEnabled()) {
            CABasicAnimation *draw = [CABasicAnimation animationWithKeyPath:@"strokeEnd"];
            draw.fromValue = @0;
            draw.toValue = @1;
            draw.duration = success ? 0.25 : 0.22;
            draw.beginTime = start;
            draw.fillMode = kCAFillModeBackwards;
            draw.timingFunction = [CAMediaTimingFunction functionWithName:kCAMediaTimingFunctionEaseInEaseOut];
            [stroke addAnimation:draw forKey:@"draw"];
        }
    }
    return icon;
}

@interface NSHCBannerAnchor : UIView
@property(nonatomic, copy) void (^dismiss)(uint64_t);
@property(nonatomic, copy) NSArray<NSDictionary *> *messages;
@property(nonatomic, strong) NSMutableDictionary<NSNumber *, NSHCNotice *> *notices;
@property(nonatomic, weak) NSHCNotice *topNotice;
- (void)syncNotices;
@end

@implementation NSHCBannerAnchor
- (void)didMoveToWindow {
    [super didMoveToWindow];
    for (NSHCNotice *notice in self.notices.allValues) [notice removeFromSuperview];
    [self.notices removeAllObjects];
    [self syncNotices];
}

- (void)syncNotices {
    if (!self.window) return;
    NSMutableSet *obsolete = [NSMutableSet setWithArray:self.notices.allKeys];
    for (NSDictionary *m in self.messages) [obsolete removeObject:m[@"serial"]];
    for (NSNumber *serial in obsolete) {
        NSHCNotice *notice = self.notices[serial];
        // 底层到期就地移除，避免从上层的侧边滑出。
        if (notice == self.topNotice) [notice leave];
        else [notice removeFromSuperview];
        [self.notices removeObjectForKey:serial];
    }
    for (NSDictionary *m in self.messages) {
        NSNumber *serial = m[@"serial"];
        BOOL top = m == self.messages.lastObject;
        NSHCNotice *notice = self.notices[serial];
        if (!notice) {
            notice = [self show:m];
            self.notices[serial] = notice;
            if (top) UIAccessibilityPostNotification(UIAccessibilityAnnouncementNotification, notice.accessibilityLabel);
        }
        if (top) self.topNotice = notice;
        notice.userInteractionEnabled = top && !notice.loading;
        notice.isAccessibilityElement = top;
        notice.overrideUserInterfaceStyle = [m[@"dark"] boolValue] ? UIUserInterfaceStyleDark : UIUserInterfaceStyleLight;
        notice.spinner.color = primary(m);
    }
}

- (NSHCNotice *)show:(NSDictionary *)m {
    UIWindow *window = self.window;
    NSHCNotice *v = [NSHCNotice new];
    NSString *kind = m[@"kind"];
    BOOL hud = [kind isEqual:@"Loading"];
    v.loading = hud;
    v.translatesAutoresizingMaskIntoConstraints = NO;
    v.overrideUserInterfaceStyle = [m[@"dark"] boolValue] ? UIUserInterfaceStyleDark : UIUserInterfaceStyleLight;
    v.layer.shadowColor = UIColor.blackColor.CGColor;
    v.layer.shadowOpacity = 0.19;
    v.layer.shadowRadius = 15;
    v.layer.shadowOffset = CGSizeMake(0, 6);
    v.accessibilityTraits = UIAccessibilityTraitStaticText;
    NSString *subtitle = m[@"subtitle"];
    v.accessibilityLabel = subtitle.length ? [NSString stringWithFormat:@"%@，%@",m[@"title"],subtitle] : m[@"title"];
    uint64_t serial = [m[@"serial"] unsignedLongLongValue];
    __weak NSHCBannerAnchor *weakSelf = self;
    v.dismiss = ^{
        NSHCBannerAnchor *anchor = weakSelf;
        if (anchor && serial == [anchor.messages.lastObject[@"serial"] unsignedLongLongValue]) anchor.dismiss(serial);
    };
    if (!hud) [v addGestureRecognizer:[[UIPanGestureRecognizer alloc] initWithTarget:v action:@selector(drag:)]];

    UIVisualEffectView *blur = [[UIVisualEffectView alloc] initWithEffect:
        [UIBlurEffect effectWithStyle:hud ? UIBlurEffectStyleSystemMaterial : UIBlurEffectStyleSystemThickMaterial]];
    v.material = blur;
    blur.clipsToBounds = YES;
    blur.layer.cornerCurve = kCACornerCurveContinuous;
    blur.autoresizingMask = UIViewAutoresizingFlexibleWidth | UIViewAutoresizingFlexibleHeight;
    [v addSubview:blur];
    UIStackView *text = [UIStackView new];
    text.axis = UILayoutConstraintAxisVertical;
    text.spacing = 2;
    [text addArrangedSubview:label(m[@"title"], hud ? 17 : 15, NO)];
    if (subtitle.length) [text addArrangedSubview:label(subtitle, 13, YES)];
    UIStackView *stack = [UIStackView new];
    stack.translatesAutoresizingMaskIntoConstraints = NO;
    stack.alignment = UIStackViewAlignmentCenter;
    stack.spacing = hud ? 16 : [m[@"iconSpacing"] doubleValue];
    BOOL hasIcon = [kind isEqual:@"Success"] || [kind isEqual:@"Error"];
    if (hud) {
        stack.axis = UILayoutConstraintAxisVertical;
        UIActivityIndicatorView *spinner = [[UIActivityIndicatorView alloc] initWithActivityIndicatorStyle:UIActivityIndicatorViewStyleLarge];
        v.spinner = spinner;
        [spinner startAnimating];
        [stack addArrangedSubview:spinner];
    } else if (hasIcon) {
        [stack addArrangedSubview:statusIcon([kind isEqual:@"Success"])];
    }
    [stack addArrangedSubview:text];
    [blur.contentView addSubview:stack];
    [window addSubview:v];
    UILayoutGuide *safe = window.safeAreaLayoutGuide;
    CGFloat pad = hud ? 22 : 16;
    // 短文案相对整个胶囊居中。空间不足时先让出右侧留白，再允许文字换行。
    if (hasIcon) {
        NSLayoutConstraint *center = [text.centerXAnchor constraintEqualToAnchor:v.centerXAnchor];
        center.priority = 749;
        center.active = YES;
        NSLayoutConstraint *compact = [v.widthAnchor constraintLessThanOrEqualToConstant:260];
        compact.priority = 751;
        compact.active = YES;
    }
    [NSLayoutConstraint activateConstraints:@[
        [v.centerXAnchor constraintEqualToAnchor:safe.centerXAnchor],
        hud ? [v.centerYAnchor constraintEqualToAnchor:window.centerYAnchor] : [v.topAnchor constraintEqualToAnchor:safe.topAnchor constant:4],
        [v.widthAnchor constraintLessThanOrEqualToAnchor:safe.widthAnchor constant:-32],
        [v.widthAnchor constraintLessThanOrEqualToConstant:420],
        [v.widthAnchor constraintGreaterThanOrEqualToConstant:hud ? 152 : (hasIcon ? 196 : 176)],
        [v.heightAnchor constraintGreaterThanOrEqualToConstant:hud ? 132 : 50],
        [stack.leadingAnchor constraintEqualToAnchor:v.leadingAnchor constant:pad],
        [stack.trailingAnchor constraintLessThanOrEqualToAnchor:v.trailingAnchor constant:-pad],
        [stack.centerYAnchor constraintEqualToAnchor:v.centerYAnchor],
        [stack.topAnchor constraintGreaterThanOrEqualToAnchor:v.topAnchor constant:hud ? 22 : 9],
    ]];
    if (!hasIcon) [stack.centerXAnchor constraintEqualToAnchor:v.centerXAnchor].active = YES;
    [window layoutIfNeeded];
    v.transform = v.outside;
    v.alpha = 0;
    [UIView animateWithDuration:hud ? 0.2 : 0.5 delay:0 usingSpringWithDamping:0.84 initialSpringVelocity:0.4
        options:UIViewAnimationOptionAllowUserInteraction
        animations:^{ v.alpha = 1; v.transform = CGAffineTransformIdentity; } completion:nil];
    return v;
}
@end

UIView *NSHCBannerCreate(void (^dismiss)(uint64_t)) NS_RETURNS_RETAINED {
    NSHCBannerAnchor *anchor = [NSHCBannerAnchor new];
    anchor.dismiss = dismiss;
    anchor.notices = [NSMutableDictionary dictionary];
    return anchor;
}

void NSHCBannerUpdate(NSHCBannerAnchor *anchor, NSString *json) {
    id value = [NSJSONSerialization JSONObjectWithData:[json dataUsingEncoding:NSUTF8StringEncoding]
        options:NSJSONReadingFragmentsAllowed error:nil];
    anchor.messages = [value isKindOfClass:NSArray.class] ? value : nil;
    [anchor syncNotices];
}
