#import <UIKit/UIKit.h>

typedef void (*NSHListEmit)(void *, const uint8_t *, size_t);
@interface NSHListData : UITableViewDiffableDataSource<NSString *, NSString *>
@property(nonatomic,copy) NSDictionary *groups;
@end
@implementation NSHListData
- (NSString *)tableView:(UITableView *)table titleForHeaderInSection:(NSInteger)section {
    NSDictionary *group = self.groups[self.snapshot.sectionIdentifiers[section]];
    return [group[@"headerMenu"] isKindOfClass:NSDictionary.class] ? nil : group[@"title"];
}
- (NSString *)tableView:(UITableView *)table titleForFooterInSection:(NSInteger)section {
    return self.groups[self.snapshot.sectionIdentifiers[section]][@"footer"];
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

@interface NSHListController : UITableViewController <UITextViewDelegate>
@property(nonatomic,strong) NSHListData *source;
@property(nonatomic,copy) NSDictionary *rows;
@property(nonatomic,copy) NSString *opened;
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
    } else if (!self.rows[key] || [self.rows[key][@"disabled"] boolValue]) return;
    NSData *data = [NSJSONSerialization dataWithJSONObject:@[key,kind,value] options:0 error:nil];
    if (data) self.emit(self.context,data.bytes,data.length);
}
- (void)textViewDidChange:(UITextView *)view {
    if (!view.markedTextRange) [self send:view.accessibilityIdentifier kind:@"input" value:view.text];
}
- (UIMenu *)menu:(NSArray *)items key:(NSString *)key kind:(NSString *)kind {
    NSMutableArray *actions = [NSMutableArray array];
    __weak typeof(self) weak = self;
    NSString *selected = nil;
    if ([kind isEqual:@"choose"]) selected = self.rows[key][@"value"];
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
    NSDictionary *row = self.rows[key];
    if (![row[@"menu"] count] || [row[@"disabled"] boolValue] || [row[@"kind"] isEqual:@"select"]) return nil;
    __weak typeof(self) weak = self;
    return [UIContextMenuConfiguration configurationWithIdentifier:key previewProvider:nil actionProvider:^UIMenu *(__unused NSArray *suggestions) {
        return [weak menu:row[@"menu"] key:key kind:@"menu"];
    }];
}
- (UITableViewCell *)cell:(NSString *)key {
    UITableViewCell *cell = [self.tableView dequeueReusableCellWithIdentifier:@"row"];
    if (!cell) cell = [[UITableViewCell alloc] initWithStyle:UITableViewCellStyleSubtitle reuseIdentifier:@"row"];
    NSDictionary *r = self.rows[key];
    NSString *kind = r[@"kind"];
    BOOL disabled = [r[@"disabled"] boolValue], checked = [r[@"checked"] boolValue];
    cell.accessibilityIdentifier = key;
    cell.accessibilityTraits = UIAccessibilityTraitNone;
    cell.userInteractionEnabled = !disabled;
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
    if ([kind isEqual:@"select"]) {
        content.image = [r[@"selectable"] boolValue] ? [UIImage systemImageNamed:checked ? @"checkmark.circle.fill" : @"circle"] : nil;
        cell.accessibilityTraits = checked ? UIAccessibilityTraitSelected : UIAccessibilityTraitNone;
    } else if ([kind isEqual:@"open"]) {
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
    } else if ([kind isEqual:@"choose"]) {
        UIButtonConfiguration *config = [UIButtonConfiguration plainButtonConfiguration];
        config.title = r[@"value"];
        config.baseForegroundColor = UIColor.secondaryLabelColor;
        config.contentInsets = NSDirectionalEdgeInsetsMake(0, 8, 0, 0);
        UIImageSymbolConfiguration *sym = [UIImageSymbolConfiguration configurationWithPointSize:12 weight:UIImageSymbolWeightMedium scale:UIImageSymbolScaleSmall];
        config.image = [UIImage systemImageNamed:@"chevron.up.chevron.down" withConfiguration:sym];
        config.imagePlacement = NSDirectionalRectEdgeTrailing;
        config.imagePadding = 5;
        config.titleLineBreakMode = NSLineBreakByTruncatingTail;
        UIButton *button = [UIButton buttonWithConfiguration:config primaryAction:nil];
        button.menu = [self menu:r[@"options"] key:key kind:kind];
        button.showsMenuAsPrimaryAction = YES;
        CGFloat maxW = self.tableView.bounds.size.width > 0 ? self.tableView.bounds.size.width * 0.5 : 180;
        CGSize fit = [button sizeThatFits:CGSizeMake(maxW, 44)];
        button.bounds = CGRectMake(0, 0, MIN(fit.width, maxW), 44);
        cell.accessoryView = button;
    } else if ([kind isEqual:@"color"]) {
        unsigned hex = [r[@"swatch"] unsignedIntValue];
        UIView *container = [[UIView alloc] initWithFrame:CGRectMake(0, 0, 108, 32)];
        container.userInteractionEnabled = NO;
        UIView *dot = [[UIView alloc] initWithFrame:CGRectMake(80, 5, 22, 22)];
        dot.layer.cornerRadius = 11;
        dot.layer.borderWidth = 1;
        dot.layer.borderColor = UIColor.separatorColor.CGColor;
        dot.backgroundColor = [UIColor colorWithRed:((hex>>16)&255)/255. green:((hex>>8)&255)/255. blue:(hex&255)/255. alpha:1.];
        UILabel *label = [[UILabel alloc] initWithFrame:CGRectMake(0, 0, 74, 32)];
        label.text = r[@"value"];
        label.textColor = UIColor.secondaryLabelColor;
        label.textAlignment = NSTextAlignmentRight;
        label.font = [UIFont monospacedSystemFontOfSize:13 weight:UIFontWeightRegular];
        [container addSubview:label];
        [container addSubview:dot];
        cell.accessoryView = container;
    } else if ([kind isEqual:@"input"] || [kind isEqual:@"area"]) {
        CGFloat tableWidth = self.tableView.bounds.size.width > 0 ? self.tableView.bounds.size.width : 360.0;
        CGFloat inputWidth = MAX(120.0, MIN(220.0, tableWidth * 0.45));
        CGRect frame = CGRectMake(0, 0, inputWidth, 38);
        if ([kind isEqual:@"input"]) {
            UITextField *field = [[UITextField alloc] initWithFrame:frame];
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
            area.font = [UIFont preferredFontForTextStyle:UIFontTextStyleBody];
            area.adjustsFontForContentSizeCategory = YES;
            area.accessibilityIdentifier = key;
            area.accessibilityLabel = r[@"title"];
            area.text = r[@"value"];
            area.delegate = self;
            cell.accessoryView = area;
        }
    } else if (checked) cell.accessoryType = UITableViewCellAccessoryCheckmark;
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
    return [self.rows[[self.source itemIdentifierForIndexPath:path]][@"kind"] isEqual:@"area"] ? 110 : UITableViewAutomaticDimension;
}
- (void)viewDidLoad {
    [super viewDidLoad];
    self.clearsSelectionOnViewWillAppear = NO;
    self.tableView.keyboardDismissMode = UIScrollViewKeyboardDismissModeInteractive;
    __weak typeof(self) weak = self;
    self.source = [[NSHListData alloc] initWithTableView:self.tableView cellProvider:^UITableViewCell *(__unused UITableView *table,__unused NSIndexPath *path,NSString *key){
        return [weak cell:key];
    }];
}
- (void)restore {
    if (self.returning) return;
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
- (NSIndexPath *)tableView:(UITableView *)table willSelectRowAtIndexPath:(NSIndexPath *)path {
    NSDictionary *r = self.rows[[self.source itemIdentifierForIndexPath:path]];
    if ([r[@"disabled"] boolValue] || [@[@"choose",@"input",@"area"] containsObject:r[@"kind"]]) return nil;
    return path;
}
- (void)tableView:(UITableView *)table didSelectRowAtIndexPath:(NSIndexPath *)path {
    [table endEditing:YES];
    NSString *key = [self.source itemIdentifierForIndexPath:path];
    NSDictionary *r = self.rows[key];
    if (![r[@"kind"] isEqual:@"open"]) [table deselectRowAtIndexPath:path animated:YES];
    // 逻辑取反的结果是 int，直接装箱会把 JSON 布尔值变成数字。
    BOOL nextChecked = ![r[@"checked"] boolValue];
    [self send:key kind:r[@"kind"] value:@(nextChecked)];
}
- (void)update:(NSDictionary *)model {
    self.overrideUserInterfaceStyle = [model[@"dark"] boolValue] ? UIUserInterfaceStyleDark : UIUserInterfaceStyleLight;
    unsigned color = [model[@"color"] unsignedIntValue];
    UIColor *tint = [UIColor colorWithRed:(color>>24)/255. green:((color>>16)&255)/255. blue:((color>>8)&255)/255. alpha:(color&255)/255.];
    BOOL changed = ![self.view.tintColor isEqual:tint];
    self.view.tintColor = tint;
    NSDiffableDataSourceSnapshot *snapshot = [NSDiffableDataSourceSnapshot new];
    NSMutableDictionary *rows = [NSMutableDictionary dictionary], *groups = [NSMutableDictionary dictionary];
    NSMutableArray *reload = [NSMutableArray array];
    for (NSDictionary *group in model[@"sections"]) {
        NSString *section = group[@"id"];
        groups[section] = group;
        [snapshot appendSectionsWithIdentifiers:@[section]];
        NSDictionary *previous = self.source.groups[section];
        BOOL refreshHeader = previous && (![previous[@"headerMenu"] isEqual:group[@"headerMenu"]] ||
                                            ![previous[@"title"] isEqual:group[@"title"]]);
        if (refreshHeader) [snapshot reloadSectionsWithIdentifiers:@[section]];
        for (NSDictionary *r in group[@"rows"]) {
            NSString *key = r[@"id"];
            rows[key] = r;
            [snapshot appendItemsWithIdentifiers:@[key] intoSectionWithIdentifier:section];
            NSIndexPath *path = [self.source indexPathForItemIdentifier:key];
            if (!path || refreshHeader) continue;
            UITableViewCell *cell = [self.tableView cellForRowAtIndexPath:path];
            UIView *control = cell.accessoryView;
            if (control.isFirstResponder && [r[@"kind"] isEqual:self.rows[key][@"kind"]] && ![r[@"disabled"] boolValue]) {
                if ([control conformsToProtocol:@protocol(UITextInput)] && ![(id<UITextInput>)control markedTextRange] && ![[(UITextField *)control text] isEqual:r[@"value"]])
                    [(UITextField *)control setText:r[@"value"]];
                continue;
            }
            if (changed || ![r isEqual:self.rows[key]] || [control isKindOfClass:UISwitch.class]) [reload addObject:key];
        }
    }
    self.source.groups = groups;
    self.rows = rows;
    NSString *opened = model[@"opened"];
    self.opened = [opened isKindOfClass:NSString.class] && [rows[opened][@"kind"] isEqual:@"open"] && ![rows[opened][@"disabled"] boolValue] ? opened : nil;
    [snapshot reloadItemsWithIdentifiers:reload];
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
