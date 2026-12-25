#import "../native_select/Select.h"

typedef void (*NSHListEmit)(void *, const uint8_t *, size_t);
static BOOL NSHListCanHighlight(NSDictionary *row) {
    return row && ![row[@"disabled"] boolValue] && ![@[@"choose",@"dropdown",@"input",@"area"] containsObject:row[@"kind"]];
}

@interface NSHListCell : UICollectionViewListCell
@property(nonatomic,strong) UIView *accessoryView;
@end

// 未设置行菜单时，标题和空白处的触摸也直接交给尾部按钮。
@interface NSHListMenuButton : UIButton
@property(nonatomic,weak) NSHListCell *row;
@property(nonatomic,assign) BOOL hasRowMenu;
@property(nonatomic,copy) void (^onOpen)(void);
@end
@implementation NSHListMenuButton
- (BOOL)pointInside:(CGPoint)point withEvent:(UIEvent *)event {
    if (!self.row || self.hasRowMenu) return [super pointInside:point withEvent:event];
    NSHListCell *cell = self.row;
    return cell && CGRectContainsPoint(cell.bounds, [self convertPoint:point toView:cell]);
}
- (void)contextMenuInteraction:(UIContextMenuInteraction *)interaction willDisplayMenuForConfiguration:(UIContextMenuConfiguration *)configuration animator:(id<UIContextMenuInteractionAnimating>)animator {
    [self.window endEditing:YES];
    [super contextMenuInteraction:interaction willDisplayMenuForConfiguration:configuration animator:animator];
    if (self.onOpen) self.onOpen();
    if (!self.row) self.alpha = 0.6;
    else if (self.row.accessoryView == self) self.row.contentView.alpha = 0.6;
}
- (void)contextMenuInteraction:(UIContextMenuInteraction *)interaction willEndForConfiguration:(UIContextMenuConfiguration *)configuration animator:(id<UIContextMenuInteractionAnimating>)animator {
    [super contextMenuInteraction:interaction willEndForConfiguration:configuration animator:animator];
    if (!self.row) self.alpha = 1;
    else if (self.row.accessoryView == self) self.row.contentView.alpha = 1;
}
@end

@implementation NSHListCell
- (UICollectionViewLayoutAttributes *)preferredLayoutAttributesFittingAttributes:(UICollectionViewLayoutAttributes *)attributes {
    UICollectionViewLayoutAttributes *fit = [super preferredLayoutAttributesFittingAttributes:attributes];
    // 系统列表按正文自适应，另为多行输入配件留出上下各 8 pt。
    if ([self.accessoryView isKindOfClass:UITextView.class]) {
        CGFloat minimum = CGRectGetHeight(self.accessoryView.bounds) + 16;
        fit.size = CGSizeMake(fit.size.width, MAX(fit.size.height, minimum));
    }
    return fit;
}
- (UIView *)hitTest:(CGPoint)point withEvent:(UIEvent *)event {
    UIView *hit = [super hitTest:point withEvent:event];
    if (hit && [self.accessoryView isKindOfClass:NSHListMenuButton.class]) {
        NSHListMenuButton *button = (NSHListMenuButton *)self.accessoryView;
        // 右侧按钮原生处理长按和滑动选取，正文区域仍由列表区分轻点与行菜单。
        if (![button pointInside:[self convertPoint:point toView:button] withEvent:event]) return self;
        return button;
    }
    return hit;
}
@end

@interface NSHListData : UICollectionViewDiffableDataSource<NSString *, NSString *>
@property(nonatomic,copy) NSDictionary *groups;
@property(nonatomic,copy) NSDictionary *rows;
@end
@implementation NSHListData
- (NSDictionary *)groupAtIndex:(NSInteger)index {
    NSString *key = [self sectionIdentifierForIndex:index];
    return key ? self.groups[key] : nil;
}
@end

// 取色时只更新配件，保留原行位置和浮窗锚点。
@interface NSHListColorAccessory : UIView
@property(nonatomic,strong) UILabel *label;
@property(nonatomic,strong) UIView *dot;
@end
@implementation NSHListColorAccessory
- (instancetype)init {
    if (!(self = [super initWithFrame:CGRectMake(0, 0, 108, 32)])) return nil;
    self.userInteractionEnabled = NO;
    _dot = [[UIView alloc] initWithFrame:CGRectMake(80, 5, 22, 22)];
    _dot.layer.cornerRadius = 11;
    _dot.layer.borderWidth = 1;
    _label = [[UILabel alloc] initWithFrame:CGRectMake(0, 0, 74, 32)];
    _label.textColor = UIColor.secondaryLabelColor;
    _label.textAlignment = NSTextAlignmentRight;
    _label.font = [UIFont monospacedSystemFontOfSize:13 weight:UIFontWeightRegular];
    [self addSubview:_label];
    [self addSubview:_dot];
    return self;
}
- (void)update:(NSDictionary *)row {
    unsigned hex = [row[@"swatch"] unsignedIntValue];
    self.label.text = row[@"value"];
    self.dot.layer.borderColor = UIColor.separatorColor.CGColor;
    self.dot.backgroundColor = [UIColor colorWithRed:((hex>>16)&255)/255. green:((hex>>8)&255)/255. blue:(hex&255)/255. alpha:1.];
}
@end

static UICellAccessory *NSHTrailingView(UIView *view) {
    UICellAccessoryCustomView *accessory = [[UICellAccessoryCustomView alloc]
        initWithCustomView:view placement:UICellAccessoryPlacementTrailing];
    // 固定视图尺寸不会自动保留布局宽度，尤其是没有 intrinsicContentSize 的色块和文本框。
    accessory.maintainsFixedSize = YES;
    accessory.reservedLayoutWidth = CGRectGetWidth(view.bounds);
    return accessory;
}

@interface NSHListController : UIViewController <UICollectionViewDelegate, UITextViewDelegate, UITextFieldDelegate, UIGestureRecognizerDelegate>
@property(nonatomic,strong) UICollectionView *collectionView;
@property(nonatomic,strong) NSHashTable<UIButton *> *selectTriggers;
@property(nonatomic,weak) UIView *focusedInput;
@property(nonatomic,assign) CGFloat keyboardOverlap;
@property(nonatomic,assign) CGRect keyboardFrame;
@property(nonatomic,assign) BOOL plain;
@property(nonatomic,strong) NSHListData *source;
@property(nonatomic,strong) UIImpactFeedbackGenerator *switchFeedback;
@property(nonatomic,copy) NSString *opened;
@property(nonatomic,copy) NSString *tapped;
@property(nonatomic,assign) NSUInteger tapGeneration;
@property(nonatomic,copy) NSString *colorAnchor;
@property(nonatomic,weak) UINavigationController *wheelPanel;
@property(nonatomic,copy) NSString *wheelKey;
@property(nonatomic,assign) NSHListEmit emit;
@property(nonatomic,assign) void *context;
@property(nonatomic,assign) BOOL returning;
@property(nonatomic,assign) BOOL notifyActivation;
@end
@implementation NSHListController
- (void)send:(NSString *)key kind:(NSString *)kind value:(id)value {
    if (!self.emit || !key) return;
    if ([kind isEqual:@"activate"] && !self.notifyActivation) return;
    if ([kind isEqual:@"headerMenu"]) {
        NSDictionary *menu = self.source.groups[key][@"headerMenu"];
        if (![menu isKindOfClass:NSDictionary.class] || [menu[@"disabled"] boolValue] ||
            ![menu[@"items"] containsObject:value]) return;
    } else if (!self.source.rows[key] || [self.source.rows[key][@"disabled"] boolValue]) return;
    NSData *data = [NSJSONSerialization dataWithJSONObject:@[key,kind,value] options:0 error:nil];
    if (data) self.emit(self.context,data.bytes,data.length);
}
- (BOOL)textFieldShouldReturn:(UITextField *)field {
    [field resignFirstResponder];
    return YES;
}
- (void)textFieldDidBeginEditing:(UITextField *)field { [self focusInput:field]; }
- (void)textViewDidBeginEditing:(UITextView *)view { [self focusInput:view]; }
- (void)textFieldDidEndEditing:(UITextField *)field { if (self.focusedInput == field) [self focusInput:nil]; }
- (void)textViewDidEndEditing:(UITextView *)view { if (self.focusedInput == view) [self focusInput:nil]; }
- (void)focusInput:(UIView *)input {
    self.focusedInput = input;
    [self updateKeyboardAvoidance:YES];
}
- (void)keyboardFrameChanged:(NSNotification *)notification {
    UIWindow *window = self.collectionView.window;
    if (!window || ([notification.object isKindOfClass:UIScreen.class] && notification.object != window.screen)) return;
    NSDictionary *info = notification.userInfo;
    self.keyboardFrame = [notification.name isEqual:UIKeyboardWillHideNotification] ? CGRectZero :
        [info[UIKeyboardFrameEndUserInfoKey] CGRectValue];
    NSTimeInterval duration = [info[UIKeyboardAnimationDurationUserInfoKey] doubleValue];
    UIViewAnimationOptions options = [info[UIKeyboardAnimationCurveUserInfoKey] unsignedIntegerValue] << 16;
    [UIView animateWithDuration:duration delay:0 options:options | UIViewAnimationOptionBeginFromCurrentState animations:^{
        [self updateKeyboardAvoidance:NO];
    } completion:nil];
}
- (void)handleTap:(UITapGestureRecognizer *)tap {
    [self.collectionView endEditing:YES];
    NSIndexPath *path = [self.collectionView indexPathForItemAtPoint:[tap locationInView:self.collectionView]];
    if (!path || self.collectionView.isEditing || self.presentedViewController) return;
    UIView *control = [(NSHListCell *)[self.collectionView cellForItemAtIndexPath:path] accessoryView];
    if (![control isKindOfClass:NSHListMenuButton.class]) return;
    NSHListMenuButton *button = (NSHListMenuButton *)control;
    if (!button.hasRowMenu || !button.enabled) return;
    if (@available(iOS 17.4, *)) {
        [button performPrimaryAction];
    } else {
        // 旧系统没有主动展开 UIButton 菜单的公开接口，复用原菜单动作。
        if (button.onOpen) button.onOpen();
        UIAlertController *sheet = [UIAlertController alertControllerWithTitle:button.accessibilityLabel
            message:nil preferredStyle:UIAlertControllerStyleActionSheet];
        for (UIAction *action in button.menu.children) {
            NSString *title = action.state == UIMenuElementStateOn ? [@"✓ " stringByAppendingString:action.title] : action.title;
            [sheet addAction:[UIAlertAction actionWithTitle:title style:UIAlertActionStyleDefault handler:^(__unused UIAlertAction *item) {
                [button sendAction:action];
            }]];
        }
        [sheet addAction:[UIAlertAction actionWithTitle:@"取消" style:UIAlertActionStyleCancel handler:nil]];
        sheet.popoverPresentationController.sourceView = button;
        sheet.popoverPresentationController.sourceRect = button.bounds;
        [self presentViewController:sheet animated:YES completion:nil];
    }
}
- (BOOL)gestureRecognizer:(UIGestureRecognizer *)gesture shouldReceiveTouch:(UITouch *)touch {
    // 让输入框自己处理光标、文本选择与焦点切换，其他控件保留原来的触摸行为。
    for (UIView *v = touch.view; v && v != self.collectionView; v = v.superview) {
        if ([v isKindOfClass:UITextView.class] || [v isKindOfClass:UIControl.class]) return NO;
    }
    NSIndexPath *path = [self.collectionView indexPathForItemAtPoint:[touch locationInView:self.collectionView]];
    return !path || !NSHListCanHighlight(self.source.rows[[self.source itemIdentifierForIndexPath:path]]);
}
- (void)textViewDidChange:(UITextView *)view {
    if (!view.markedTextRange) [self send:view.accessibilityIdentifier kind:@"input" value:view.text];
}
- (UIMenu *)menu:(NSArray *)items key:(NSString *)key kind:(NSString *)kind {
    NSMutableArray *actions = [NSMutableArray array];
    __weak typeof(self) weak = self;
    NSString *selected = nil;
    if ([kind isEqual:@"choose"]) selected = self.source.rows[key][@"value"];
    if ([kind isEqual:@"headerMenu"]) selected = self.source.groups[key][@"headerMenu"][@"selected"];
    for (NSString *title in items) {
        UIImage *dot = [kind isEqual:@"choose"] ? NSHSelectSwatch(self.source.rows[key][@"swatches"][title]) : nil;
        UIAction *action = [UIAction actionWithTitle:title image:dot identifier:nil handler:^(__unused UIAction *a){
            [weak send:key kind:kind value:title];
        }];
        if ([title isEqual:selected]) action.state = UIMenuElementStateOn;
        [actions addObject:action];
    }
    return [UIMenu menuWithChildren:actions];
}
- (UICollectionReusableView *)supplementary:(NSString *)kind path:(NSIndexPath *)path {
    UICollectionViewListCell *view = [self.collectionView dequeueReusableSupplementaryViewOfKind:kind
        withReuseIdentifier:@"section" forIndexPath:path];
    NSDictionary *group = [self.source groupAtIndex:path.section];
    BOOL header = [kind isEqual:UICollectionElementKindSectionHeader];
    if (self.plain && header) view.backgroundColor = UIColor.systemBackgroundColor;
    UIListContentConfiguration *content = [view defaultContentConfiguration];
    content.text = group[header ? @"title" : @"footer"];
    content.textProperties.numberOfLines = 0;
    view.contentConfiguration = content;
    view.accessories = @[];
    NSDictionary *menu = group[@"headerMenu"];
    if (!header || ![menu isKindOfClass:NSDictionary.class]) return view;

    UIButtonConfiguration *config = [UIButtonConfiguration plainButtonConfiguration];
    config.baseForegroundColor = self.collectionView.tintColor;
    config.attributedTitle = [[NSAttributedString alloc] initWithString:menu[@"title"] attributes:@{
        NSFontAttributeName: [UIFont preferredFontForTextStyle:UIFontTextStyleSubheadline]
    }];
    if ([menu[@"arrow"] boolValue]) config.image = [UIImage systemImageNamed:@"chevron.up.chevron.down" withConfiguration:
        [UIImageSymbolConfiguration configurationWithTextStyle:UIFontTextStyleCaption2]];
    config.imagePadding = 4;
    config.imagePlacement = NSDirectionalRectEdgeTrailing;
    config.contentInsets = NSDirectionalEdgeInsetsZero;
    config.titleLineBreakMode = NSLineBreakByTruncatingTail;
    NSHListMenuButton *button = [NSHListMenuButton buttonWithType:UIButtonTypeCustom];
    button.configuration = config;
    [self.selectTriggers addObject:button];
    button.showsMenuAsPrimaryAction = YES;
    button.enabled = ![menu[@"disabled"] boolValue];
    button.accessibilityValue = menu[@"selected"];
    button.menu = [self menu:menu[@"items"] key:group[@"id"] kind:@"headerMenu"];
    CGFloat maxW = self.collectionView.bounds.size.width * 0.5;
    CGSize fit = [button sizeThatFits:CGSizeMake(maxW, 44)];
    button.bounds = CGRectMake(0, 0, MIN(fit.width, maxW), 44);
    view.accessories = @[NSHTrailingView(button)];
    return view;
}
- (UIContextMenuConfiguration *)collectionView:(UICollectionView *)list contextMenuConfigurationForItemAtIndexPath:(NSIndexPath *)path point:(CGPoint)point {
    NSString *key = [self.source itemIdentifierForIndexPath:path];
    NSDictionary *row = self.source.rows[key];
    if (![row[@"menu"] count] || [row[@"disabled"] boolValue] || [row[@"kind"] isEqual:@"select"]) return nil;
    UIView *control = [(NSHListCell *)[list cellForItemAtIndexPath:path] accessoryView];
    if (([control isKindOfClass:UITextField.class] || [control isKindOfClass:UITextView.class] ||
         [control isKindOfClass:UIButton.class]) &&
        CGRectContainsPoint(control.bounds, [list convertPoint:point toView:control])) return nil;
    __weak typeof(self) weak = self;
    return [UIContextMenuConfiguration configurationWithIdentifier:key previewProvider:nil actionProvider:^UIMenu *(__unused NSArray *suggestions) {
        return [weak menu:row[@"menu"] key:key kind:@"menu"];
    }];
}
- (NSHListCell *)cell:(NSString *)key path:(NSIndexPath *)path {
    NSHListCell *cell = [self.collectionView dequeueReusableCellWithReuseIdentifier:@"row" forIndexPath:path];
    NSDictionary *r = self.source.rows[key];
    NSString *kind = r[@"kind"];
    BOOL disabled = [r[@"disabled"] boolValue], checked = [r[@"checked"] boolValue];
    cell.contentView.alpha = 1;
    cell.accessibilityIdentifier = key;
    cell.accessibilityTraits = UIAccessibilityTraitNone;
    cell.userInteractionEnabled = !disabled;
    cell.accessoryView = nil;
    NSMutableArray *accessories = [NSMutableArray array];
    UIListContentConfiguration *content = [UIListContentConfiguration subtitleCellConfiguration];
    content.text = r[@"title"];
    content.secondaryText = r[@"subtitle"];
    content.textProperties.numberOfLines = 0;
    content.secondaryTextProperties.numberOfLines = 0;
    content.secondaryTextProperties.color = UIColor.secondaryLabelColor;
    content.secondaryTextProperties.font = [UIFont preferredFontForTextStyle:UIFontTextStyleFootnote];
    content.textToSecondaryTextVerticalPadding = 3.0;
    if (@available(iOS 26.0, *)) {
        // iOS 26+ 系统默认行高与边距已放宽，直接沿用系统规格。
    } else {
        NSDirectionalEdgeInsets margins = content.directionalLayoutMargins;
        margins.top = MAX(margins.top, 11.0);
        margins.bottom = MAX(margins.bottom, 11.0);
        content.directionalLayoutMargins = margins;
    }
    if ([r[@"glyph"] isKindOfClass:NSArray.class]) {
        NSArray *glyph = r[@"glyph"];
        uint32_t rgb = [glyph[1] unsignedIntValue];
        UIColor *color = [UIColor colorWithRed:(rgb>>16)/255. green:((rgb>>8)&255)/255. blue:(rgb&255)/255. alpha:1];
        NSDictionary *attrs = @{NSFontAttributeName:[UIFont systemFontOfSize:25], NSForegroundColorAttributeName:color};
        CGSize size = [glyph[0] sizeWithAttributes:attrs];
        UIGraphicsImageRenderer *renderer = [[UIGraphicsImageRenderer alloc] initWithSize:CGSizeMake(30,30)];
        content.image = [[renderer imageWithActions:^(__unused UIGraphicsImageRendererContext *context) {
            [glyph[0] drawAtPoint:CGPointMake((30-size.width)/2, (30-size.height)/2) withAttributes:attrs];
        }] imageWithRenderingMode:UIImageRenderingModeAlwaysOriginal];
    } else if ([r[@"symbol"] length]) content.image = [UIImage systemImageNamed:r[@"symbol"]];
    __weak typeof(self) weak = self;
    if ([kind isEqual:@"open"]) {
        [accessories addObject:[UICellAccessoryDisclosureIndicator new]];
    } else if ([kind isEqual:@"select"] && !disabled && [r[@"selectable"] boolValue]) {
        [accessories addObject:[UICellAccessoryMultiselect new]];
    } else if ([kind isEqual:@"switch"]) {
        UISwitch *toggle = [UISwitch new];
        toggle.on = checked;
        toggle.enabled = !disabled;
        toggle.accessibilityLabel = r[@"title"];
        toggle.onTintColor = self.collectionView.tintColor;
        [toggle addAction:[UIAction actionWithHandler:^(UIAction *a) {
            [weak send:key kind:@"switch" value:@([(UISwitch *)a.sender isOn])];
        }] forControlEvents:UIControlEventValueChanged];
        cell.accessoryView = toggle;
    } else if ([kind isEqual:@"choose"] || [kind isEqual:@"dropdown"] || [kind isEqual:@"wheel"]) {
        UIButtonConfiguration *config = [UIButtonConfiguration plainButtonConfiguration];
        config.attributedTitle = NSHSelectTitle(r[@"value"], r[@"swatches"][r[@"value"]]);
        config.baseForegroundColor = self.collectionView.tintColor;
        config.contentInsets = NSDirectionalEdgeInsetsMake(0, 8, 0, 0);
        UIImageSymbolConfiguration *sym = [UIImageSymbolConfiguration configurationWithPointSize:12 weight:UIImageSymbolWeightMedium scale:UIImageSymbolScaleSmall];
        config.image = [UIImage systemImageNamed:@"chevron.up.chevron.down" withConfiguration:sym];
        config.imagePlacement = NSDirectionalRectEdgeTrailing;
        config.imagePadding = 5;
        config.titleLineBreakMode = NSLineBreakByTruncatingTail;
        UIButton *button;
        if ([kind isEqual:@"wheel"]) {
            button = [UIButton buttonWithConfiguration:config primaryAction:nil];
            [button addAction:[UIAction actionWithHandler:^(__unused UIAction *a) {
                [weak showWheel:key];
            }] forControlEvents:UIControlEventTouchUpInside];
            [button addGestureRecognizer:[[UILongPressGestureRecognizer alloc] initWithTarget:self action:@selector(holdWheel:)]];
            button.accessibilityIdentifier = key;
        } else {
            NSHListMenuButton *trigger = [NSHListMenuButton buttonWithType:UIButtonTypeCustom];
            trigger.configuration = config;
            trigger.row = cell;
            trigger.onOpen = ^{ [weak send:key kind:@"activate" value:@YES]; };
            trigger.hasRowMenu = [r[@"menu"] count] > 0;
            trigger.menu = [self menu:r[@"options"] key:key kind:kind];
            trigger.showsMenuAsPrimaryAction = YES;
            button = trigger;
        }
        [self.selectTriggers addObject:button];
        button.enabled = !disabled && [r[@"options"] count] > 0;
        button.accessibilityLabel = r[@"title"];
        button.accessibilityValue = r[@"value"];
        CGFloat maxW = self.collectionView.bounds.size.width > 0 ? self.collectionView.bounds.size.width * 0.5 : 180;
        CGSize fit = [button sizeThatFits:CGSizeMake(maxW, 44)];
        button.bounds = CGRectMake(0, 0, MIN(fit.width, maxW), 44);
        cell.accessoryView = button;
    } else if ([kind isEqual:@"color"]) {
        NSHListColorAccessory *color = [NSHListColorAccessory new];
        [color update:r];
        cell.accessoryView = color;
    } else if ([kind isEqual:@"input"] || [kind isEqual:@"area"]) {
        CGFloat listWidth = self.collectionView.bounds.size.width > 0 ? self.collectionView.bounds.size.width : 360.0;
        CGFloat inputWidth = MAX(120.0, MIN(220.0, listWidth * 0.45));
        CGRect frame = CGRectMake(0, 0, inputWidth, 38);
        if ([kind isEqual:@"input"]) {
            UITextField *field = [[UITextField alloc] initWithFrame:frame];
            field.delegate = self;
            field.accessibilityIdentifier = key;
            field.returnKeyType = UIReturnKeyDone;
            field.text = r[@"value"];
            field.clearButtonMode = UITextFieldViewModeWhileEditing;
            field.accessibilityLabel = r[@"title"];
            [field addAction:[UIAction actionWithHandler:^(UIAction *a){
                UITextField *sender = a.sender;
                if (!sender.markedTextRange) [weak send:key kind:@"input" value:sender.text ?: @""];
            }] forControlEvents:UIControlEventEditingChanged];
            cell.accessoryView = field;
        } else {
            frame.size.height = 94;
            UITextView *area = [[UITextView alloc] initWithFrame:frame];
            area.backgroundColor = UIColor.clearColor;
            area.font = [UIFont preferredFontForTextStyle:UIFontTextStyleBody];
            area.adjustsFontForContentSizeCategory = YES;
            area.accessibilityIdentifier = key;
            area.accessibilityLabel = r[@"title"];
            area.text = r[@"value"];
            area.delegate = self;
            cell.accessoryView = area;
        }
    } else if ([kind isEqual:@"press"] && [r[@"trailing"] isKindOfClass:NSArray.class]) {
        NSArray *trailing = r[@"trailing"];
        NSHListMenuButton *more = [NSHListMenuButton buttonWithType:UIButtonTypeSystem];
        more.onOpen = ^{ [weak send:key kind:@"activate" value:@YES]; };
        [more setTitle:trailing[0] forState:UIControlStateNormal];
        more.titleLabel.font = [UIFont systemFontOfSize:22];
        more.tintColor = UIColor.secondaryLabelColor;
        more.accessibilityLabel = @"更多操作";
        more.bounds = CGRectMake(0,0,44,44);
        more.enabled = !disabled && [trailing[1] count] > 0;
        more.menu = [self menu:trailing[1] key:key kind:@"dropdown"];
        more.showsMenuAsPrimaryAction = YES;
        cell.accessoryView = more;
    } else if (checked && [kind isEqual:@"press"]) {
        [accessories addObject:[UICellAccessoryCheckmark new]];
    }
    if ([r[@"value"] length] && !cell.accessoryView) {
        UILabel *label = [UILabel new];
        label.text = r[@"value"];
        label.textColor = UIColor.secondaryLabelColor;
        [label sizeToFit];
        cell.accessoryView = label;
    }
    if (cell.accessoryView) [accessories addObject:NSHTrailingView(cell.accessoryView)];
    cell.accessories = accessories;
    if (disabled) content.textProperties.color = content.secondaryTextProperties.color = UIColor.tertiaryLabelColor;
    cell.contentConfiguration = content;
    return cell;
}
- (void)loadView {
    __weak typeof(self) weak = self;
    UICollectionViewCompositionalLayout *layout = [[UICollectionViewCompositionalLayout alloc]
        initWithSectionProvider:^NSCollectionLayoutSection *(NSInteger index, id<NSCollectionLayoutEnvironment> environment) {
            NSDictionary *group = [weak.source groupAtIndex:index];
            UICollectionLayoutListConfiguration *config = [[UICollectionLayoutListConfiguration alloc]
                initWithAppearance:weak.plain ? UICollectionLayoutListAppearancePlain : UICollectionLayoutListAppearanceInsetGrouped];
            if ([group[@"title"] length] || [group[@"headerMenu"] isKindOfClass:NSDictionary.class])
                config.headerMode = UICollectionLayoutListHeaderModeSupplementary;
            if ([group[@"footer"] length]) config.footerMode = UICollectionLayoutListFooterModeSupplementary;
            NSCollectionLayoutSection *section = [NSCollectionLayoutSection sectionWithListConfiguration:config layoutEnvironment:environment];
            // 通栏保留标题吸顶，但不让下一组的说明悬在当前组的内容上。
            if (weak.plain && config.footerMode == UICollectionLayoutListFooterModeSupplementary) {
                NSArray *items = section.boundarySupplementaryItems;
                for (NSCollectionLayoutBoundarySupplementaryItem *item in items) {
                    if ([item.elementKind isEqual:UICollectionElementKindSectionFooter]) item.pinToVisibleBounds = NO;
                }
                section.boundarySupplementaryItems = items;
            }
            return section;
        }];
    self.collectionView = [[UICollectionView alloc] initWithFrame:CGRectZero collectionViewLayout:layout];
    self.view = self.collectionView;
}
- (void)viewDidLoad {
    [super viewDidLoad];
    self.selectTriggers = [NSHashTable weakObjectsHashTable];
    self.collectionView.delegate = self;
    self.collectionView.backgroundColor = self.plain ? UIColor.systemBackgroundColor : UIColor.systemGroupedBackgroundColor;
    self.collectionView.alwaysBounceVertical = YES;
    self.collectionView.allowsMultipleSelectionDuringEditing = YES;
    [self.collectionView registerClass:NSHListCell.class forCellWithReuseIdentifier:@"row"];
    for (NSString *kind in @[UICollectionElementKindSectionHeader, UICollectionElementKindSectionFooter]) {
        [self.collectionView registerClass:UICollectionViewListCell.class forSupplementaryViewOfKind:kind withReuseIdentifier:@"section"];
    }
    UITapGestureRecognizer *tap = [[UITapGestureRecognizer alloc] initWithTarget:self action:@selector(handleTap:)];
    tap.delegate = self;
    tap.cancelsTouchesInView = NO;
    [self.collectionView addGestureRecognizer:tap];
    self.collectionView.keyboardDismissMode = UIScrollViewKeyboardDismissModeInteractive;
    for (NSNotificationName name in @[UIKeyboardWillChangeFrameNotification, UIKeyboardWillHideNotification]) {
        [NSNotificationCenter.defaultCenter addObserver:self selector:@selector(keyboardFrameChanged:) name:name object:nil];
    }
    __weak typeof(self) weak = self;
    self.source = [[NSHListData alloc] initWithCollectionView:self.collectionView
        cellProvider:^UICollectionViewCell *(__unused UICollectionView *list, NSIndexPath *path, NSString *key) {
            return [weak cell:key path:path];
        }];
    self.source.supplementaryViewProvider = ^UICollectionReusableView *(__unused UICollectionView *list, NSString *kind, NSIndexPath *path) {
        return [weak supplementary:kind path:path];
    };
}
- (void)restore {
    if (self.returning) return;
    if (self.collectionView.isEditing) {
        // 仅校正受控状态的差异，避免反复设置选中打断系统连续拖选。
        NSSet *selected = [NSSet setWithArray:self.collectionView.indexPathsForSelectedItems ?: @[]];
        for (NSIndexPath *path in selected) {
            NSDictionary *row = self.source.rows[[self.source itemIdentifierForIndexPath:path]];
            if (![row[@"checked"] boolValue] || [row[@"disabled"] boolValue] || ![row[@"selectable"] boolValue])
                [self.collectionView deselectItemAtIndexPath:path animated:NO];
        }
        for (NSString *key in self.source.rows) {
            NSDictionary *row = self.source.rows[key];
            if (![row[@"checked"] boolValue] || [row[@"disabled"] boolValue] || ![row[@"selectable"] boolValue]) continue;
            NSIndexPath *path = [self.source indexPathForItemIdentifier:key];
            if (path && ![selected containsObject:path])
                [self.collectionView selectItemAtIndexPath:path animated:NO scrollPosition:UICollectionViewScrollPositionNone];
        }
        return;
    }
    NSIndexPath *target = self.opened ? [self.source indexPathForItemIdentifier:self.opened] : nil;
    NSArray *selected = self.collectionView.indexPathsForSelectedItems;
    for (NSIndexPath *path in selected) {
        if (!target && [self.tapped isEqual:[self.source itemIdentifierForIndexPath:path]]) continue;
        if (![path isEqual:target]) [self.collectionView deselectItemAtIndexPath:path animated:YES];
    }
    if (target && ![selected containsObject:target])
        [self.collectionView selectItemAtIndexPath:target animated:NO scrollPosition:UICollectionViewScrollPositionNone];
}
- (void)syncScrollInsets {
    UICollectionView *list = self.collectionView;
    // NSH 刷新小标题导航栏时会把首个滚动视图改为 Never。原生列表应继续由
    // UIKit 管理安全区，否则手动补入的顶部 inset 会让短列表在上推时不断增高。
    if (list.contentInsetAdjustmentBehavior == UIScrollViewContentInsetAdjustmentNever) {
        BOOL restoreTop = !list.isDragging && !list.isDecelerating && list.contentOffset.y <= -list.adjustedContentInset.top + 0.5;
        list.contentInsetAdjustmentBehavior = UIScrollViewContentInsetAdjustmentAutomatic;
        if (restoreTop) list.contentOffset = CGPointMake(list.contentOffset.x, -list.adjustedContentInset.top);
    }
    UIEdgeInsets target = UIEdgeInsetsZero;
    UIEdgeInsets current = list.contentInset;
    // 自动调整时 UIKit 已经预留了底部安全区，只补足键盘遮住的部分。
    CGFloat automatic = list.adjustedContentInset.bottom - current.bottom;
    target.bottom = MAX(target.bottom, self.keyboardOverlap - automatic);
    if (fabs(current.top - target.top) < 0.5 && fabs(current.bottom - target.bottom) < 0.5) {
        return;
    }
    BOOL atTop = list.contentOffset.y <= -list.adjustedContentInset.top + 0.5;
    list.contentInset = target;
    list.verticalScrollIndicatorInsets = target;
    if (atTop) {
        CGPoint offset = list.contentOffset;
        offset.y = -list.adjustedContentInset.top;
        list.contentOffset = offset;
    }
}
- (void)updateKeyboardAvoidance:(BOOL)focusChanged {
    UIView *input = self.focusedInput;
    UICollectionView *list = self.collectionView;
    UIWindow *window = list.window;
    CGFloat overlap = 0;
    if (window && input.isFirstResponder && [input isDescendantOfView:list] && !CGRectIsEmpty(self.keyboardFrame)) {
        // 键盘通知使用屏幕坐标，按列表在所属窗口中的实际遮挡计算，排除底栏。
        CGRect keyboard = [list convertRect:self.keyboardFrame fromCoordinateSpace:window.screen.coordinateSpace];
        overlap = CGRectGetHeight(CGRectIntersection(list.bounds, keyboard));
    }
    if (!focusChanged && fabs(overlap - self.keyboardOverlap) < 0.5) return;
    BOOL reveal = overlap > 0 && (focusChanged || overlap > self.keyboardOverlap);
    self.keyboardOverlap = overlap;
    [self syncScrollInsets];
    // 只在获焦或键盘升高时滚动，避免拖动收起键盘时把列表拉回原位。
    if (!reveal || list.isDragging) return;
    UIView *row = input;
    while (row && ![row isKindOfClass:NSHListCell.class]) row = row.superview;
    if (!row) return;
    CGRect rect = [row convertRect:row.bounds toView:list];
    [list scrollRectToVisible:CGRectInset(rect, 0, -8) animated:NO];
}
- (void)viewSafeAreaInsetsDidChange {
    [super viewSafeAreaInsetsDidChange];
    [self syncScrollInsets];
}
- (void)viewDidLayoutSubviews {
    [super viewDidLayoutSubviews];
    [self syncScrollInsets];
}
- (void)viewWillAppear:(BOOL)animated {
    [super viewWillAppear:animated];
    [self syncScrollInsets];
    if (!self.opened) return;
    self.returning = YES;
    __weak typeof(self) weak = self;
    void (^clear)(id<UIViewControllerTransitionCoordinatorContext>) = ^(__unused id<UIViewControllerTransitionCoordinatorContext> ctx){
        NSIndexPath *path = weak.collectionView.indexPathsForSelectedItems.firstObject;
        if (path) [weak.collectionView deselectItemAtIndexPath:path animated:animated];
    };
    void (^finish)(id<UIViewControllerTransitionCoordinatorContext>) = ^(id<UIViewControllerTransitionCoordinatorContext> ctx){
        weak.returning = NO;
        if (!ctx.isCancelled) weak.opened = nil;
        [weak restore];
    };
    if (![self.transitionCoordinator animateAlongsideTransition:clear completion:finish]) {
        clear(nil);
        finish(nil);
    }
}
- (void)scrollViewWillBeginDragging:(UIScrollView *)scrollView {
    if (self.colorAnchor) {
        [self send:self.colorAnchor kind:@"dismissColor" value:NSNull.null];
        self.colorAnchor = nil;
    }
}
- (BOOL)collectionView:(UICollectionView *)list shouldHighlightItemAtIndexPath:(NSIndexPath *)path {
    return NSHListCanHighlight(self.source.rows[[self.source itemIdentifierForIndexPath:path]]);
}
- (BOOL)collectionView:(UICollectionView *)list shouldSelectItemAtIndexPath:(NSIndexPath *)path {
    return [self collectionView:list shouldHighlightItemAtIndexPath:path];
}
- (BOOL)collectionView:(UICollectionView *)list shouldBeginMultipleSelectionInteractionAtIndexPath:(NSIndexPath *)path {
    return list.isEditing && [self collectionView:list shouldHighlightItemAtIndexPath:path];
}
- (void)collectionView:(UICollectionView *)list didDeselectItemAtIndexPath:(NSIndexPath *)path {
    if (list.isEditing) [self send:[self.source itemIdentifierForIndexPath:path] kind:@"select" value:@NO];
}
- (void)holdWheel:(UILongPressGestureRecognizer *)hold {
    if (hold.state == UIGestureRecognizerStateBegan) [self showWheel:hold.view.accessibilityIdentifier];
}
- (void)showWheel:(NSString *)key {
    NSDictionary *r = self.source.rows[key];
    if (![r[@"kind"] isEqual:@"wheel"] || [r[@"disabled"] boolValue] || self.collectionView.isEditing) return;
    [self.collectionView endEditing:YES];
    if (self.presentedViewController || self.wheelPanel) return;
    [self send:key kind:@"activate" value:@YES];
    NSMutableArray *items = [NSMutableArray array];
    for (NSString *label in r[@"options"])
        [items addObject:@{@"id":label, @"label":label, @"disabled":@NO, @"swatch":r[@"swatches"][label] ?: NSNull.null}];
    NSDictionary *state = @{@"mode":@"Wheel", @"items":items, @"value":r[@"value"],
                            @"prompt":[@"选择" stringByAppendingString:r[@"title"]]};
    __weak typeof(self) weak = self;
    self.wheelKey = key;
    self.wheelPanel = NSHShowSelectPanel(self, state, self.collectionView.tintColor, ^(NSString *value) {
        if ([weak.source.rows[key][@"kind"] isEqual:@"wheel"]) [weak send:key kind:@"choose" value:value];
    });
}
- (void)collectionView:(UICollectionView *)list didSelectItemAtIndexPath:(NSIndexPath *)path {
    [list endEditing:YES];
    NSString *key = [self.source itemIdentifierForIndexPath:path];
    NSDictionary *r = self.source.rows[key];
    if (list.isEditing) {
        [self send:key kind:@"select" value:@YES];
        return;
    }
    if (![r[@"kind"] isEqual:@"open"]) {
        // 快速点按时同一轮取消选中会跳过高亮。只在确认点按后短暂保留系统选中态。
        self.tapped = key;
        NSUInteger generation = ++self.tapGeneration;
        __weak typeof(self) weak = self;
        dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 65 * NSEC_PER_MSEC), dispatch_get_main_queue(), ^{
            if (weak.tapGeneration != generation || !weak.tapped) return;
            weak.tapped = nil;
            [weak restore];
        });
    }
    if ([r[@"kind"] isEqual:@"color"]) {
        NSHListCell *cell = [list cellForItemAtIndexPath:path];
        UIView *anchor = cell.accessoryView ?: cell;
        CGRect rect = [anchor convertRect:anchor.bounds toView:list.superview];
        self.colorAnchor = key;
        [self send:key kind:@"color" value:@[@(rect.origin.x), @(rect.origin.y), @(rect.size.width), @(rect.size.height)]];
        return;
    }
    if ([r[@"kind"] isEqual:@"wheel"]) {
        [self showWheel:key];
        return;
    }
    // 直接拨动 UISwitch 自带反馈，只有点按整行才需要补一次。
    if ([r[@"kind"] isEqual:@"switch"] && [r[@"haptics"] boolValue]) {
        if (!self.switchFeedback)
            self.switchFeedback = [[UIImpactFeedbackGenerator alloc] initWithStyle:UIImpactFeedbackStyleLight];
        [self.switchFeedback impactOccurred];
    }
    BOOL nextChecked = ![r[@"checked"] boolValue];
    [self send:key kind:r[@"kind"] value:@(nextChecked)];
}
- (void)refreshPulled:(UIRefreshControl *)sender {
    if (!self.emit || sender != self.collectionView.refreshControl) return;
    static const uint8_t event[] = "\"refresh\"";
    self.emit(self.context, event, sizeof(event) - 1);
}
- (void)syncRefresh:(NSDictionary *)model {
    UIRefreshControl *control = self.collectionView.refreshControl;
    if (![model[@"refreshable"] boolValue]) {
        if (control) {
            [control endRefreshing];
            self.collectionView.refreshControl = nil;
        }
        return;
    }
    if (!control) {
        control = [UIRefreshControl new];
        [control addTarget:self action:@selector(refreshPulled:) forControlEvents:UIControlEventValueChanged];
        self.collectionView.refreshControl = control;
        // 退出编辑后重新挂载时，系统可能把指示器放到列表背景后面。
        [self.collectionView bringSubviewToFront:control];
    }
    control.tintColor = self.view.tintColor;
    BOOL refreshing = [model[@"refreshing"] boolValue];
    if (control.isRefreshing == refreshing) return;
    if (refreshing) [control beginRefreshing];
    else [control endRefreshing];
}
- (void)update:(NSDictionary *)model {
    self.notifyActivation = [model[@"notifyActivation"] boolValue];
    self.overrideUserInterfaceStyle = [model[@"dark"] boolValue] ? UIUserInterfaceStyleDark : UIUserInterfaceStyleLight;
    unsigned color = [model[@"color"] unsignedIntValue];
    UIColor *tint = [UIColor colorWithRed:(color>>24)/255. green:((color>>16)&255)/255. blue:((color>>8)&255)/255. alpha:(color&255)/255.];
    if (![self.view.tintColor isEqual:tint]) {
        self.view.tintColor = tint;
        // iOS 26 的 Sheet 会为 plain 按钮另选前景色。原位同步行和分组触发器，
        // 弱引用也覆盖预取的单元格，不必在菜单收起时重载列表。
        for (UIButton *button in self.selectTriggers) {
            UIButtonConfiguration *config = button.configuration;
            config.baseForegroundColor = tint;
            button.configuration = config;
        }
    }
    NSNumber *delay = model[@"delaysContentTouches"];
    if ([delay isKindOfClass:NSNumber.class]) self.collectionView.delaysContentTouches = delay.boolValue;
    [self syncRefresh:model];
    BOOL editing = [model[@"editing"] boolValue];
    if (editing != self.collectionView.isEditing) {
        [self.collectionView endEditing:YES];
        self.collectionView.editing = editing;
    }
    NSDiffableDataSourceSnapshot *snapshot = [NSDiffableDataSourceSnapshot new];
    NSMutableDictionary *rows = [NSMutableDictionary dictionary], *groups = [NSMutableDictionary dictionary];
    NSMutableArray *reload = [NSMutableArray array];
    NSMutableArray *choices = [NSMutableArray array];
    for (NSDictionary *group in model[@"sections"]) {
        NSString *section = group[@"id"];
        groups[section] = group;
        [snapshot appendSectionsWithIdentifiers:@[section]];
        NSDictionary *previous = self.source.groups[section];
        BOOL refreshHeader = previous && (![previous[@"headerMenu"] isEqual:group[@"headerMenu"]] ||
                                            ![previous[@"title"] isEqual:group[@"title"]] ||
                                            ![previous[@"footer"] isEqual:group[@"footer"]]);
        if (refreshHeader) [snapshot reloadSectionsWithIdentifiers:@[section]];
        for (NSDictionary *r in group[@"rows"]) {
            NSString *key = r[@"id"];
            rows[key] = r;
            [snapshot appendItemsWithIdentifiers:@[key] intoSectionWithIdentifier:section];
            NSIndexPath *path = [self.source indexPathForItemIdentifier:key];
            if (!path || refreshHeader) continue;
            NSHListCell *cell = [self.collectionView cellForItemAtIndexPath:path];
            UIView *control = cell.accessoryView;
            // 只变更受控值时保留原 cell，避免打断拖选、开关和取消高亮动画。
            NSDictionary *old = self.source.rows[key];
            BOOL colorRow = [r[@"kind"] isEqual:@"color"];
            BOOL inputRow = [r[@"kind"] isEqual:@"input"] || [r[@"kind"] isEqual:@"area"];
            BOOL checked = [r[@"checked"] boolValue];
            if (![r isEqual:old]) {
                NSMutableDictionary *updated = [old mutableCopy];
                updated[@"checked"] = r[@"checked"];
                // 触觉选项只影响下次点击，无需重载行。
                updated[@"haptics"] = r[@"haptics"];
                if (colorRow) updated[@"swatch"] = r[@"swatch"];
                BOOL choice = [r[@"kind"] isEqual:@"choose"];
                if (colorRow || inputRow || choice) updated[@"value"] = r[@"value"];
                if (![r isEqual:updated]) {
                    [reload addObject:key];
                    continue;
                }
                if (choice && control) [choices addObject:key];
                if (colorRow) [(NSHListColorAccessory *)control update:r];
                if ([r[@"kind"] isEqual:@"press"] && !control)
                    cell.accessories = checked ? @[[UICellAccessoryCheckmark new]] : @[];
            }
            // 菜单收起时 UIKit 需要原 cell 还原预览。未聚焦的输入框也只同步文本。
            // 宿主拒绝变更时同样要回写受控值，保留输入法组合文本和相同文本的光标。
            if ([control isKindOfClass:UITextField.class]) {
                UITextField *field = (UITextField *)control;
                if (!field.markedTextRange && ![field.text isEqual:r[@"value"]]) field.text = r[@"value"];
            } else if ([control isKindOfClass:UITextView.class]) {
                UITextView *area = (UITextView *)control;
                if (!area.markedTextRange && ![area.text isEqual:r[@"value"]]) area.text = r[@"value"];
            } else if ([control isKindOfClass:UISwitch.class]) {
                UISwitch *toggle = (UISwitch *)control;
                // iOS 26 即使写入相同颜色也会中断滑块正在播放的玻璃动画。
                if (![toggle.onTintColor isEqual:tint]) toggle.onTintColor = tint;
                if (toggle.isOn != checked) [toggle setOn:checked animated:YES];
            }
        }
    }
    if (self.wheelPanel && ![rows[self.wheelKey] isEqual:self.source.rows[self.wheelKey]])
        [self.wheelPanel dismissViewControllerAnimated:YES completion:nil];
    self.source.groups = groups;
    self.source.rows = rows;
    // UIKit 收起菜单时仍持有原触发器。只改变选值时保留按钮、单元格和滚动手势。
    for (NSString *key in choices) {
        NSIndexPath *path = [self.source indexPathForItemIdentifier:key];
        NSHListCell *cell = [self.collectionView cellForItemAtIndexPath:path];
        if (![cell.accessoryView isKindOfClass:NSHListMenuButton.class]) continue;
        NSHListMenuButton *button = (NSHListMenuButton *)cell.accessoryView;
        NSDictionary *row = rows[key];
        UIButtonConfiguration *config = button.configuration;
        config.attributedTitle = NSHSelectTitle(row[@"value"], row[@"swatches"][row[@"value"]]);
        button.configuration = config;
        button.accessibilityValue = row[@"value"];
        button.menu = [self menu:row[@"options"] key:key kind:@"choose"];
        CGFloat maxW = self.collectionView.bounds.size.width * 0.5;
        CGFloat width = MIN([button sizeThatFits:CGSizeMake(maxW, 44)].width, maxW);
        if (width > 0 && fabs(width - button.bounds.size.width) > 0.5) {
            button.bounds = CGRectMake(0, 0, width, 44);
            cell.accessories = @[NSHTrailingView(button)];
        }
    }
    NSString *opened = model[@"opened"];
    self.opened = [opened isKindOfClass:NSString.class] && [rows[opened][@"kind"] isEqual:@"open"] && ![rows[opened][@"disabled"] boolValue] ? opened : nil;
    [snapshot reloadItemsWithIdentifiers:reload];
    NSDiffableDataSourceSnapshot *previous = self.source.snapshot;
    BOOL structural = ![snapshot.sectionIdentifiers isEqual:previous.sectionIdentifiers];
    if (!structural) {
        for (NSString *key in snapshot.sectionIdentifiers) {
            if (![[snapshot itemIdentifiersInSectionWithIdentifier:key] isEqual:[previous itemIdentifiersInSectionWithIdentifier:key]]) {
                structural = YES;
                break;
            }
        }
    }
    if (structural || reload.count || snapshot.reloadedSectionIdentifiers.count)
        [self.source applySnapshot:snapshot animatingDifferences:NO];
    if (editing || self.opened || (self.tapped && !NSHListCanHighlight(rows[self.tapped]))) self.tapped = nil;
    [self restore];
}
@end

// 只从本组件的响应链找所属页面，不接管宿主导航代理。
@interface NSHListHost : UIView
@property(nonatomic,strong) NSHListController *controller;
@property(nonatomic,assign) BOOL plain;
@end
@implementation NSHListHost
- (UIViewController *)navigationContentController {
    UIViewController *vc = self.controller.parentViewController;
    while (vc && vc.parentViewController
           && ![vc.parentViewController isKindOfClass:UINavigationController.class]
           && ![vc.parentViewController isKindOfClass:UITabBarController.class]) {
        vc = vc.parentViewController;
    }
    return (vc && vc.navigationController) ? vc : nil;
}
- (void)syncNavigationContentScrollView {
    if (@available(iOS 15.0, *)) {
        UIViewController *page = [self navigationContentController];
        if (!page || !page.isViewLoaded) return;
        CGRect frameInPage = [self convertRect:self.bounds toView:page.view];
        BOOL atTop = CGRectGetHeight(frameInPage) > 0 && CGRectGetMinY(frameInPage) <= 0.5;
        UICollectionView *list = self.controller.collectionView;
        if (atTop) {
            if ([page contentScrollViewForEdge:NSDirectionalRectEdgeTop] != list) {
                [page setContentScrollView:list forEdge:NSDirectionalRectEdgeTop];
                if (!page.transitionCoordinator) {
                    [page.navigationController.navigationBar setNeedsLayout];
                }
            }
        } else if ([page contentScrollViewForEdge:NSDirectionalRectEdgeTop] == list) {
            [page setContentScrollView:nil forEdge:NSDirectionalRectEdgeTop];
        }
    }
}
- (void)unlink {
    [self.controller.wheelPanel dismissViewControllerAnimated:NO completion:nil];
    if (@available(iOS 15.0, *)) {
        UIViewController *page = [self navigationContentController];
        if (page && [page contentScrollViewForEdge:NSDirectionalRectEdgeTop] == self.controller.collectionView) {
            [page setContentScrollView:nil forEdge:NSDirectionalRectEdgeTop];
        }
    }
    if (self.controller.parentViewController) {
        [self.controller willMoveToParentViewController:nil];
        [self.controller.view removeFromSuperview];
        [self.controller removeFromParentViewController];
    }
}
- (void)attach {
    if (!self.window || !self.controller.emit) return;
    UIResponder *owner = self.nextResponder;
    while (owner && ![owner isKindOfClass:UIViewController.class]) owner = owner.nextResponder;
    if (!owner) return;
    if (owner != self.controller.parentViewController) {
        [self unlink];
        UIViewController *page = (UIViewController *)owner;
        [page addChildViewController:self.controller];
        self.controller.view.frame = self.bounds;
        self.controller.view.autoresizingMask = UIViewAutoresizingFlexibleWidth | UIViewAutoresizingFlexibleHeight;
        [self addSubview:self.controller.view];
        [self.controller didMoveToParentViewController:page];
    }
    [self syncNavigationContentScrollView];
}
- (void)didMoveToWindow {
    [super didMoveToWindow];
    [self attach];
}
- (void)layoutSubviews {
    [super layoutSubviews];
    [self attach];
    if (!CGRectEqualToRect(self.controller.view.frame, self.bounds)) self.controller.view.frame = self.bounds;
    [self.controller updateKeyboardAvoidance:NO];
    [self syncNavigationContentScrollView];
}
@end

void *nsh_table_create(void *ctx, NSHListEmit emit) {
    NSHListHost *host = [NSHListHost new];
    host.controller = [NSHListController new];
    host.controller.context = ctx;
    host.controller.emit = emit;
    return (__bridge_retained void *)host;
}
void nsh_table_update(NSHListHost *host,const uint8_t *bytes,size_t length) {
    NSDictionary *model = [NSJSONSerialization JSONObjectWithData:[NSData dataWithBytes:bytes length:length] options:0 error:nil];
    BOOL plain = [model[@"plain"] boolValue];
    if (plain != host.plain) {
        [host unlink];
        NSHListController *old = host.controller;
        host.controller = [NSHListController new];
        host.controller.plain = plain;
        host.controller.context = old.context;
        host.controller.emit = old.emit;
        old.emit = NULL;
        host.plain = plain;
    }
    [host attach];
    [host.controller update:model];
}
void nsh_table_detach(NSHListHost *host) {
    host.controller.emit = NULL;
    host.controller.context = NULL;
    [host unlink];
}
