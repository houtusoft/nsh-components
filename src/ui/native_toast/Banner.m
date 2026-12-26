#import <UIKit/UIKit.h>

// 锚点只负责找到当前窗口。胶囊直接挂在窗口上，手势不经过下方 Sheet。
@interface NSHCNotice : UIView
@property(nonatomic, strong) UIVisualEffectView *material;
@property(nonatomic) BOOL loading;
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

@interface NSHCBannerAnchor : UIView
@property(nonatomic, copy) void (^dismiss)(uint64_t);
@property(nonatomic, strong) NSDictionary *message;
@property(nonatomic, strong) NSHCNotice *notice;
@end

@implementation NSHCBannerAnchor
- (void)didMoveToWindow {
    [super didMoveToWindow];
    [self.notice removeFromSuperview];
    self.notice = nil;
    if (self.window && self.message) [self show];
}

- (void)show {
    UIWindow *window = self.window;
    NSDictionary *m = self.message;
    if (!window || !m) return;
    [self.notice removeFromSuperview];
    NSHCNotice *v = [NSHCNotice new];
    self.notice = v;
    NSString *kind = m[@"kind"];
    BOOL hud = [kind isEqual:@"Loading"];
    v.loading = hud;
    v.translatesAutoresizingMaskIntoConstraints = NO;
    v.overrideUserInterfaceStyle = [m[@"dark"] boolValue] ? UIUserInterfaceStyleDark : UIUserInterfaceStyleLight;
    v.layer.shadowColor = UIColor.blackColor.CGColor;
    v.layer.shadowOpacity = 0.19;
    v.layer.shadowRadius = 15;
    v.layer.shadowOffset = CGSizeMake(0, 6);
    v.userInteractionEnabled = !hud;
    v.isAccessibilityElement = YES;
    v.accessibilityTraits = UIAccessibilityTraitStaticText;
    NSString *subtitle = m[@"subtitle"];
    v.accessibilityLabel = subtitle.length ? [NSString stringWithFormat:@"%@，%@",m[@"title"],subtitle] : m[@"title"];
    uint64_t serial = [m[@"serial"] unsignedLongLongValue];
    __weak NSHCBannerAnchor *weakSelf = self;
    v.dismiss = ^{
        NSHCBannerAnchor *anchor = weakSelf;
        if (anchor && serial == [anchor.message[@"serial"] unsignedLongLongValue]) anchor.dismiss(serial);
    };
    if (!hud) [v addGestureRecognizer:[[UIPanGestureRecognizer alloc] initWithTarget:v action:@selector(drag:)]];

    UIVisualEffectView *blur = [[UIVisualEffectView alloc] initWithEffect:
        [UIBlurEffect effectWithStyle:UIBlurEffectStyleSystemMaterial]];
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
    stack.spacing = hud ? 16 : 12;
    if (hud) {
        stack.axis = UILayoutConstraintAxisVertical;
        UIActivityIndicatorView *spinner = [[UIActivityIndicatorView alloc] initWithActivityIndicatorStyle:UIActivityIndicatorViewStyleLarge];
        spinner.color = primary(m);
        [spinner startAnimating];
        [stack addArrangedSubview:spinner];
    } else if ([kind isEqual:@"Success"] || [kind isEqual:@"Error"]) {
        BOOL ok = [kind isEqual:@"Success"];
        UIImage *symbol = [UIImage systemImageNamed:ok ? @"checkmark" : @"xmark"
            withConfiguration:[UIImageSymbolConfiguration configurationWithPointSize:19 weight:UIImageSymbolWeightBold]];
        UIImageView *icon = [[UIImageView alloc] initWithImage:symbol];
        icon.contentMode = UIViewContentModeScaleAspectFit;
        [icon setContentHuggingPriority:UILayoutPriorityRequired forAxis:UILayoutConstraintAxisHorizontal];
        icon.tintColor = ok ? UIColor.systemBlueColor : UIColor.systemRedColor;
        [icon setContentCompressionResistancePriority:UILayoutPriorityRequired forAxis:UILayoutConstraintAxisHorizontal];
        [stack addArrangedSubview:icon];
    }
    [stack addArrangedSubview:text];
    [blur.contentView addSubview:stack];
    [window addSubview:v];
    UILayoutGuide *safe = window.safeAreaLayoutGuide;
    CGFloat pad = hud ? 22 : 16;
    [NSLayoutConstraint activateConstraints:@[
        [v.centerXAnchor constraintEqualToAnchor:safe.centerXAnchor],
        hud ? [v.centerYAnchor constraintEqualToAnchor:window.centerYAnchor] : [v.topAnchor constraintEqualToAnchor:safe.topAnchor constant:4],
        [v.widthAnchor constraintLessThanOrEqualToAnchor:safe.widthAnchor constant:-32],
        [v.widthAnchor constraintLessThanOrEqualToConstant:420],
        [v.widthAnchor constraintGreaterThanOrEqualToConstant:hud ? 152 : 176],
        [v.heightAnchor constraintGreaterThanOrEqualToConstant:hud ? 132 : 48],
        [stack.leadingAnchor constraintEqualToAnchor:v.leadingAnchor constant:pad],
        [stack.trailingAnchor constraintEqualToAnchor:v.trailingAnchor constant:-pad],
        [stack.centerYAnchor constraintEqualToAnchor:v.centerYAnchor],
        [stack.topAnchor constraintGreaterThanOrEqualToAnchor:v.topAnchor constant:hud ? 22 : 9],
    ]];
    [window layoutIfNeeded];
    UIAccessibilityPostNotification(UIAccessibilityAnnouncementNotification, v.accessibilityLabel);
    v.transform = v.outside;
    v.alpha = 0;
    [UIView animateWithDuration:hud ? 0.2 : 0.42 delay:0 usingSpringWithDamping:0.84 initialSpringVelocity:0.4
        options:UIViewAnimationOptionAllowUserInteraction
        animations:^{ v.alpha = 1; v.transform = CGAffineTransformIdentity; } completion:nil];
}
@end

UIView *NSHCBannerCreate(void (^dismiss)(uint64_t)) NS_RETURNS_RETAINED {
    NSHCBannerAnchor *anchor = [NSHCBannerAnchor new];
    anchor.dismiss = dismiss;
    return anchor;
}

void NSHCBannerUpdate(NSHCBannerAnchor *anchor, NSString *json) {
    id value = [NSJSONSerialization JSONObjectWithData:[json dataUsingEncoding:NSUTF8StringEncoding]
        options:NSJSONReadingFragmentsAllowed error:nil];
    anchor.message = [value isKindOfClass:NSDictionary.class] ? value : nil;
    if (anchor.message) [anchor show];
    else {
        [anchor.notice leave];
        anchor.notice = nil;
    }
}
