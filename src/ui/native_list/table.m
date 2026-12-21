#import "../native_select/Select.h"

typedef void (*NSHListEmit)(void *, const uint8_t *, size_t);
static BOOL NSHListCanHighlight(NSDictionary *row) {
    return row && ![row[@"disabled"] boolValue] && ![@[@"choose",@"dropdown",@"input",@"area"] containsObject:row[@"kind"]];
}

// 未设置行菜单时，标题和空白处的触摸也直接交给尾部按钮。
@interface NSHListMenuButton : UIButton
@property(nonatomic,weak) UITableViewCell *row;
@property(nonatomic,assign) BOOL hasRowMenu;
@end
@implementation NSHListMenuButton
- (BOOL)pointInside:(CGPoint)point withEvent:(UIEvent *)event {
    UITableViewCell *cell = self.row;
    return cell && CGRectContainsPoint(cell.bounds, [self convertPoint:point toView:cell]);
}
- (void)contextMenuInteraction:(UIContextMenuInteraction *)interaction willDisplayMenuForConfiguration:(UIContextMenuConfiguration *)configuration animator:(id<UIContextMenuInteractionAnimating>)animator {
    [self.window endEditing:YES];
    [super contextMenuInteraction:interaction willDisplayMenuForConfiguration:configuration animator:animator];
    if (self.row.accessoryView == self) self.row.contentView.alpha = 0.6;
}
- (void)contextMenuInteraction:(UIContextMenuInteraction *)interaction willEndForConfiguration:(UIContextMenuConfiguration *)configuration animator:(id<UIContextMenuInteractionAnimating>)animator {
    [super contextMenuInteraction:interaction willEndForConfiguration:configuration animator:animator];
    if (self.row.accessoryView == self) self.row.contentView.alpha = 1;
}
@end

@interface NSHListCell : UITableViewCell
@end
@implementation NSHListCell
- (UIView *)hitTest:(CGPoint)point withEvent:(UIEvent *)event {
    UIView *hit = [super hitTest:point withEvent:event];
    if (hit && !self.editing && [self.accessoryView isKindOfClass:NSHListMenuButton.class]) {
        NSHListMenuButton *button = (NSHListMenuButton *)self.accessoryView;
        // 按钮的主菜单在按下时就会抢走长按。需要行菜单时由表格识别轻点与长按。
        if (button.hasRowMenu) return self;
        return button;
    }
    return hit;
}
@end

@interface NSHListData : UITableViewDiffableDataSource<NSString *, NSString *>
@property(nonatomic,copy) NSDictionary *groups;
@property(nonatomic,copy) NSDictionary *rows;
@end
@implementation NSHListData
- (BOOL)tableView:(UITableView *)table canEditRowAtIndexPath:(NSIndexPath *)path {
    NSString *key = [self itemIdentifierForIndexPath:path];
    NSDictionary *row = key ? self.rows[key] : nil;
    return [row[@"selectable"] boolValue] && ![row[@"disabled"] boolValue];
}
- (NSString *)tableView:(UITableView *)table titleForHeaderInSection:(NSInteger)section {
    NSDictionary *group = self.groups[self.snapshot.sectionIdentifiers[section]];
    return [group[@"headerMenu"] isKindOfClass:NSDictionary.class] ? nil : group[@"title"];
}
- (NSString *)tableView:(UITableView *)table titleForFooterInSection:(NSInteger)section {
    return self.groups[self.snapshot.sectionIdentifiers[section]][@"footer"];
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

// 单独的复用标识，普通标题仍由 UITableView 按系统样式渲染。
@interface NSHListMenuHeader : UITableViewHeaderFooterView
@property(nonatomic,strong) UILabel *heading;
@property(nonatomic,strong) UIButton *button;
@end
@implementation NSHListMenuHeader
- (instancetype)initWithReuseIdentifier:(NSString *)identifier {
    if (!(self = [super initWithReuseIdentifier:identifier])) return nil;
    _heading = [UILabel new];
    _heading.font = [UIFont preferredFontForTextStyle:UIFontTextStyleSubheadline];
    _heading.adjustsFontForContentSizeCategory = YES;
    _heading.textColor = UIColor.secondaryLabelColor;
    _heading.accessibilityTraits |= UIAccessibilityTraitHeader;
    [_heading setContentCompressionResistancePriority:UILayoutPriorityDefaultLow forAxis:UILayoutConstraintAxisHorizontal];
    UIButtonConfiguration *config = [UIButtonConfiguration plainButtonConfiguration];
    config.image = [UIImage systemImageNamed:@"chevron.up.chevron.down" withConfiguration:
        [UIImageSymbolConfiguration configurationWithTextStyle:UIFontTextStyleCaption2]];
    config.imagePadding = 4;
    config.imagePlacement = NSDirectionalRectEdgeTrailing;
    config.contentInsets = NSDirectionalEdgeInsetsZero;
    config.titleLineBreakMode = NSLineBreakByTruncatingTail;
    _button = [UIButton buttonWithConfiguration:config primaryAction:nil];
    _button.showsMenuAsPrimaryAction = YES;
    _heading.translatesAutoresizingMaskIntoConstraints = _button.translatesAutoresizingMaskIntoConstraints = NO;
    [self.contentView addSubview:_heading];
    [self.contentView addSubview:_button];
    UILayoutGuide *guide = self.contentView.layoutMarginsGuide;
    [NSLayoutConstraint activateConstraints:@[
        [_heading.leadingAnchor constraintEqualToAnchor:guide.leadingAnchor],
        [_heading.centerYAnchor constraintEqualToAnchor:self.contentView.centerYAnchor],
        [_heading.trailingAnchor constraintLessThanOrEqualToAnchor:_button.leadingAnchor constant:-8],
        [_button.trailingAnchor constraintEqualToAnchor:guide.trailingAnchor],
        [_button.widthAnchor constraintLessThanOrEqualToAnchor:guide.widthAnchor multiplier:0.6],
        [_button.topAnchor constraintEqualToAnchor:self.contentView.topAnchor],
        [_button.bottomAnchor constraintEqualToAnchor:self.contentView.bottomAnchor],
        [_button.heightAnchor constraintGreaterThanOrEqualToConstant:44],
    ]];
    return self;
}
@end

@interface NSHListController : UITableViewController <UITextViewDelegate, UITextFieldDelegate, UIGestureRecognizerDelegate>
@property(nonatomic,strong) NSHListData *source;
@property(nonatomic,strong) UIImpactFeedbackGenerator *switchFeedback;
@property(nonatomic,copy) NSString *opened;
@property(nonatomic,copy) NSString *colorAnchor;
@property(nonatomic,weak) UINavigationController *wheelPanel;
@property(nonatomic,copy) NSString *wheelKey;
@property(nonatomic,assign) NSHListEmit emit;
@property(nonatomic,assign) void *context;
@property(nonatomic,assign) BOOL returning;
@end
@implementation NSHListController
- (void)send:(NSString *)key kind:(NSString *)kind value:(id)value {
    if (!self.emit || !key) return;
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
- (void)handleTap:(UITapGestureRecognizer *)tap {
    [self.tableView endEditing:YES];
    NSIndexPath *path = [self.tableView indexPathForRowAtPoint:[tap locationInView:self.tableView]];
    if (!path || self.tableView.isEditing || self.presentedViewController) return;
    UIView *control = [self.tableView cellForRowAtIndexPath:path].accessoryView;
    if (![control isKindOfClass:NSHListMenuButton.class]) return;
    NSHListMenuButton *button = (NSHListMenuButton *)control;
    if (!button.hasRowMenu || !button.enabled) return;
    if (@available(iOS 17.4, *)) {
        [button performPrimaryAction];
    } else {
        // 旧系统没有主动展开 UIButton 菜单的公开接口，复用原菜单动作。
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
    for (UIView *v = touch.view; v && v != self.tableView; v = v.superview) {
        if ([v isKindOfClass:UITextView.class] || [v isKindOfClass:UIControl.class]) return NO;
    }
    NSIndexPath *path = [self.tableView indexPathForRowAtPoint:[touch locationInView:self.tableView]];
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
        UIAction *action = [UIAction actionWithTitle:title image:nil identifier:nil handler:^(__unused UIAction *a){
            [weak send:key kind:kind value:title];
        }];
        if ([title isEqual:selected]) action.state = UIMenuElementStateOn;
        [actions addObject:action];
    }
    return [UIMenu menuWithChildren:actions];
}
- (UIView *)tableView:(UITableView *)table viewForHeaderInSection:(NSInteger)section {
    NSString *key = self.source.snapshot.sectionIdentifiers[section];
    NSDictionary *group = self.source.groups[key];
    NSDictionary *menu = group[@"headerMenu"];
    if (![menu isKindOfClass:NSDictionary.class]) return nil;
    NSHListMenuHeader *header = (NSHListMenuHeader *)[table dequeueReusableHeaderFooterViewWithIdentifier:@"menuHeader"];
    if (!header) header = [[NSHListMenuHeader alloc] initWithReuseIdentifier:@"menuHeader"];
    header.heading.text = group[@"title"];
    UIButtonConfiguration *config = header.button.configuration;
    config.attributedTitle = [[NSAttributedString alloc] initWithString:menu[@"title"] attributes:@{
        NSFontAttributeName: [UIFont preferredFontForTextStyle:UIFontTextStyleSubheadline]
    }];
    header.button.configuration = config;
    header.button.enabled = ![menu[@"disabled"] boolValue];
    header.button.accessibilityValue = menu[@"selected"];
    header.button.menu = [self menu:menu[@"items"] key:key kind:@"headerMenu"];
    return header;
}
- (UIContextMenuConfiguration *)tableView:(UITableView *)table contextMenuConfigurationForRowAtIndexPath:(NSIndexPath *)path point:(CGPoint)point {
    NSString *key = [self.source itemIdentifierForIndexPath:path];
    NSDictionary *row = self.source.rows[key];
    if (![row[@"menu"] count] || [row[@"disabled"] boolValue] || [row[@"kind"] isEqual:@"select"]) return nil;
    UIView *input = [table cellForRowAtIndexPath:path].accessoryView;
    if (([input isKindOfClass:UITextField.class] || [input isKindOfClass:UITextView.class]) &&
        CGRectContainsPoint(input.bounds, [table convertPoint:point toView:input])) return nil;
    __weak typeof(self) weak = self;
    return [UIContextMenuConfiguration configurationWithIdentifier:key previewProvider:nil actionProvider:^UIMenu *(__unused NSArray *suggestions) {
        return [weak menu:row[@"menu"] key:key kind:@"menu"];
    }];
}
- (UITableViewCell *)cell:(NSString *)key {
    UITableViewCell *cell = [self.tableView dequeueReusableCellWithIdentifier:@"row"];
    if (!cell) cell = [[NSHListCell alloc] initWithStyle:UITableViewCellStyleSubtitle reuseIdentifier:@"row"];
    NSDictionary *r = self.source.rows[key];
    NSString *kind = r[@"kind"];
    BOOL disabled = [r[@"disabled"] boolValue], checked = [r[@"checked"] boolValue];
    cell.contentView.alpha = 1;
    cell.accessibilityIdentifier = key;
    cell.accessibilityTraits = UIAccessibilityTraitNone;
    cell.userInteractionEnabled = !disabled;
    cell.selectionStyle = NSHListCanHighlight(r) ? UITableViewCellSelectionStyleDefault : UITableViewCellSelectionStyleNone;
    cell.accessoryView = nil;
    cell.accessoryType = UITableViewCellAccessoryNone;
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
    if ([r[@"symbol"] length]) content.image = [UIImage systemImageNamed:r[@"symbol"]];
    __weak typeof(self) weak = self;
    if ([kind isEqual:@"open"]) {
        cell.accessoryType = UITableViewCellAccessoryDisclosureIndicator;
    } else if ([kind isEqual:@"switch"]) {
        UISwitch *toggle = [UISwitch new];
        toggle.on = checked;
        toggle.enabled = !disabled;
        toggle.accessibilityLabel = r[@"title"];
        toggle.onTintColor = self.tableView.tintColor;
        [toggle addAction:[UIAction actionWithHandler:^(UIAction *a) {
            [weak send:key kind:@"switch" value:@([(UISwitch *)a.sender isOn])];
        }] forControlEvents:UIControlEventValueChanged];
        cell.accessoryView = toggle;
    } else if ([kind isEqual:@"choose"] || [kind isEqual:@"dropdown"] || [kind isEqual:@"wheel"]) {
        UIButtonConfiguration *config = [UIButtonConfiguration plainButtonConfiguration];
        config.title = r[@"value"];
        config.baseForegroundColor = self.tableView.tintColor;
        config.contentInsets = NSDirectionalEdgeInsetsMake(0, 8, 0, 0);
        UIImageSymbolConfiguration *sym = [UIImageSymbolConfiguration configurationWithPointSize:12 weight:UIImageSymbolWeightMedium scale:UIImageSymbolScaleSmall];
        config.image = [UIImage systemImageNamed:@"chevron.up.chevron.down" withConfiguration:sym];
        config.imagePlacement = NSDirectionalRectEdgeTrailing;
        config.imagePadding = 5;
        config.titleLineBreakMode = NSLineBreakByTruncatingTail;
        UIButton *button;
        if ([kind isEqual:@"wheel"]) {
            button = [UIButton buttonWithConfiguration:config primaryAction:nil];
            button.userInteractionEnabled = NO;
        } else {
            NSHListMenuButton *trigger = [NSHListMenuButton buttonWithType:UIButtonTypeCustom];
            trigger.configuration = config;
            trigger.row = cell;
            trigger.hasRowMenu = [r[@"menu"] count] > 0;
            trigger.menu = [self menu:r[@"options"] key:key kind:kind];
            trigger.showsMenuAsPrimaryAction = YES;
            button = trigger;
        }
        button.enabled = !disabled && [r[@"options"] count] > 0;
        button.accessibilityLabel = r[@"title"];
        button.accessibilityValue = r[@"value"];
        CGFloat maxW = self.tableView.bounds.size.width > 0 ? self.tableView.bounds.size.width * 0.5 : 180;
        CGSize fit = [button sizeThatFits:CGSizeMake(maxW, 44)];
        button.bounds = CGRectMake(0, 0, MIN(fit.width, maxW), 44);
        cell.accessoryView = button;
    } else if ([kind isEqual:@"color"]) {
        NSHListColorAccessory *color = [NSHListColorAccessory new];
        [color update:r];
        cell.accessoryView = color;
    } else if ([kind isEqual:@"input"] || [kind isEqual:@"area"]) {
        CGFloat tableWidth = self.tableView.bounds.size.width > 0 ? self.tableView.bounds.size.width : 360.0;
        CGFloat inputWidth = MAX(120.0, MIN(220.0, tableWidth * 0.45));
        CGRect frame = CGRectMake(0, 0, inputWidth, 38);
        if ([kind isEqual:@"input"]) {
            UITextField *field = [[UITextField alloc] initWithFrame:frame];
            field.delegate = self;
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
    } else if (checked && [kind isEqual:@"press"]) cell.accessoryType = UITableViewCellAccessoryCheckmark;
    if ([r[@"value"] length] && !cell.accessoryView) {
        UILabel *label = [UILabel new];
        label.text = r[@"value"];
        label.textColor = UIColor.secondaryLabelColor;
        [label sizeToFit];
        cell.accessoryView = label;
    }
    if (disabled) content.textProperties.color = content.secondaryTextProperties.color = UIColor.tertiaryLabelColor;
    cell.contentConfiguration = content;
    return cell;
}
- (CGFloat)tableView:(UITableView *)table heightForRowAtIndexPath:(NSIndexPath *)path {
    return [self.source.rows[[self.source itemIdentifierForIndexPath:path]][@"kind"] isEqual:@"area"] ? 110 : UITableViewAutomaticDimension;
}
- (void)viewDidLoad {
    [super viewDidLoad];
    self.clearsSelectionOnViewWillAppear = NO;
    self.tableView.allowsMultipleSelectionDuringEditing = YES;
    UITapGestureRecognizer *tap = [[UITapGestureRecognizer alloc] initWithTarget:self action:@selector(handleTap:)];
    tap.delegate = self;
    tap.cancelsTouchesInView = NO;
    [self.tableView addGestureRecognizer:tap];
    self.tableView.keyboardDismissMode = UIScrollViewKeyboardDismissModeInteractive;
    __weak typeof(self) weak = self;
    self.source = [[NSHListData alloc] initWithTableView:self.tableView cellProvider:^UITableViewCell *(__unused UITableView *table,__unused NSIndexPath *path,NSString *key){
        return [weak cell:key];
    }];
}
- (void)restore {
    if (self.returning) return;
    if (self.tableView.isEditing) {
        // 仅校正受控状态的差异，避免反复设置选中打断系统连续拖选。
        NSSet *selected = [NSSet setWithArray:self.tableView.indexPathsForSelectedRows ?: @[]];
        for (NSIndexPath *path in selected) {
            NSDictionary *row = self.source.rows[[self.source itemIdentifierForIndexPath:path]];
            if (![row[@"checked"] boolValue] || ![row[@"selectable"] boolValue])
                [self.tableView deselectRowAtIndexPath:path animated:NO];
        }
        for (NSString *key in self.source.rows) {
            NSDictionary *row = self.source.rows[key];
            if (![row[@"checked"] boolValue] || ![row[@"selectable"] boolValue]) continue;
            NSIndexPath *path = [self.source indexPathForItemIdentifier:key];
            if (path && ![selected containsObject:path])
                [self.tableView selectRowAtIndexPath:path animated:NO scrollPosition:UITableViewScrollPositionNone];
        }
        return;
    }
    NSIndexPath *target = self.opened ? [self.source indexPathForItemIdentifier:self.opened] : nil;
    NSIndexPath *old = self.tableView.indexPathForSelectedRow;
    if (old && ![old isEqual:target]) [self.tableView deselectRowAtIndexPath:old animated:YES];
    if (target) [self.tableView selectRowAtIndexPath:target animated:NO scrollPosition:UITableViewScrollPositionNone];
}
- (void)syncScrollInsets {
    UITableView *table = self.tableView;
    UIEdgeInsets target = UIEdgeInsetsZero;
    if (table.contentInsetAdjustmentBehavior == UIScrollViewContentInsetAdjustmentNever) {
        UIEdgeInsets safe = self.view.safeAreaInsets;
        target = UIEdgeInsetsMake(safe.top, 0, safe.bottom, 0);
    }
    UIEdgeInsets current = table.contentInset;
    if (fabs(current.top - target.top) < 0.5 && fabs(current.bottom - target.bottom) < 0.5) {
        return;
    }
    BOOL atTop = table.contentOffset.y <= -table.adjustedContentInset.top + 0.5;
    table.contentInset = target;
    table.verticalScrollIndicatorInsets = target;
    if (atTop) {
        CGPoint offset = table.contentOffset;
        offset.y = -table.adjustedContentInset.top;
        table.contentOffset = offset;
    }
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
        NSIndexPath *path = weak.tableView.indexPathForSelectedRow;
        if (path) [weak.tableView deselectRowAtIndexPath:path animated:animated];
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
- (BOOL)tableView:(UITableView *)table shouldHighlightRowAtIndexPath:(NSIndexPath *)path {
    return NSHListCanHighlight(self.source.rows[[self.source itemIdentifierForIndexPath:path]]);
}
- (NSIndexPath *)tableView:(UITableView *)table willSelectRowAtIndexPath:(NSIndexPath *)path {
    return [self tableView:table shouldHighlightRowAtIndexPath:path] ? path : nil;
}
- (BOOL)tableView:(UITableView *)table shouldBeginMultipleSelectionInteractionAtIndexPath:(NSIndexPath *)path {
    return table.isEditing && [self tableView:table shouldHighlightRowAtIndexPath:path];
}
- (void)tableView:(UITableView *)table didDeselectRowAtIndexPath:(NSIndexPath *)path {
    if (table.isEditing) [self send:[self.source itemIdentifierForIndexPath:path] kind:@"select" value:@NO];
}
- (void)tableView:(UITableView *)table didSelectRowAtIndexPath:(NSIndexPath *)path {
    [table endEditing:YES];
    NSString *key = [self.source itemIdentifierForIndexPath:path];
    NSDictionary *r = self.source.rows[key];
    if (table.isEditing) {
        [self send:key kind:@"select" value:@YES];
        return;
    }
    if (![r[@"kind"] isEqual:@"open"]) [table deselectRowAtIndexPath:path animated:YES];
    if ([r[@"kind"] isEqual:@"color"]) {
        UITableViewCell *cell = [table cellForRowAtIndexPath:path];
        UIView *anchor = cell.accessoryView ?: cell;
        CGRect rect = [anchor convertRect:anchor.bounds toView:table.superview];
        self.colorAnchor = key;
        [self send:key kind:@"color" value:@[@(rect.origin.x), @(rect.origin.y), @(rect.size.width), @(rect.size.height)]];
        return;
    }
    if ([r[@"kind"] isEqual:@"wheel"]) {
        if (self.presentedViewController || self.wheelPanel) return;
        NSMutableArray *items = [NSMutableArray array];
        for (NSString *label in r[@"options"])
            [items addObject:@{@"id":label, @"label":label, @"disabled":@NO}];
        NSDictionary *state = @{@"mode":@"Wheel", @"items":items, @"value":r[@"value"],
                                @"prompt":[@"选择" stringByAppendingString:r[@"title"]]};
        __weak typeof(self) weak = self;
        self.wheelKey = key;
        self.wheelPanel = NSHShowSelectPanel(self, state, table.tintColor, ^(NSString *value) {
            if ([weak.source.rows[key][@"kind"] isEqual:@"wheel"]) [weak send:key kind:@"choose" value:value];
        });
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
- (void)update:(NSDictionary *)model {
    self.overrideUserInterfaceStyle = [model[@"dark"] boolValue] ? UIUserInterfaceStyleDark : UIUserInterfaceStyleLight;
    unsigned color = [model[@"color"] unsignedIntValue];
    UIColor *tint = [UIColor colorWithRed:(color>>24)/255. green:((color>>16)&255)/255. blue:((color>>8)&255)/255. alpha:(color&255)/255.];
    if (![self.view.tintColor isEqual:tint]) self.view.tintColor = tint;
    BOOL editing = [model[@"editing"] boolValue];
    if (editing != self.tableView.isEditing) {
        [self.tableView endEditing:YES];
        [self.tableView setEditing:editing animated:NO];
    }
    NSDiffableDataSourceSnapshot *snapshot = [NSDiffableDataSourceSnapshot new];
    NSMutableDictionary *rows = [NSMutableDictionary dictionary], *groups = [NSMutableDictionary dictionary];
    NSMutableArray *reload = [NSMutableArray array];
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
            UITableViewCell *cell = [self.tableView cellForRowAtIndexPath:path];
            UIView *control = cell.accessoryView;
            if (control.isFirstResponder && [r[@"kind"] isEqual:self.source.rows[key][@"kind"]] && ![r[@"disabled"] boolValue]) {
                if ([control conformsToProtocol:@protocol(UITextInput)] && ![(id<UITextInput>)control markedTextRange] && ![[(UITextField *)control text] isEqual:r[@"value"]])
                    [(UITextField *)control setText:r[@"value"]];
                continue;
            }
            // 只变更受控值时保留原 cell，避免打断拖选、开关和取消高亮动画。
            NSDictionary *old = self.source.rows[key];
            BOOL colorRow = [r[@"kind"] isEqual:@"color"];
            BOOL checked = [r[@"checked"] boolValue];
            if (![r isEqual:old]) {
                NSMutableDictionary *updated = [old mutableCopy];
                updated[@"checked"] = r[@"checked"];
                // 触觉选项只影响下次点击，无需重载行。
                updated[@"haptics"] = r[@"haptics"];
                if (colorRow) {
                    updated[@"swatch"] = r[@"swatch"];
                    updated[@"value"] = r[@"value"];
                }
                if (![r isEqual:updated]) {
                    [reload addObject:key];
                    continue;
                }
                if (colorRow) [(NSHListColorAccessory *)control update:r];
                if ([r[@"kind"] isEqual:@"press"] && !control)
                    cell.accessoryType = checked ? UITableViewCellAccessoryCheckmark : UITableViewCellAccessoryNone;
            }
            // 即使宿主拒绝本次变更，也要把 UISwitch 还原到受控值。
            if ([control isKindOfClass:UISwitch.class]) {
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
        UITableView *table = self.controller.tableView;
        if (atTop) {
            if ([page contentScrollViewForEdge:NSDirectionalRectEdgeTop] != table) {
                [page setContentScrollView:table forEdge:NSDirectionalRectEdgeTop];
                if (!page.transitionCoordinator) {
                    [page.navigationController.navigationBar setNeedsLayout];
                }
            }
        } else if ([page contentScrollViewForEdge:NSDirectionalRectEdgeTop] == table) {
            [page setContentScrollView:nil forEdge:NSDirectionalRectEdgeTop];
        }
    }
}
- (void)unlink {
    [self.controller.wheelPanel dismissViewControllerAnimated:NO completion:nil];
    if (@available(iOS 15.0, *)) {
        UIViewController *page = [self navigationContentController];
        if (page && [page contentScrollViewForEdge:NSDirectionalRectEdgeTop] == self.controller.tableView) {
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
    self.controller.view.frame = self.bounds;
    [self syncNavigationContentScrollView];
}
@end

void *nsh_table_create(void *ctx, NSHListEmit emit) {
    NSHListHost *host = [NSHListHost new];
    host.controller = [[NSHListController alloc] initWithStyle:UITableViewStyleInsetGrouped];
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
        host.controller = [[NSHListController alloc] initWithStyle:plain ? UITableViewStylePlain : UITableViewStyleInsetGrouped];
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
