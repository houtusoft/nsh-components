#import <UIKit/UIKit.h>

UIImage *NSHSelectSwatch(id hex);
NSAttributedString *NSHSelectTitle(NSString *title, id hex);

// NativeSelect 与 NativeList 共用的单选弹层。仅确认选择时回调。
UINavigationController *NSHShowSelectPanel(UIViewController *vc, NSDictionary *state,
                                         UIColor *tint, void (^commit)(NSString *));
