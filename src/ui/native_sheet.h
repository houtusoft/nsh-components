#import <UIKit/UIKit.h>

// 作为零尺寸子视图挂在 Sheet 内，跟踪真正承载它的窗口。
UIView *NSHSheetBackdropAnchor(void) NS_RETURNS_RETAINED;

// NSH 原生 Sheet 还需要在可调节控件上优先处理拖动。
UIView *NSHSheetAnchor(void) NS_RETURNS_RETAINED;
