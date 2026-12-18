#import <UIKit/UIKit.h>

typedef void (*NSHListEmit)(void *, const uint8_t *, size_t);
@interface NSHListData : UITableViewDiffableDataSource<NSString *, NSString *>
@property(nonatomic,copy) NSDictionary *groups;
@end
@implementation NSHListData
- (NSString *)tableView:(UITableView *)table titleForHeaderInSection:(NSInteger)section {
    return self.groups[self.snapshot.sectionIdentifiers[section]][@"title"];
}
- (NSString *)tableView:(UITableView *)table titleForFooterInSection:(NSInteger)section {
    return self.groups[self.snapshot.sectionIdentifiers[section]][@"footer"];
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
    if (!self.emit || !key || !self.rows[key] || [self.rows[key][@"disabled"] boolValue]) return;
    NSData *data = [NSJSONSerialization dataWithJSONObject:@[key,kind,value] options:0 error:nil];
    if (data) self.emit(self.context,data.bytes,data.length);
}
- (void)textViewDidChange:(UITextView *)view {
    if (!view.markedTextRange) [self send:view.accessibilityIdentifier kind:@"input" value:view.text];
}
- (UIMenu *)menu:(NSArray *)items key:(NSString *)key kind:(NSString *)kind {
    NSMutableArray *actions = [NSMutableArray array];
    __weak typeof(self) weak = self;
    for (NSString *title in items) {
        UIAction *action = [UIAction actionWithTitle:title image:nil identifier:nil handler:^(__unused UIAction *a){
            [weak send:key kind:kind value:title];
        }];
        if ([kind isEqual:@"choose"] && [title isEqual:self.rows[key][@"value"]]) action.state = UIMenuElementStateOn;
        [actions addObject:action];
    }
    return [UIMenu menuWithChildren:actions];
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
        UIButton *button = [UIButton buttonWithType:UIButtonTypeSystem];
        [button setTitle:[r[@"value"] stringByAppendingString:@" ﹀"] forState:UIControlStateNormal];
        button.menu = [self menu:r[@"options"] key:key kind:kind];
        button.showsMenuAsPrimaryAction = YES;
        [button sizeToFit];
        button.bounds = CGRectMake(0,0,MIN(button.bounds.size.width,self.tableView.bounds.size.width*0.5),44);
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
- (void)viewWillAppear:(BOOL)animated {
    [super viewWillAppear:animated];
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
    [self send:key kind:r[@"kind"] value:@(![r[@"checked"] boolValue])];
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
        for (NSDictionary *r in group[@"rows"]) {
            NSString *key = r[@"id"];
            rows[key] = r;
            [snapshot appendItemsWithIdentifiers:@[key] intoSectionWithIdentifier:section];
            NSIndexPath *path = [self.source indexPathForItemIdentifier:key];
            if (!path) continue;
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
- (void)unlink {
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
    if (!owner || owner == self.controller.parentViewController) return;
    [self unlink];
    UIViewController *page = (UIViewController *)owner;
    [page addChildViewController:self.controller];
    self.controller.view.frame = self.bounds;
    self.controller.view.autoresizingMask = UIViewAutoresizingFlexibleWidth | UIViewAutoresizingFlexibleHeight;
    [self addSubview:self.controller.view];
    [self.controller didMoveToParentViewController:page];
}
- (void)didMoveToWindow {
    [super didMoveToWindow];
    [self attach];
}
- (void)layoutSubviews {
    [super layoutSubviews];
    [self attach];
    self.controller.view.frame = self.bounds;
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
