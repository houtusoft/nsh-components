#import "Select.h"
#import "../native_sheet.h"

// 同一张原色图片用于菜单、触发器和表单。浅色和深色背景上均保留细描边。
UIImage *NSHSelectSwatch(id hex) {
    if (![hex isKindOfClass:NSNumber.class]) return nil;
    uint32_t rgb = [hex unsignedIntValue];
    UIColor *color = [UIColor colorWithRed:((rgb>>16)&255)/255. green:((rgb>>8)&255)/255. blue:(rgb&255)/255. alpha:1];
    UIGraphicsImageRenderer *renderer = [[UIGraphicsImageRenderer alloc] initWithSize:CGSizeMake(18,18)];
    UIImage *image = [renderer imageWithActions:^(__unused UIGraphicsImageRendererContext *context) {
        UIBezierPath *dot = [UIBezierPath bezierPathWithOvalInRect:CGRectMake(0.5,0.5,17,17)];
        [color setFill];
        [dot fill];
        [[UIColor colorWithWhite:0.5 alpha:0.35] setStroke];
        dot.lineWidth = 0.75;
        [dot stroke];
    }];
    return [image imageWithRenderingMode:UIImageRenderingModeAlwaysOriginal];
}
NSAttributedString *NSHSelectTitle(NSString *title, id hex) {
    UIImage *dot = NSHSelectSwatch(hex);
    if (!dot) return [[NSAttributedString alloc] initWithString:title];
    NSTextAttachment *attachment = [NSTextAttachment new];
    attachment.image = dot;
    attachment.bounds = CGRectMake(0,-3,16,16);
    NSMutableAttributedString *text = [[NSAttributedString attributedStringWithAttachment:attachment] mutableCopy];
    [text appendAttributedString:[[NSAttributedString alloc] initWithString:[@"  " stringByAppendingString:title]]];
    return text;
}

@interface NSHCSelectPanel : UITableViewController <UIPickerViewDataSource, UIPickerViewDelegate>
@property(nonatomic,copy) NSArray<NSDictionary *> *rows;
@property(nonatomic,copy) NSArray<NSArray<NSDictionary *> *> *sections;
@property(nonatomic,copy) NSString *value;
@property(nonatomic) BOOL groupTitles;
@property(nonatomic) CGFloat fittingHeight;
@property(nonatomic,copy) void (^commit)(NSString *);
@property(nonatomic,strong) UIPickerView *wheel;
@property(nonatomic,copy) void (^closed)(void);
@end

@implementation NSHCSelectPanel
- (void)viewDidLoad {
    [super viewDidLoad];

    if (!self.wheel) {
        // 只合并相邻同名组，保持条目的原顺序。
        NSMutableArray *sections = [NSMutableArray array];
        NSMutableArray *current = nil;
        NSString *group = nil;
        for (NSDictionary *row in self.rows) {
            NSString *next = row[@"group"] ?: @"";
            if (![next isEqual:group]) {
                group = next;
                current = [NSMutableArray array];
                [sections addObject:current];
            }
            [current addObject:row];
        }
        self.sections = sections;
        self.tableView.rowHeight = 48.;
        self.tableView.estimatedRowHeight = 0;
        self.tableView.alwaysBounceVertical = NO;
        self.tableView.sectionHeaderTopPadding = 0;
        self.tableView.estimatedSectionHeaderHeight = 0;
        self.tableView.estimatedSectionFooterHeight = 0;
        // 显式指定表尾，避免 insetGrouped 在末组的 12 pt 之外再追加系统间距。
        self.tableView.tableFooterView = [[UIView alloc] initWithFrame:CGRectMake(0,0,1,12)];
        self.tableView.tableHeaderView = [[UIView alloc] initWithFrame:CGRectMake(0,0,1, self.title.length ? 4 : 24)];
    } else {
        self.wheel.delegate = self;
        self.wheel.dataSource = self;
        // 导航栏与底部安全区之外的空间全部留给滚轮。
        [self.tableView addSubview:self.wheel];
        self.wheel.translatesAutoresizingMaskIntoConstraints = NO;
        UILayoutGuide *guide = self.tableView.safeAreaLayoutGuide;
        [NSLayoutConstraint activateConstraints:@[
            [self.wheel.centerYAnchor constraintEqualToAnchor:guide.centerYAnchor],
            [self.wheel.centerXAnchor constraintEqualToAnchor:guide.centerXAnchor],
            [self.wheel.widthAnchor constraintEqualToAnchor:guide.widthAnchor constant:-24],
            [self.wheel.heightAnchor constraintEqualToAnchor:guide.heightAnchor],
        ]];
        self.tableView.scrollEnabled = NO;
        self.navigationItem.leftBarButtonItem = [[UIBarButtonItem alloc] initWithTitle:@"取消" style:UIBarButtonItemStylePlain target:self action:@selector(cancel)];
        self.navigationItem.rightBarButtonItem = [[UIBarButtonItem alloc] initWithTitle:@"完成" style:UIBarButtonItemStylePlain target:self action:@selector(done)];
        // iOS 26 玻璃栏按钮默认按系统前景色绘制，显式使用应用主色。
        self.navigationItem.leftBarButtonItem.tintColor = self.navigationController.navigationBar.tintColor;
        self.navigationItem.rightBarButtonItem.tintColor = self.navigationController.navigationBar.tintColor;
        NSInteger index = [[self.rows valueForKey:@"id"] indexOfObject:self.value];
        if (index != NSNotFound) [self.wheel selectRow:index inComponent:0 animated:NO];
    }
}
- (void)viewDidLayoutSubviews {
    [super viewDidLayoutSubviews];
    if (self.wheel) return;
    UITableView *table = self.tableView;
    UIEdgeInsets insets = table.adjustedContentInset;
    CGFloat extent = table.contentSize.height + insets.top + insets.bottom;
    // 停靠高度不含底部安全区。导航栏实际高度因系统版本、方向而异。
    if (@available(iOS 16.0, *)) {
        CGFloat fit = ceil(extent - table.safeAreaInsets.bottom);
        if (table.window && table.contentSize.height > 0 && fit != self.fittingHeight) {
            self.fittingHeight = fit;
            [self.navigationController.sheetPresentationController invalidateDetents];
        }
    }
    table.showsVerticalScrollIndicator = extent > table.bounds.size.height + 0.5;
}
- (void)viewDidDisappear:(BOOL)animated {
    [super viewDidDisappear:animated];
    if (self.closed && (self.navigationController.isBeingDismissed || !self.navigationController.presentingViewController)) {
        self.closed();
        self.closed = nil;
    }
}
- (void)cancel { [self dismissViewControllerAnimated:YES completion:nil]; }
- (void)done {
    NSInteger i = [self.wheel selectedRowInComponent:0];
    if (i >= 0 && (NSUInteger)i < self.rows.count) self.commit(self.rows[i][@"id"]);
    [self cancel];
}
- (CGFloat)pickerView:(UIPickerView *)picker rowHeightForComponent:(NSInteger)c { return 36; }
- (NSInteger)numberOfComponentsInPickerView:(UIPickerView *)picker { return 1; }
- (NSInteger)pickerView:(UIPickerView *)picker numberOfRowsInComponent:(NSInteger)c { return self.rows.count; }
- (NSAttributedString *)pickerView:(UIPickerView *)picker attributedTitleForRow:(NSInteger)i forComponent:(NSInteger)c {
    return NSHSelectTitle(self.rows[i][@"label"], self.rows[i][@"swatch"]);
}
- (NSInteger)numberOfSectionsInTableView:(UITableView *)table { return self.sections.count; }
- (NSInteger)tableView:(UITableView *)table numberOfRowsInSection:(NSInteger)section {
    return self.sections[section].count;
}
- (NSString *)tableView:(UITableView *)table titleForHeaderInSection:(NSInteger)section {
    NSString *title = self.sections[section].firstObject[@"group"];
    return self.groupTitles && title.length ? title : nil;
}
- (CGFloat)tableView:(UITableView *)table heightForHeaderInSection:(NSInteger)section {
    return [self tableView:table titleForHeaderInSection:section] ? 28 : CGFLOAT_MIN;
}
- (CGFloat)tableView:(UITableView *)table heightForFooterInSection:(NSInteger)section {
    return (NSUInteger)section + 1 < self.sections.count ? 14 : CGFLOAT_MIN;
}
- (UITableViewCell *)tableView:(UITableView *)table cellForRowAtIndexPath:(NSIndexPath *)path {
    NSDictionary *item = self.sections[path.section][path.row];
    UITableViewCell *cell = [table dequeueReusableCellWithIdentifier:@"item"];
    if (!cell) cell = [[UITableViewCell alloc] initWithStyle:UITableViewCellStyleSubtitle reuseIdentifier:@"item"];
    UIListContentConfiguration *content = cell.defaultContentConfiguration;
    content.text = item[@"label"];
    content.image = NSHSelectSwatch(item[@"swatch"]);
    content.textProperties.numberOfLines = 1;
    cell.contentConfiguration = content;
    cell.userInteractionEnabled = ![item[@"disabled"] boolValue];
    cell.contentView.alpha = cell.userInteractionEnabled ? 1 : 0.4;
    cell.accessoryType = [item[@"id"] isEqual:self.value] ? UITableViewCellAccessoryCheckmark : UITableViewCellAccessoryNone;
    return cell;
}
- (void)tableView:(UITableView *)table didSelectRowAtIndexPath:(NSIndexPath *)path {
    self.commit(self.sections[path.section][path.row][@"id"]);
    [self cancel];
}
@end

UINavigationController *NSHShowSelectPanel(UIViewController *vc, NSDictionary *state, UIColor *tint, void (^commit)(NSString *)) {
    NSHCSelectPanel *panel = [[NSHCSelectPanel alloc] initWithStyle:UITableViewStyleInsetGrouped];
    panel.rows = state[@"items"];
    if ([state[@"mode"] isEqual:@"Wheel"]) {
        panel.wheel = [UIPickerView new];
        panel.rows = [panel.rows filteredArrayUsingPredicate:[NSPredicate predicateWithFormat:@"disabled == NO"]];
    }
    panel.value = state[@"value"];
    panel.groupTitles = [state[@"groupTitles"] boolValue];
    panel.title = panel.wheel || [state[@"sheetTitle"] boolValue] ? state[@"prompt"] : nil;
    panel.commit = commit;
    UINavigationController *nav = [[UINavigationController alloc] initWithRootViewController:panel];
    nav.modalPresentationStyle = UIModalPresentationPageSheet;
    UISheetPresentationController *sheet = nav.sheetPresentationController;
    if (panel.wheel) {
        if (!panel.rows.count) return nil;
        if (@available(iOS 16.0, *)) {
            sheet.detents = @[[UISheetPresentationControllerDetent customDetentWithIdentifier:@"wheel"
                resolver:^CGFloat(id<UISheetPresentationControllerDetentResolutionContext> context) {
                    return MIN(264., context.maximumDetentValue);
                }]];
        } else {
            sheet.detents = @[UISheetPresentationControllerDetent.mediumDetent];
        }
    } else {
        nav.navigationBarHidden = !panel.title.length;
        sheet.prefersGrabberVisible = YES;
        BOOL expand = [state[@"expandable"] boolValue];
        UISheetPresentationControllerDetent *initial = UISheetPresentationControllerDetent.mediumDetent;
        if (@available(iOS 16.0, *)) {
            panel.fittingHeight = [state[@"sheetHeight"] doubleValue] + (panel.title.length ? 76 : 36);
            __weak NSHCSelectPanel *weakPanel = panel;
            CGFloat limit = [state[@"maxHeight"] isKindOfClass:NSNumber.class] ? [state[@"maxHeight"] doubleValue] : 0;
            CGFloat fraction = [state[@"maxFraction"] doubleValue];
            initial = [UISheetPresentationControllerDetent customDetentWithIdentifier:@"fit"
                resolver:^CGFloat(id<UISheetPresentationControllerDetentResolutionContext> context) {
                    CGFloat available = context.maximumDetentValue;
                    CGFloat cap = limit > 0 ? limit : available * fraction;
                    CGFloat maximum = expand ? MAX(1,available - 1) : available;
                    return MIN(maximum, MAX(120., MIN(weakPanel.fittingHeight, cap)));
                }];
        }
        sheet.detents = expand ? @[initial, UISheetPresentationControllerDetent.largeDetent] : @[initial];
    }
    if (@available(iOS 26.0, *)) {
        // 新版 Sheet 由 UIKit 管理背景。
    } else {
        [nav.view addSubview:NSHSheetBackdropAnchor()];
    }
    nav.view.tintColor = tint;
    nav.navigationBar.tintColor = tint;
    nav.overrideUserInterfaceStyle = vc.traitCollection.userInterfaceStyle;
    [vc presentViewController:nav animated:YES completion:nil];
    return nav;
}

@interface NSHCSelect : UIButton
@property(nonatomic,copy) void (^emit)(const char *);
@property(nonatomic,copy) void (^visibility)(int);
@property(nonatomic,copy) void (^tap)(void);
@property(nonatomic,strong) UILongPressGestureRecognizer *panelHold;
@property(nonatomic,copy) NSDictionary *selectionState;
@property(nonatomic,weak) UINavigationController *panel;
@end

@implementation NSHCSelect
- (CGPoint)menuAttachmentPointForConfiguration:(UIContextMenuConfiguration *)configuration {
    // 独立选择器的触摸区域可能占满整行，菜单仍贴着尾部箭头。
    NSString *align = self.selectionState[@"align"];
    id offset = self.selectionState[@"edgeOffset"];
    CGFloat width = CGRectGetWidth(self.bounds);
    CGFloat inset = MIN(width, [offset isKindOfClass:NSNumber.class] ? [offset doubleValue] : 12.);
    BOOL start = [align isEqual:@"start"];
    if (self.effectiveUserInterfaceLayoutDirection == UIUserInterfaceLayoutDirectionRightToLeft) start = !start;
    CGFloat x = [align isEqual:@"center"] ? width / 2. : (start ? inset : width - inset);
    // iOS 26 起由 UIKit 提起并隐藏触发器，沿用原来的中心锚点。
    if (@available(iOS 26.0, *)) {
        return CGPointMake(x, CGRectGetMidY(self.bounds));
    }
    // 旧版 Dropdown 展开时仍能看到触发器，菜单贴着空间更充足的一侧。
    if (self.selectionState[@"actions"] && self.window) {
        CGRect trigger = [self convertRect:self.bounds toView:self.window];
        BOOL below = CGRectGetMidY(trigger) <= CGRectGetMidY(self.window.safeAreaLayoutGuide.layoutFrame);
        return CGPointMake(x, below ? CGRectGetMaxY(self.bounds) : CGRectGetMinY(self.bounds));
    }
    return CGPointMake(x, CGRectGetMidY(self.bounds));
}
- (void)contextMenuInteraction:(UIContextMenuInteraction *)interaction willDisplayMenuForConfiguration:(UIContextMenuConfiguration *)configuration animator:(id<UIContextMenuInteractionAnimating>)animator {
    [self.window endEditing:YES];
    [super contextMenuInteraction:interaction willDisplayMenuForConfiguration:configuration animator:animator];
    if (self.visibility) self.visibility(1);
}
- (void)contextMenuInteraction:(UIContextMenuInteraction *)interaction willEndForConfiguration:(UIContextMenuConfiguration *)configuration animator:(id<UIContextMenuInteractionAnimating>)animator {
    [super contextMenuInteraction:interaction willEndForConfiguration:configuration animator:animator];
    if (self.visibility) self.visibility(0);
}
// 自定义内容由 NSH 绘制。和 NSH MenuButton 一样，交给 UIKit 提升整个触发器，
// 由系统负责隐藏、动画及取消后的恢复，避免在玻璃下留下第二份文字。
- (UITargetedPreview *)customPreview {
    if (self.configuration) return nil;
    UIView *trigger = self.superview.superview;
    if (!trigger.window) return nil;
    UIPreviewParameters *parameters = [UIPreviewParameters new];
    parameters.backgroundColor = UIColor.clearColor;
    parameters.visiblePath = [UIBezierPath bezierPathWithRoundedRect:trigger.bounds cornerRadius:10];
    return [[UITargetedPreview alloc] initWithView:trigger parameters:parameters];
}
- (UITargetedPreview *)contextMenuInteraction:(UIContextMenuInteraction *)interaction previewForHighlightingMenuWithConfiguration:(UIContextMenuConfiguration *)config {
    UITargetedPreview *preview = [super contextMenuInteraction:interaction previewForHighlightingMenuWithConfiguration:config];
    return [self customPreview] ?: preview;
}
- (UITargetedPreview *)contextMenuInteraction:(UIContextMenuInteraction *)interaction previewForDismissingMenuWithConfiguration:(UIContextMenuConfiguration *)config {
    UITargetedPreview *preview = [super contextMenuInteraction:interaction previewForDismissingMenuWithConfiguration:config];
    return [self customPreview] ?: preview;
}
- (void)holdPanel:(UILongPressGestureRecognizer *)hold {
    if (hold.state == UIGestureRecognizerStateBegan && !self.showsMenuAsPrimaryAction) [self presentPanel:NO];
}
- (void)openPanel {
    if (self.showsMenuAsPrimaryAction) return;
    [self presentPanel:YES];
}
- (void)presentPanel:(BOOL)tapped {
    if (!self.enabled || !self.window || self.panel) return;
    [self.window endEditing:YES];
    if ([self.selectionState[@"mode"] isEqual:@"CustomSheet"]) {
        if (self.tap) self.tap();
        return;
    }
    UIResponder *owner = self;
    while (owner && ![owner isKindOfClass:UIViewController.class]) owner = owner.nextResponder;
    UIViewController *vc = (UIViewController *)owner;
    if (!vc || vc.presentedViewController) return;
    __weak NSHCSelect *weak = self;
    if (tapped && self.tap && [self.selectionState[@"mode"] isEqual:@"Wheel"]) self.tap();
    self.panel = NSHShowSelectPanel(vc, self.selectionState, self.tintColor, ^(NSString *key) {
        [weak choose:key];
    });
    if (self.panel) {
        if (self.visibility) self.visibility(1);
        NSHCSelectPanel *content = (NSHCSelectPanel *)self.panel.topViewController;
        content.closed = ^{
            NSHCSelect *button = weak;
            if (button.visibility) button.visibility(0);
            button.panel = nil;
        };
    }
}
- (void)choose:(NSString *)key {
    if (self.emit && self.window && self.enabled) self.emit(key.UTF8String);
}
@end

void *nsh_select_create(void (^emit)(const char *), void (^visibility)(int), void (^tap)(void)) {
    NSHCSelect *button = [NSHCSelect buttonWithType:UIButtonTypeCustom];
    button.emit = emit;
    button.visibility = visibility;
    button.tap = tap;
    button.panelHold = [[UILongPressGestureRecognizer alloc] initWithTarget:button action:@selector(holdPanel:)];
    [button addGestureRecognizer:button.panelHold];
    [button addTarget:button action:@selector(openPanel) forControlEvents:UIControlEventTouchUpInside];
    return (__bridge_retained void *)button;
}

// Dropdown 以稳定 ID 回传操作，分区和子菜单保留 UIKit 的原生层级。
static NSArray<UIMenuElement *> *NSHDropdownActions(NSHCSelect *button, NSArray *items, BOOL disabled) {
    NSMutableArray *result = [NSMutableArray array];
    __weak NSHCSelect *weak = button;
    for (NSDictionary *item in items) {
        BOOL inactive = disabled || [item[@"disabled"] boolValue];
        NSString *label = item[@"label"];
        UIImage *image = [item[@"icon"] isKindOfClass:NSString.class] ? [UIImage systemImageNamed:item[@"icon"]] : nil;
        if ([item[@"items"] count]) {
            UIMenuOptions options = [item[@"inline"] boolValue] ? UIMenuOptionsDisplayInline : 0;
            if ([item[@"single"] boolValue]) options |= UIMenuOptionsSingleSelection;
            NSArray *children = NSHDropdownActions(button, item[@"items"], inactive);
            [result addObject:[UIMenu menuWithTitle:label image:image identifier:nil options:options children:children]];
            continue;
        }
        NSString *key = item[@"id"];
        UIAction *action = [UIAction actionWithTitle:label image:image identifier:nil handler:^(__unused UIAction *a) {
            [weak choose:key];
        }];
        if ([item[@"subtitle"] isKindOfClass:NSString.class]) action.subtitle = item[@"subtitle"];
        if ([item[@"checked"] isEqual:@YES]) action.state = UIMenuElementStateOn;
        if (inactive) action.attributes |= UIMenuElementAttributesDisabled;
        if ([item[@"destructive"] boolValue]) action.attributes |= UIMenuElementAttributesDestructive;
        [result addObject:action];
    }
    return result;
}

void nsh_select_update(NSHCSelect *button, NSString *json) {
    NSDictionary *state = [NSJSONSerialization JSONObjectWithData:[json dataUsingEncoding:NSUTF8StringEncoding] options:0 error:nil];
    button.selectionState = state;
    button.enabled = ![state[@"disabled"] boolValue];
    button.accessibilityLabel = state[@"prompt"];
    button.accessibilityValue = state[@"title"];
    uint32_t rgba = [state[@"color"] unsignedIntValue];
    button.tintColor = [UIColor colorWithRed:(rgba>>24)/255. green:((rgba>>16)&255)/255. blue:((rgba>>8)&255)/255. alpha:(rgba&255)/255.];
    button.panel.view.tintColor = button.tintColor;
    button.panel.navigationBar.tintColor = button.tintColor;
    BOOL system = [state[@"system"] boolValue];
    if (system || [state[@"plain"] boolValue]) {
        UIButtonConfiguration *config = UIButtonConfiguration.plainButtonConfiguration;
        config.baseForegroundColor = button.tintColor;
        if (!system) {
            config.contentInsets = NSDirectionalEdgeInsetsZero;
            config.titleLineBreakMode = NSLineBreakByTruncatingTail;
            button.contentHorizontalAlignment = UIControlContentHorizontalAlignmentTrailing;
        }
        if (![state[@"arrow"] boolValue] && [state[@"actionsOnly"] boolValue]) {
            config.baseForegroundColor = UIColor.secondaryLabelColor;
            config.attributedTitle = [[NSAttributedString alloc] initWithString:state[@"title"] attributes:@{
                NSFontAttributeName: [UIFont systemFontOfSize:22]
            }];
            button.contentHorizontalAlignment = UIControlContentHorizontalAlignmentCenter;
        } else if ([state[@"header"] boolValue]) {
            config.attributedTitle = [[NSAttributedString alloc] initWithString:state[@"title"] attributes:@{
                NSFontAttributeName: [UIFont preferredFontForTextStyle:UIFontTextStyleSubheadline]
            }];
        } else {
            config.attributedTitle = NSHSelectTitle(state[@"title"],state[@"swatch"]);
        }
        UIImageSymbolConfiguration *sym = [UIImageSymbolConfiguration configurationWithPointSize:12 weight:UIImageSymbolWeightMedium scale:UIImageSymbolScaleSmall];
        if ([state[@"arrow"] boolValue]) config.image = [UIImage systemImageNamed:@"chevron.up.chevron.down" withConfiguration:sym];
        config.imagePlacement = NSDirectionalRectEdgeTrailing;
        config.imagePadding = 6;
        button.configuration = config;
    }
    button.showsMenuAsPrimaryAction = [state[@"mode"] isEqual:@"Dropdown"];
    // UIMenu 自带长按和滑动选取，仅面板需要额外手势。
    button.panelHold.enabled = button.enabled && !button.showsMenuAsPrimaryAction;
    if (!button.showsMenuAsPrimaryAction) return;
    if (state[@"actions"]) {
        button.accessibilityLabel = state[@"title"];
        button.accessibilityValue = nil;
        if (@available(iOS 16.0, *)) button.preferredMenuElementOrder = UIContextMenuConfigurationElementOrderFixed;
        button.menu = [UIMenu menuWithChildren:NSHDropdownActions(button, state[@"actions"], NO)];
        return;
    }
    NSMutableArray *groups = [NSMutableArray array];
    NSMutableArray *children = [NSMutableArray array];
    NSString *group = @"";
    __weak NSHCSelect *weak = button;
    for (NSDictionary *item in state[@"items"]) {
        if (![group isEqual:item[@"group"]]) {
            if (children.count) [groups addObject:[UIMenu menuWithTitle:group image:nil identifier:nil options:UIMenuOptionsDisplayInline children:children]];
            group = item[@"group"];
            children = [NSMutableArray array];
        }
        UIAction *action = [UIAction actionWithTitle:item[@"label"] image:NSHSelectSwatch(item[@"swatch"]) identifier:nil handler:^(UIAction *__unused a) { [weak choose:item[@"id"]]; }];
        action.state = [item[@"id"] isEqual:state[@"value"]] ? UIMenuElementStateOn : UIMenuElementStateOff;
        if ([item[@"disabled"] boolValue]) action.attributes = UIMenuElementAttributesDisabled;
        [children addObject:action];
    }
    if (children.count) [groups addObject:[UIMenu menuWithTitle:group image:nil identifier:nil options:UIMenuOptionsDisplayInline children:children]];
    button.menu = [UIMenu menuWithChildren:groups];
}
// Basic 列表先区分长按和轻点，再使用当前窗口中的原生锚点展开菜单。
void nsh_select_open(NSHCSelect *button) {
    if (!button.enabled || !button.window) return;
    [button.window endEditing:YES];
    if (@available(iOS 17.4, *)) {
        if (button.showsMenuAsPrimaryAction) {
            [button performPrimaryAction];
            return;
        }
    }
    [button presentPanel:YES];
}
void nsh_select_close(NSHCSelect *button) {
    button.emit = nil;
    button.visibility = nil;
    button.tap = nil;
    button.menu = nil;
    [button.panel dismissViewControllerAnimated:NO completion:nil];
}
