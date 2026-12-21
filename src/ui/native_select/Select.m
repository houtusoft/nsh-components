#import "Select.h"

@interface NSHCSelectPanel : UITableViewController <UIPickerViewDataSource, UIPickerViewDelegate>
@property(nonatomic,copy) NSArray<NSDictionary *> *rows;
@property(nonatomic,copy) NSString *value;
@property(nonatomic,copy) void (^commit)(NSString *);
@property(nonatomic,strong) UIPickerView *wheel;
@end

@implementation NSHCSelectPanel
- (void)viewDidLoad {
    [super viewDidLoad];
    self.navigationItem.leftBarButtonItem = [[UIBarButtonItem alloc] initWithBarButtonSystemItem:UIBarButtonSystemItemCancel target:self action:@selector(cancel)];
    if (self.wheel) {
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
        NSInteger index = [[self.rows valueForKey:@"id"] indexOfObject:self.value];
        if (index != NSNotFound) [self.wheel selectRow:index inComponent:0 animated:NO];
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
- (NSString *)pickerView:(UIPickerView *)picker titleForRow:(NSInteger)i forComponent:(NSInteger)c { return self.rows[i][@"label"]; }
- (NSInteger)tableView:(UITableView *)table numberOfRowsInSection:(NSInteger)section { return self.wheel ? 0 : self.rows.count; }
- (UITableViewCell *)tableView:(UITableView *)table cellForRowAtIndexPath:(NSIndexPath *)path {
    NSDictionary *item = self.rows[path.row];
    UITableViewCell *cell = [table dequeueReusableCellWithIdentifier:@"item"];
    if (!cell) cell = [[UITableViewCell alloc] initWithStyle:UITableViewCellStyleSubtitle reuseIdentifier:@"item"];
    UIListContentConfiguration *content = cell.defaultContentConfiguration;
    content.text = item[@"label"];
    content.secondaryText = item[@"group"];
    content.textProperties.numberOfLines = 0;
    cell.contentConfiguration = content;
    cell.userInteractionEnabled = ![item[@"disabled"] boolValue];
    cell.contentView.alpha = cell.userInteractionEnabled ? 1 : 0.4;
    cell.accessoryType = [item[@"id"] isEqual:self.value] ? UITableViewCellAccessoryCheckmark : UITableViewCellAccessoryNone;
    return cell;
}
- (void)tableView:(UITableView *)table didSelectRowAtIndexPath:(NSIndexPath *)path {
    self.commit(self.rows[path.row][@"id"]);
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
    panel.title = state[@"prompt"];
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
        sheet.detents = @[UISheetPresentationControllerDetent.mediumDetent, UISheetPresentationControllerDetent.largeDetent];
        sheet.prefersGrabberVisible = YES;
    }
    nav.view.tintColor = tint;
    nav.overrideUserInterfaceStyle = vc.traitCollection.userInterfaceStyle;
    [vc presentViewController:nav animated:YES completion:nil];
    return nav;
}

@interface NSHCSelect : UIButton
@property(nonatomic,copy) void (^emit)(const char *);
@property(nonatomic,copy) NSDictionary *selectionState;
@property(nonatomic,weak) UINavigationController *panel;
@end

@implementation NSHCSelect
- (void)openPanel {
    if (self.showsMenuAsPrimaryAction || !self.window || self.panel) return;
    UIResponder *owner = self;
    while (owner && ![owner isKindOfClass:UIViewController.class]) owner = owner.nextResponder;
    UIViewController *vc = (UIViewController *)owner;
    if (!vc || vc.presentedViewController) return;
    __weak NSHCSelect *weak = self;
    self.panel = NSHShowSelectPanel(vc, self.selectionState, self.tintColor, ^(NSString *key) {
        [weak choose:key];
    });
}
- (void)choose:(NSString *)key {
    if (self.emit && self.window && self.enabled) self.emit(key.UTF8String);
}
@end

void *nsh_select_create(void (^emit)(const char *)) {
    NSHCSelect *button = [NSHCSelect buttonWithType:UIButtonTypeCustom];
    button.emit = emit;
    [button addTarget:button action:@selector(openPanel) forControlEvents:UIControlEventTouchUpInside];
    return (__bridge_retained void *)button;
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
    if ([state[@"system"] boolValue]) {
        UIButtonConfiguration *config = UIButtonConfiguration.tintedButtonConfiguration;
        config.title = state[@"title"];
        UIImageSymbolConfiguration *sym = [UIImageSymbolConfiguration configurationWithPointSize:12 weight:UIImageSymbolWeightMedium scale:UIImageSymbolScaleSmall];
        config.image = [UIImage systemImageNamed:@"chevron.up.chevron.down" withConfiguration:sym];
        config.imagePlacement = NSDirectionalRectEdgeTrailing;
        config.imagePadding = 6;
        button.configuration = config;
    }
    button.showsMenuAsPrimaryAction = [state[@"mode"] isEqual:@"Dropdown"];
    if (!button.showsMenuAsPrimaryAction) return;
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
        UIAction *action = [UIAction actionWithTitle:item[@"label"] image:nil identifier:nil handler:^(UIAction *__unused a) { [weak choose:item[@"id"]]; }];
        action.state = [item[@"id"] isEqual:state[@"value"]] ? UIMenuElementStateOn : UIMenuElementStateOff;
        if ([item[@"disabled"] boolValue]) action.attributes = UIMenuElementAttributesDisabled;
        [children addObject:action];
    }
    if (children.count) [groups addObject:[UIMenu menuWithTitle:group image:nil identifier:nil options:UIMenuOptionsDisplayInline children:children]];
    button.menu = [UIMenu menuWithChildren:groups];
}
void nsh_select_close(NSHCSelect *button) {
    button.emit = nil;
    button.menu = nil;
    [button.panel dismissViewControllerAnimated:NO completion:nil];
}
