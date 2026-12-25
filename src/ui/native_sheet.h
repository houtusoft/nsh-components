#import <UIKit/UIKit.h>

// 作为零尺寸子视图挂在 Sheet 内，跟踪真正承载它的窗口。
UIView *NSHSheetBackdropAnchor(void) NS_RETURNS_RETAINED;
